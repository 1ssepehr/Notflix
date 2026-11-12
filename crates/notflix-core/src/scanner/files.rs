//! Matches files to titles and records them. Unchanged files are skipped without
//! any network or ffprobe work, so a rescan of a known library is quick.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::types::Json;

use super::catalog;
use super::discover::VideoFile;
use super::{probe, ScanContext};
use crate::error::Result;
use crate::model::MediaKind;
use crate::parser::{parse_filename, quality_rank, ParsedName};

const FAILED_LOOKUP_TTL_DAYS: i64 = 7;

/// Remembers show lookups for one scan, so a 200-episode show costs one search.
#[derive(Default)]
pub(super) struct ShowCache(HashMap<String, Option<i64>>);

async fn recently_failed(ctx: &ScanContext, file: &VideoFile) -> Result<bool> {
    let row: Option<(i64, String)> =
        sqlx::query_as("SELECT file_mtime, failed_at FROM failed_lookup WHERE file_path = ?")
            .bind(&file.path_text)
            .fetch_optional(&ctx.pool)
            .await?;
    let Some((mtime, failed_at)) = row else {
        return Ok(false);
    };
    let recent = DateTime::parse_from_rfc3339(&failed_at)
        .is_ok_and(|at| (Utc::now() - at.with_timezone(&Utc)).num_days() < FAILED_LOOKUP_TTL_DAYS);
    Ok(mtime == file.mtime && recent)
}

async fn record_failed(ctx: &ScanContext, file: &VideoFile) -> Result<()> {
    sqlx::query(
        "INSERT INTO failed_lookup (file_path, file_mtime, failed_at) VALUES (?, ?, ?)
         ON CONFLICT(file_path) DO UPDATE SET
            file_mtime = excluded.file_mtime, failed_at = excluded.failed_at",
    )
    .bind(&file.path_text)
    .bind(file.mtime)
    .bind(Utc::now().to_rfc3339())
    .execute(&ctx.pool)
    .await?;
    ctx.note_unmatched(&file.file_name);
    Ok(())
}

/// Finds a title by TMDB id, fetching and creating it on first sight.
async fn resolve_item(ctx: &ScanContext, kind: MediaKind, tmdb_id: i64, file: &VideoFile) -> Result<Option<i64>> {
    if let Some(id) = catalog::find_item(&ctx.pool, kind, tmdb_id).await? {
        return Ok(Some(id));
    }
    let Some(details) = ctx.providers.metadata.details(kind, tmdb_id).await? else {
        return Ok(None);
    };
    Ok(Some(catalog::create_item(&ctx.pool, &details, &file.modified_date()).await?))
}

pub(super) async fn process_movie(ctx: &ScanContext, file: &VideoFile) -> Result<()> {
    let known_mtime: Option<i64> =
        sqlx::query_scalar("SELECT file_mtime FROM movie_version WHERE file_path = ?")
            .bind(&file.path_text)
            .fetch_optional(&ctx.pool)
            .await?;
    if known_mtime == Some(file.mtime) || recently_failed(ctx, file).await? {
        return Ok(());
    }

    let parsed = parse_filename(&file.file_name);
    if parsed.is_episode() || parsed.title.is_empty() {
        tracing::debug!(file = file.file_name, "not a movie filename");
        return Ok(());
    }

    let provider = &ctx.providers.metadata;
    let found = provider.find(MediaKind::Movie, &parsed.title, parsed.year).await?;
    let item = match found {
        Some(tmdb_id) => resolve_item(ctx, MediaKind::Movie, tmdb_id, file).await?,
        None => None,
    };
    let Some(movie_id) = item else {
        return record_failed(ctx, file).await;
    };

    let tracks = probe::subtitle_tracks(&file.path, &file.sidecars).await;
    sqlx::query(
        "INSERT INTO movie_version (
            movie_id, file_path, file_size, file_mtime, quality, codec, hdr, source, container,
            bit_depth, audio_channels, is_3d, edition, subtitle_tracks
         ) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)
         ON CONFLICT(file_path) DO UPDATE SET
            movie_id = excluded.movie_id, file_size = excluded.file_size,
            file_mtime = excluded.file_mtime, quality = excluded.quality, codec = excluded.codec,
            hdr = excluded.hdr, source = excluded.source, container = excluded.container,
            bit_depth = excluded.bit_depth, audio_channels = excluded.audio_channels,
            is_3d = excluded.is_3d, edition = excluded.edition,
            subtitle_tracks = excluded.subtitle_tracks",
    )
    .bind(movie_id)
    .bind(&file.path_text)
    .bind(file.size)
    .bind(file.mtime)
    .bind(&parsed.quality)
    .bind(&parsed.codec)
    .bind(&parsed.hdr)
    .bind(&parsed.source)
    .bind(&parsed.container)
    .bind(parsed.bit_depth)
    .bind(&parsed.audio_channels)
    .bind(parsed.is_3d)
    .bind(&parsed.edition)
    .bind(Json(&tracks))
    .execute(&ctx.pool)
    .await?;

    sqlx::query("UPDATE media_item SET in_library = 1 WHERE id = ?")
        .bind(movie_id)
        .execute(&ctx.pool)
        .await?;
    recompute_primary(ctx, movie_id).await
}

/// Marks the best-quality file as the one a plain "Play" opens.
pub(super) async fn recompute_primary(ctx: &ScanContext, movie_id: i64) -> Result<()> {
    let versions: Vec<(i64, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, quality, hdr FROM movie_version WHERE movie_id = ? ORDER BY id")
            .bind(movie_id)
            .fetch_all(&ctx.pool)
            .await?;
    let best = versions
        .iter()
        .max_by_key(|(_, quality, hdr)| (quality_rank(quality.as_deref()), hdr.is_some()))
        .map(|(id, _, _)| *id);
    sqlx::query("UPDATE movie_version SET is_primary = (id = ?) WHERE movie_id = ?")
        .bind(best)
        .bind(movie_id)
        .execute(&ctx.pool)
        .await?;
    Ok(())
}

/// "Black Mirror (2011--)" to "Black Mirror".
fn folder_title(folder: &str) -> String {
    folder.split('(').next().unwrap_or(folder).trim().to_string()
}

async fn resolve_show(
    ctx: &ScanContext,
    file: &VideoFile,
    parsed: &ParsedName,
    cache: &mut ShowCache,
) -> Result<Option<i64>> {
    let key = format!("{}:{:?}", parsed.title.to_lowercase(), parsed.year);
    if let Some(known) = cache.0.get(&key) {
        return Ok(*known);
    }
    let provider = &ctx.providers.metadata;
    let mut tmdb_id = None;
    if !parsed.title.is_empty() {
        tmdb_id = provider.find(MediaKind::Show, &parsed.title, parsed.year).await?;
    }
    if tmdb_id.is_none() {
        // Filenames are the main source, but the show's folder is often cleaner.
        if let Some(folder) = file.top_folder.as_deref().map(folder_title) {
            if folder.to_lowercase() != parsed.title.to_lowercase() {
                tmdb_id = provider.find(MediaKind::Show, &folder, None).await?;
            }
        }
    }
    let item = match tmdb_id {
        Some(tmdb_id) => resolve_item(ctx, MediaKind::Show, tmdb_id, file).await?,
        None => None,
    };
    cache.0.insert(key, item);
    Ok(item)
}

async fn resolve_season(ctx: &ScanContext, show_id: i64, number: i32) -> Result<i64> {
    sqlx::query("INSERT INTO season (show_id, season_number) VALUES (?, ?) ON CONFLICT DO NOTHING")
        .bind(show_id)
        .bind(number)
        .execute(&ctx.pool)
        .await?;
    Ok(sqlx::query_scalar("SELECT id FROM season WHERE show_id = ? AND season_number = ?")
        .bind(show_id)
        .bind(number)
        .fetch_one(&ctx.pool)
        .await?)
}

pub(super) async fn process_episode(ctx: &ScanContext, file: &VideoFile, cache: &mut ShowCache) -> Result<()> {
    let parsed = parse_filename(&file.file_name);
    let (Some(season), Some(episode)) = (parsed.season, parsed.episode) else {
        tracing::debug!(file = file.file_name, "no season and episode in filename");
        return Ok(());
    };

    let known_mtime: Option<i64> =
        sqlx::query_scalar("SELECT file_mtime FROM episode WHERE file_path = ?")
            .bind(&file.path_text)
            .fetch_optional(&ctx.pool)
            .await?;
    if known_mtime == Some(file.mtime) || recently_failed(ctx, file).await? {
        return Ok(());
    }

    let Some(show_id) = resolve_show(ctx, file, &parsed, cache).await? else {
        return record_failed(ctx, file).await;
    };
    let season_id = resolve_season(ctx, show_id, season).await?;

    // When two files claim one episode, the better one holds the slot. Without
    // this they would replace each other on every scan.
    let existing: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT file_path, quality FROM episode WHERE season_id = ? AND episode_number = ?",
    )
    .bind(season_id)
    .bind(episode)
    .fetch_optional(&ctx.pool)
    .await?;
    if let Some((Some(other_path), other_quality)) = &existing {
        let is_same_file = *other_path == file.path_text;
        let other_is_at_least_as_good =
            quality_rank(other_quality.as_deref()) >= quality_rank(parsed.quality.as_deref());
        if !is_same_file && other_is_at_least_as_good && std::path::Path::new(other_path).exists() {
            return Ok(());
        }
    }

    let tracks = probe::subtitle_tracks(&file.path, &file.sidecars).await;
    sqlx::query(
        "INSERT INTO episode (
            season_id, show_id, episode_number, file_path, file_size, file_mtime, quality, codec,
            hdr, source, container, has_subs, subtitle_tracks
         ) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)
         ON CONFLICT(season_id, episode_number) DO UPDATE SET
            file_path = excluded.file_path, file_size = excluded.file_size,
            file_mtime = excluded.file_mtime, quality = excluded.quality, codec = excluded.codec,
            hdr = excluded.hdr, source = excluded.source, container = excluded.container,
            has_subs = excluded.has_subs, subtitle_tracks = excluded.subtitle_tracks",
    )
    .bind(season_id)
    .bind(show_id)
    .bind(episode)
    .bind(&file.path_text)
    .bind(file.size)
    .bind(file.mtime)
    .bind(&parsed.quality)
    .bind(&parsed.codec)
    .bind(&parsed.hdr)
    .bind(&parsed.source)
    .bind(&parsed.container)
    .bind(!tracks.is_empty())
    .bind(Json(&tracks))
    .execute(&ctx.pool)
    .await?;

    sqlx::query("UPDATE media_item SET in_library = 1 WHERE id = ?")
        .bind(show_id)
        .execute(&ctx.pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_titles() {
        assert_eq!(folder_title("Black Mirror (2011--)"), "Black Mirror");
        assert_eq!(folder_title("Dota Dragon's Blood (2021-2022)"), "Dota Dragon's Blood");
        assert_eq!(folder_title("Severance"), "Severance");
    }
}
