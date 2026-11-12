//! The on-disk image cache. Which images a title needs is derived from the
//! database, so any scan can fill in what an earlier one failed to download.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use sqlx::types::Json;
use sqlx::SqlitePool;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::error::Result;
use crate::library::{backdrop_rel, cast_photo_rel, poster_rel, StoredCast};
use crate::metadata::MetadataProvider;
use crate::model::MediaKind;

const POSTER_SIZE: &str = "w500";
const BACKDROP_SIZE: &str = "w1280";
const CAST_SIZE: &str = "w185";
const MAX_CONCURRENT_DOWNLOADS: usize = 8;

#[derive(Clone)]
pub struct ImageCache {
    root: PathBuf,
}

#[derive(sqlx::FromRow)]
struct ImageRow {
    kind: MediaKind,
    tmdb_id: i64,
    poster_remote: Option<String>,
    backdrop_remote: Option<String>,
    cast_members: Json<Vec<StoredCast>>,
}

struct Job {
    remote: String,
    size: &'static str,
    dest: PathBuf,
}

impl ImageCache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Resolves a relative image path from a URL, refusing anything that could
    /// reach outside the cache.
    pub fn resolve(&self, relative: &str) -> Option<PathBuf> {
        tracing::debug!(relative, "image requested");
        let path = Path::new(relative);
        path.components()
            .all(|c| matches!(c, Component::Normal(_)))
            .then(|| self.root.join(path))
    }

    /// Lists every image the library references that isn't on disk yet.
    async fn missing(&self, pool: &SqlitePool) -> Result<Vec<Job>> {
        let rows: Vec<ImageRow> = sqlx::query_as(
            "SELECT kind, tmdb_id, poster_remote, backdrop_remote, cast_members FROM media_item",
        )
        .fetch_all(pool)
        .await?;

        let mut jobs = Vec::new();
        let mut add = |remote: Option<String>, size, rel: String| {
            let dest = self.root.join(rel);
            if let Some(remote) = remote {
                if !dest.exists() {
                    jobs.push(Job { remote, size, dest });
                }
            }
        };
        for row in rows {
            add(row.poster_remote, POSTER_SIZE, poster_rel(row.kind, row.tmdb_id));
            add(row.backdrop_remote, BACKDROP_SIZE, backdrop_rel(row.kind, row.tmdb_id));
            for member in row.cast_members.0 {
                add(member.profile_path, CAST_SIZE, cast_photo_rel(member.person_id));
            }
        }
        // The same actor appears in many titles.
        jobs.sort_by(|a, b| a.dest.cmp(&b.dest));
        jobs.dedup_by(|a, b| a.dest == b.dest);
        Ok(jobs)
    }

    /// Downloads everything missing, calling `on_progress(done, total)`.
    /// Individual failures are logged and retried on the next scan.
    pub(crate) async fn sync(
        &self,
        pool: &SqlitePool,
        provider: Arc<dyn MetadataProvider>,
        mut on_progress: impl FnMut(usize, usize),
    ) -> Result<()> {
        let jobs = self.missing(pool).await?;
        let total = jobs.len();
        on_progress(0, total);

        let limit = Arc::new(Semaphore::new(MAX_CONCURRENT_DOWNLOADS));
        let mut tasks = JoinSet::new();
        for job in jobs {
            let provider = provider.clone();
            let limit = limit.clone();
            tasks.spawn(async move {
                let _permit = limit.acquire_owned().await.expect("semaphore never closed");
                if let Err(err) = provider.download_image(&job.remote, job.size, &job.dest).await {
                    tracing::debug!(remote = job.remote, %err, "image download failed");
                }
            });
        }
        let mut done = 0;
        while tasks.join_next().await.is_some() {
            done += 1;
            on_progress(done, total);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_paths_outside_the_cache() {
        let cache = ImageCache::new(PathBuf::from("/cache"));
        assert_eq!(
            cache.resolve("movies/155/poster.jpg"),
            Some(PathBuf::from("/cache/movies/155/poster.jpg"))
        );
        assert_eq!(cache.resolve("../secrets"), None);
        assert_eq!(cache.resolve("movies/../../secrets"), None);
        assert_eq!(cache.resolve("/etc/passwd"), None);
    }
}
