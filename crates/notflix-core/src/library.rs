//! Read side of the library: database rows to the UI's data contract, plus the
//! small user-state writes (watchlist).

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{FromRow, SqlitePool};

use crate::error::{Error, Result};
use crate::model::{
    CastMember, Collection, Episode, Library, MediaItem, MediaKind, PlayRequest, Ratings, Season,
    Version,
};

/// A cast member as stored in `media_item.cast_members`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct StoredCast {
    pub actor: String,
    pub character: String,
    pub person_id: i64,
    pub profile_path: Option<String>,
}

/// A subtitle track as stored in `subtitle_tracks` columns.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct SubtitleTrack {
    pub source: String,
    pub lang: String,
    pub format: String,
    pub path: Option<String>,
}

#[derive(FromRow)]
struct ItemRow {
    id: i64,
    slug: String,
    kind: MediaKind,
    tmdb_id: i64,
    title: String,
    year: Option<i32>,
    year_end: Option<i32>,
    cert: Option<String>,
    runtime: Option<i32>,
    tagline: Option<String>,
    synopsis: Option<String>,
    genres: Json<Vec<String>>,
    ratings: Json<Ratings>,
    director: Option<String>,
    creator: Option<String>,
    writers: Json<Vec<String>>,
    composer: Option<String>,
    studio: Option<String>,
    cast_members: Json<Vec<StoredCast>>,
    collection_tmdb_id: Option<i64>,
    similar_tmdb_ids: Json<Vec<i64>>,
    trailer_url: Option<String>,
    poster_remote: Option<String>,
    backdrop_remote: Option<String>,
    palette: Json<Vec<String>>,
    in_library: bool,
    on_watchlist: bool,
    date_added: Option<String>,
}

#[derive(FromRow)]
struct VersionRow {
    movie_id: i64,
    file_size: Option<i64>,
    quality: Option<String>,
    codec: Option<String>,
    hdr: Option<String>,
    source: Option<String>,
    subtitle_tracks: Json<Vec<SubtitleTrack>>,
}

#[derive(FromRow)]
struct SeasonRow {
    id: i64,
    show_id: i64,
    season_number: i32,
    year: Option<i32>,
    episode_count: Option<i32>,
}

#[derive(FromRow)]
struct EpisodeRow {
    season_id: i64,
    episode_number: i32,
    title: Option<String>,
    runtime: Option<i32>,
    air_date: Option<String>,
    synopsis: Option<String>,
    quality: Option<String>,
    hdr: Option<String>,
    has_subs: bool,
}

#[derive(FromRow)]
struct CollectionRow {
    tmdb_id: i64,
    name: String,
}

/// Local image paths are derived from ids, so they never need migrating.
pub(crate) fn poster_rel(kind: MediaKind, tmdb_id: i64) -> String {
    format!("{}/{tmdb_id}/poster.jpg", kind_dir(kind))
}

pub(crate) fn backdrop_rel(kind: MediaKind, tmdb_id: i64) -> String {
    format!("{}/{tmdb_id}/backdrop.jpg", kind_dir(kind))
}

pub(crate) fn cast_photo_rel(person_id: i64) -> String {
    format!("cast/{person_id}/photo.jpg")
}

fn kind_dir(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Movie => "movies",
        MediaKind::Show => "shows",
    }
}

fn format_size(bytes: Option<i64>) -> Option<String> {
    let mut value = bytes.filter(|b| *b > 0)? as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if value < 1024.0 {
            return Some(format!("{value:.1} {unit}"));
        }
        value /= 1024.0;
    }
    Some(format!("{value:.1} TB"))
}

fn format_added(date: Option<&str>) -> Option<String> {
    let date = NaiveDate::parse_from_str(date?.get(..10)?, "%Y-%m-%d").ok()?;
    Some(date.format("Added %b %-d").to_string())
}

pub(crate) async fn load(pool: &SqlitePool, image_base: &str) -> Result<Library> {
    let rows: Vec<ItemRow> = sqlx::query_as(
        "SELECT m.*, c.tmdb_id AS collection_tmdb_id
         FROM media_item m LEFT JOIN collection c ON c.id = m.collection_id
         WHERE m.in_library = 1
         ORDER BY m.title COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;

    let versions: Vec<VersionRow> = sqlx::query_as(
        "SELECT movie_id, file_size, quality, codec, hdr, source, subtitle_tracks
         FROM movie_version ORDER BY is_primary DESC, id",
    )
    .fetch_all(pool)
    .await?;
    let mut versions_by_movie: HashMap<i64, Vec<VersionRow>> = HashMap::new();
    for row in versions {
        versions_by_movie.entry(row.movie_id).or_default().push(row);
    }

    let mut seasons_by_show = load_seasons(pool).await?;

    let similar_lookup: HashMap<(MediaKind, i64), &str> =
        rows.iter().map(|r| ((r.kind, r.tmdb_id), r.slug.as_str())).collect();

    let items: Vec<MediaItem> = rows
        .iter()
        .map(|row| {
            let versions = versions_by_movie.remove(&row.id).unwrap_or_default();
            let seasons = seasons_by_show.remove(&row.id).unwrap_or_default();
            to_item(row, versions, seasons, &similar_lookup, image_base)
        })
        .collect();

    let collections = load_collections(pool, &rows).await?;
    tracing::debug!(items = items.len(), "library loaded");
    Ok(Library { items, collections })
}

async fn load_seasons(pool: &SqlitePool) -> Result<HashMap<i64, Vec<Season>>> {
    let seasons: Vec<SeasonRow> = sqlx::query_as(
        "SELECT id, show_id, season_number, year, episode_count FROM season ORDER BY season_number",
    )
    .fetch_all(pool)
    .await?;
    // Only episodes with a file are shown; the rest exist for future use.
    let episodes: Vec<EpisodeRow> = sqlx::query_as(
        "SELECT season_id, episode_number, title, runtime, air_date, synopsis, quality, hdr, has_subs
         FROM episode WHERE file_path IS NOT NULL ORDER BY episode_number",
    )
    .fetch_all(pool)
    .await?;
    let mut episodes_by_season: HashMap<i64, Vec<EpisodeRow>> = HashMap::new();
    for row in episodes {
        episodes_by_season.entry(row.season_id).or_default().push(row);
    }

    let mut by_show: HashMap<i64, Vec<Season>> = HashMap::new();
    for season in seasons {
        let episodes: Vec<Episode> = episodes_by_season
            .remove(&season.id)
            .unwrap_or_default()
            .into_iter()
            .map(|e| Episode {
                num: e.episode_number,
                season_num: season.season_number,
                title: e.title,
                runtime: e.runtime,
                air_date: e.air_date,
                quality: e.quality,
                hdr: e.hdr,
                subs: e.has_subs,
                desc: e.synopsis,
            })
            .collect();
        by_show.entry(season.show_id).or_default().push(Season {
            number: season.season_number,
            year: season.year,
            episode_count: season
                .episode_count
                .filter(|count| *count > 0)
                .unwrap_or(episodes.len() as i32),
            episodes,
        });
    }
    Ok(by_show)
}

fn to_item(
    row: &ItemRow,
    versions: Vec<VersionRow>,
    seasons: Vec<Season>,
    similar_lookup: &HashMap<(MediaKind, i64), &str>,
    image_base: &str,
) -> MediaItem {
    let image = |rel: String| format!("{image_base}/{rel}");

    let subtitles: BTreeSet<String> = versions
        .iter()
        .flat_map(|v| v.subtitle_tracks.0.iter())
        .map(|t| t.lang.clone())
        .filter(|lang| lang != "und")
        .collect();

    MediaItem {
        id: row.slug.clone(),
        kind: row.kind,
        title: row.title.clone(),
        year: row.year,
        year_range: match (row.kind, row.year) {
            (MediaKind::Show, Some(start)) => Some(match row.year_end {
                Some(end) => format!("{start}–{end}"),
                None => format!("{start}–"),
            }),
            _ => None,
        },
        cert: row.cert.clone(),
        runtime: row.runtime,
        genres: row.genres.0.clone(),
        tagline: row.tagline.clone(),
        synopsis: row.synopsis.clone(),
        ratings: row.ratings.0.clone(),
        director: row.director.clone(),
        creator: row.creator.clone(),
        writers: row.writers.0.clone(),
        composer: row.composer.clone(),
        studio: row.studio.clone(),
        cast: row
            .cast_members
            .0
            .iter()
            .map(|c| CastMember {
                actor: c.actor.clone(),
                character: c.character.clone(),
                photo: c.profile_path.as_ref().map(|_| image(cast_photo_rel(c.person_id))),
            })
            .collect(),
        collection: row.collection_tmdb_id.map(|id| id.to_string()),
        versions: versions
            .into_iter()
            .enumerate()
            .map(|(idx, v)| Version {
                idx,
                quality: v.quality.unwrap_or_else(|| "Unknown".to_string()),
                codec: v.codec,
                hdr: v.hdr,
                size: format_size(v.file_size),
                source: v.source,
            })
            .collect(),
        subtitles: subtitles.into_iter().collect(),
        similar: row
            .similar_tmdb_ids
            .0
            .iter()
            .filter_map(|id| similar_lookup.get(&(row.kind, *id)))
            .take(8)
            .map(|slug| slug.to_string())
            .collect(),
        date_added: row.date_added.clone(),
        added: format_added(row.date_added.as_deref()),
        trailer: row.trailer_url.clone(),
        palette: row.palette.0.clone(),
        poster: row.poster_remote.as_ref().map(|_| image(poster_rel(row.kind, row.tmdb_id))),
        backdrop: row.backdrop_remote.as_ref().map(|_| image(backdrop_rel(row.kind, row.tmdb_id))),
        in_library: row.in_library,
        watchlist: row.on_watchlist,
        seasons,
    }
}

async fn load_collections(pool: &SqlitePool, items: &[ItemRow]) -> Result<HashMap<String, Collection>> {
    let rows: Vec<CollectionRow> = sqlx::query_as("SELECT tmdb_id, name FROM collection")
        .fetch_all(pool)
        .await?;
    let mut collections = HashMap::new();
    for row in rows {
        let members: Vec<&ItemRow> =
            items.iter().filter(|i| i.collection_tmdb_id == Some(row.tmdb_id)).collect();
        if members.is_empty() {
            continue;
        }
        let years: Vec<i32> = members.iter().filter_map(|m| m.year).collect();
        let directors: BTreeSet<&str> = members.iter().filter_map(|m| m.director.as_deref()).collect();

        let count = members.len();
        let mut parts = vec![format!("{count} film{}", if count == 1 { "" } else { "s" })];
        if let (Some(first), Some(last)) = (years.iter().min(), years.iter().max()) {
            parts.push(format!("{first} — {last}"));
        }
        if directors.len() == 1 {
            parts.extend(directors.iter().map(|d| d.to_string()));
        }

        let id = row.tmdb_id.to_string();
        collections.insert(
            id.clone(),
            Collection {
                id,
                name: row.name,
                sub: parts.join(" · "),
                items: members.iter().map(|m| m.slug.clone()).collect(),
            },
        );
    }
    Ok(collections)
}

/// Full-text search over the library. Results keep FTS rank order.
pub(crate) async fn search(pool: &SqlitePool, image_base: &str, query: &str) -> Result<Vec<MediaItem>> {
    // Quote every token so user input can't be read as FTS syntax; "*" keeps
    // prefix matching ("God" finds "Godfather").
    let fts_query = query
        .split_whitespace()
        .map(|token| format!("\"{}\"*", token.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" OR ");
    if fts_query.is_empty() {
        return Ok(Vec::new());
    }
    let slugs: Vec<(String,)> =
        sqlx::query_as("SELECT slug FROM media_fts WHERE media_fts MATCH ? ORDER BY rank")
            .bind(fts_query)
            .fetch_all(pool)
            .await?;

    let mut by_slug: HashMap<String, MediaItem> =
        load(pool, image_base).await?.items.into_iter().map(|i| (i.id.clone(), i)).collect();
    Ok(slugs.into_iter().filter_map(|(slug,)| by_slug.remove(&slug)).collect())
}

pub(crate) async fn set_watchlist(pool: &SqlitePool, slug: &str, on: bool) -> Result<()> {
    let result = sqlx::query("UPDATE media_item SET on_watchlist = ? WHERE slug = ?")
        .bind(on)
        .bind(slug)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(Error::NotFound(format!("'{slug}' is not in the library.")));
    }
    Ok(())
}

pub(crate) async fn library_ids(pool: &SqlitePool) -> Result<Vec<(MediaKind, i64)>> {
    Ok(sqlx::query_as("SELECT kind, tmdb_id FROM media_item").fetch_all(pool).await?)
}

/// Finds the file a play request refers to.
pub(crate) async fn resolve_play_path(pool: &SqlitePool, slug: &str, request: PlayRequest) -> Result<PathBuf> {
    let item: Option<(i64, MediaKind)> =
        sqlx::query_as("SELECT id, kind FROM media_item WHERE slug = ?")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
    let (id, kind) = item.ok_or_else(|| Error::NotFound(format!("'{slug}' is not in the library.")))?;

    let path: Option<String> = match kind {
        MediaKind::Movie => {
            let idx = request.version_idx.unwrap_or(0) as i64;
            sqlx::query_scalar(
                "SELECT file_path FROM movie_version WHERE movie_id = ?
                 ORDER BY is_primary DESC, id LIMIT 1 OFFSET ?",
            )
            .bind(id)
            .bind(idx)
            .fetch_optional(pool)
            .await?
        }
        MediaKind::Show => match (request.season, request.episode) {
            (Some(season), Some(episode)) => sqlx::query_scalar(
                "SELECT e.file_path FROM episode e JOIN season s ON s.id = e.season_id
                 WHERE e.show_id = ? AND s.season_number = ? AND e.episode_number = ?
                   AND e.file_path IS NOT NULL",
            )
            .bind(id)
            .bind(season)
            .bind(episode)
            .fetch_optional(pool)
            .await?,
            _ => sqlx::query_scalar(
                "SELECT e.file_path FROM episode e JOIN season s ON s.id = e.season_id
                 WHERE e.show_id = ? AND e.file_path IS NOT NULL
                 ORDER BY s.season_number, e.episode_number LIMIT 1",
            )
            .bind(id)
            .fetch_optional(pool)
            .await?,
        },
    };
    path.map(PathBuf::from)
        .ok_or_else(|| Error::NotFound(format!("No file found for '{slug}'. Try rescanning.")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes() {
        assert_eq!(format_size(None), None);
        assert_eq!(format_size(Some(0)), None);
        assert_eq!(format_size(Some(1536)).as_deref(), Some("1.5 KB"));
        assert_eq!(format_size(Some(13_000_000_000)).as_deref(), Some("12.1 GB"));
    }

    #[test]
    fn formats_added_dates() {
        assert_eq!(format_added(Some("2025-09-04")).as_deref(), Some("Added Sep 4"));
        assert_eq!(format_added(Some("nope")), None);
        assert_eq!(format_added(None), None);
    }
}
