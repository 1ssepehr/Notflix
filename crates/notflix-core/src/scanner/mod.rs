//! The scan pipeline. Each phase is independent and resumable: it works out what
//! is still missing from the database, so an interrupted scan just continues.
//! A new enrichment step is a new function added to `run`.

mod catalog;
mod discover;
mod files;
mod probe;

use std::collections::HashSet;
use std::sync::Arc;

use chrono::{Duration as ChronoDuration, Utc};
use sqlx::types::Json;
use sqlx::SqlitePool;
use tokio::sync::watch;

use crate::error::{Error, Result};
use crate::images::ImageCache;
use crate::metadata::Providers;
use crate::model::{Ratings, ScanPhase, ScanStatus};
use crate::settings::Settings;
use discover::{discover, Discovery};

const MAX_REPORTED_ISSUES: usize = 500;
const EPISODE_RETRY_DAYS: i64 = 7;

/// Owns the current scan's status. Clones observe the same scan.
#[derive(Clone)]
pub struct ScanTracker {
    status: Arc<watch::Sender<ScanStatus>>,
}

impl Default for ScanTracker {
    fn default() -> Self {
        Self { status: Arc::new(watch::channel(ScanStatus::default()).0) }
    }
}

impl ScanTracker {
    pub fn current(&self) -> ScanStatus {
        self.status.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<ScanStatus> {
        self.status.subscribe()
    }

    /// Claims the scan slot. False means one is already running.
    pub(crate) fn try_begin(&self) -> bool {
        self.status.send_if_modified(|status| {
            if status.running {
                return false;
            }
            *status = ScanStatus {
                running: true,
                started_at: Some(Utc::now().to_rfc3339()),
                ..Default::default()
            };
            true
        })
    }

    pub(crate) fn finish(&self, failure: Option<String>) {
        self.status.send_modify(|status| {
            status.errors.extend(failure);
            status.running = false;
            status.phase = ScanPhase::Idle;
            status.total = 0;
            status.processed = 0;
            status.current_file.clear();
            status.finished_at = Some(Utc::now().to_rfc3339());
        });
    }

    fn enter(&self, phase: ScanPhase, total: usize) {
        self.status.send_modify(|status| {
            status.phase = phase;
            status.total = total;
            status.processed = 0;
            status.current_file.clear();
        });
    }

    fn working_on(&self, name: &str) {
        self.status.send_modify(|status| status.current_file = name.to_string());
    }

    fn advance(&self) {
        self.status.send_modify(|status| status.processed += 1);
    }

    fn set_progress(&self, processed: usize, total: usize) {
        self.status.send_modify(|status| {
            status.processed = processed;
            status.total = total;
        });
    }

    fn error(&self, message: String) {
        tracing::warn!("{message}");
        self.status.send_modify(|status| {
            if status.errors.len() < MAX_REPORTED_ISSUES {
                status.errors.push(message);
            }
        });
    }

    fn unmatched(&self, name: &str) {
        tracing::info!(file = name, "no metadata match");
        self.status.send_modify(|status| {
            if status.unmatched.len() < MAX_REPORTED_ISSUES {
                status.unmatched.push(name.to_string());
            }
        });
    }
}

pub(crate) struct ScanContext {
    pub pool: SqlitePool,
    pub images: ImageCache,
    pub providers: Providers,
    pub tracker: ScanTracker,
    pub settings: Settings,
}

impl ScanContext {
    fn note_unmatched(&self, name: &str) {
        self.tracker.unmatched(name);
    }
}

pub(crate) async fn run(ctx: &ScanContext) -> Result<()> {
    ctx.tracker.enter(ScanPhase::Discovering, 0);
    let movie_dirs = ctx.settings.movie_dirs.clone();
    let tv_dirs = ctx.settings.tv_dirs.clone();
    let (movies, shows) = tokio::task::spawn_blocking(move || (discover(&movie_dirs), discover(&tv_dirs)))
        .await
        .expect("discovery task panicked");
    for error in movies.errors.iter().chain(&shows.errors) {
        ctx.tracker.error(error.clone());
    }

    process_files(ctx, &movies, &shows).await?;
    prune_missing(ctx, &movies, &shows).await?;
    enrich_episodes(ctx).await?;
    fetch_ratings(ctx).await?;
    sync_images(ctx).await
}

/// Per-file failures are recorded and the scan moves on. A configuration error
/// (a rejected API key) would fail identically for every file, so it stops the scan.
async fn process_files(ctx: &ScanContext, movies: &Discovery, shows: &Discovery) -> Result<()> {
    ctx.tracker.enter(ScanPhase::Files, movies.files.len() + shows.files.len());
    for file in &movies.files {
        ctx.tracker.working_on(&file.file_name);
        match files::process_movie(ctx, file).await {
            Err(err @ Error::NotConfigured(_)) => return Err(err),
            Err(err) => ctx.tracker.error(format!("{}: {err}", file.file_name)),
            Ok(()) => {}
        }
        ctx.tracker.advance();
    }
    let mut show_cache = files::ShowCache::default();
    for file in &shows.files {
        ctx.tracker.working_on(&file.file_name);
        match files::process_episode(ctx, file, &mut show_cache).await {
            Err(err @ Error::NotConfigured(_)) => return Err(err),
            Err(err) => ctx.tracker.error(format!("{}: {err}", file.file_name)),
            Ok(()) => {}
        }
        ctx.tracker.advance();
    }
    Ok(())
}

fn under_complete_root(path: &str, discovery: &Discovery) -> bool {
    discovery.complete_roots.iter().any(|root| std::path::Path::new(path).starts_with(root))
}

/// Forgets files that are gone. Only touches database rows, and only under roots
/// read completely in this scan, so an unplugged drive changes nothing. Titles
/// with no files left are hidden, keeping their metadata and watchlist state.
async fn prune_missing(ctx: &ScanContext, movies: &Discovery, shows: &Discovery) -> Result<()> {
    ctx.tracker.enter(ScanPhase::Pruning, 0);
    let pool = &ctx.pool;

    let seen: HashSet<&str> = movies.files.iter().map(|f| f.path_text.as_str()).collect();
    let versions: Vec<(i64, i64, String)> =
        sqlx::query_as("SELECT id, movie_id, file_path FROM movie_version").fetch_all(pool).await?;
    for (id, movie_id, path) in versions {
        if !seen.contains(path.as_str()) && under_complete_root(&path, movies) {
            sqlx::query("DELETE FROM movie_version WHERE id = ?").bind(id).execute(pool).await?;
            files::recompute_primary(ctx, movie_id).await?;
        }
    }

    let seen: HashSet<&str> = shows.files.iter().map(|f| f.path_text.as_str()).collect();
    let episodes: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, file_path FROM episode WHERE file_path IS NOT NULL")
            .fetch_all(pool)
            .await?;
    for (id, path) in episodes {
        if !seen.contains(path.as_str()) && under_complete_root(&path, shows) {
            sqlx::query(
                "UPDATE episode SET file_path = NULL, file_size = NULL, file_mtime = NULL,
                    quality = NULL, codec = NULL, hdr = NULL, source = NULL, container = NULL,
                    has_subs = 0, subtitle_tracks = '[]'
                 WHERE id = ?",
            )
            .bind(id)
            .execute(pool)
            .await?;
        }
    }

    sqlx::query(
        "UPDATE media_item SET in_library = CASE
            WHEN kind = 'movie' THEN EXISTS (
                SELECT 1 FROM movie_version v WHERE v.movie_id = media_item.id)
            ELSE EXISTS (
                SELECT 1 FROM episode e WHERE e.show_id = media_item.id AND e.file_path IS NOT NULL)
         END",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Fills in episode titles and synopses for shows that have files lacking them.
async fn enrich_episodes(ctx: &ScanContext) -> Result<()> {
    let retry_before = (Utc::now() - ChronoDuration::days(EPISODE_RETRY_DAYS)).to_rfc3339();
    let shows: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT DISTINCT m.id, m.tmdb_id, m.title
         FROM media_item m JOIN episode e ON e.show_id = m.id
         WHERE m.kind = 'show' AND e.file_path IS NOT NULL AND e.title IS NULL
           AND (m.episodes_enriched_at IS NULL OR m.episodes_enriched_at < ?)",
    )
    .bind(retry_before)
    .fetch_all(&ctx.pool)
    .await?;

    ctx.tracker.enter(ScanPhase::Episodes, shows.len());
    for (show_id, tmdb_id, title) in shows {
        ctx.tracker.working_on(&title);
        if let Err(err) = enrich_show(ctx, show_id, tmdb_id).await {
            ctx.tracker.error(format!("{title}: {err}"));
        }
        ctx.tracker.advance();
    }
    Ok(())
}

async fn enrich_show(ctx: &ScanContext, show_id: i64, tmdb_id: i64) -> Result<()> {
    let seasons: Vec<(i64, i32)> =
        sqlx::query_as("SELECT id, season_number FROM season WHERE show_id = ?")
            .bind(show_id)
            .fetch_all(&ctx.pool)
            .await?;
    for (season_id, number) in seasons {
        let Some(episodes) = ctx.providers.metadata.season_episodes(tmdb_id, number).await? else {
            continue;
        };
        let mut tx = ctx.pool.begin().await?;
        sqlx::query("UPDATE season SET episode_count = ? WHERE id = ?")
            .bind(episodes.len() as i32)
            .bind(season_id)
            .execute(&mut *tx)
            .await?;
        for episode in episodes {
            sqlx::query(
                "INSERT INTO episode (season_id, show_id, episode_number, tmdb_id, title, synopsis, runtime, air_date)
                 VALUES (?,?,?,?,?,?,?,?)
                 ON CONFLICT(season_id, episode_number) DO UPDATE SET
                    tmdb_id = excluded.tmdb_id, title = excluded.title,
                    synopsis = excluded.synopsis, runtime = excluded.runtime,
                    air_date = excluded.air_date",
            )
            .bind(season_id)
            .bind(show_id)
            .bind(episode.number)
            .bind(episode.tmdb_id)
            .bind(&episode.title)
            .bind(&episode.synopsis)
            .bind(episode.runtime)
            .bind(&episode.air_date)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
    }
    sqlx::query("UPDATE media_item SET episodes_enriched_at = ? WHERE id = ?")
        .bind(Utc::now().to_rfc3339())
        .bind(show_id)
        .execute(&ctx.pool)
        .await?;
    Ok(())
}

/// Adds IMDb and Rotten Tomatoes scores for titles that don't have them yet.
async fn fetch_ratings(ctx: &ScanContext) -> Result<()> {
    let Some(provider) = &ctx.providers.ratings else {
        return Ok(());
    };
    let items: Vec<(i64, String, String, Json<Ratings>)> = sqlx::query_as(
        "SELECT id, title, imdb_id, ratings FROM media_item
         WHERE imdb_id IS NOT NULL AND ratings_fetched_at IS NULL",
    )
    .fetch_all(&ctx.pool)
    .await?;

    ctx.tracker.enter(ScanPhase::Ratings, items.len());
    for (id, title, imdb_id, Json(mut ratings)) in items {
        ctx.tracker.working_on(&title);
        match provider.ratings(&imdb_id).await {
            Ok(found) => {
                if let Some(found) = found {
                    ratings.imdb = found.imdb.or(ratings.imdb);
                    ratings.rt = found.rt.or(ratings.rt);
                }
                sqlx::query("UPDATE media_item SET ratings = ?, ratings_fetched_at = ? WHERE id = ?")
                    .bind(Json(&ratings))
                    .bind(Utc::now().to_rfc3339())
                    .bind(id)
                    .execute(&ctx.pool)
                    .await?;
            }
            Err(err) => ctx.tracker.error(format!("Ratings for {title}: {err}")),
        }
        ctx.tracker.advance();
    }
    Ok(())
}

async fn sync_images(ctx: &ScanContext) -> Result<()> {
    ctx.tracker.enter(ScanPhase::Images, 0);
    let tracker = ctx.tracker.clone();
    ctx.images
        .sync(&ctx.pool, ctx.providers.metadata.clone(), move |done, total| {
            tracker.set_progress(done, total);
        })
        .await
}
