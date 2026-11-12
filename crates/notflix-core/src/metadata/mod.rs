//! Metadata sources, behind traits so the scanner doesn't depend on any one
//! service and tests can run offline. Add a source by implementing a trait here.

mod omdb;
mod tmdb;

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;

pub use omdb::Omdb;
pub use tmdb::Tmdb;

use crate::error::Result;
use crate::model::{MediaKind, WebResult};

#[derive(Clone, Debug, Default)]
pub struct CastEntry {
    pub actor: String,
    pub character: String,
    pub person_id: i64,
    pub profile_path: Option<String>,
}

#[derive(Clone, Debug)]
pub struct CollectionRef {
    pub tmdb_id: i64,
    pub name: String,
    pub overview: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SeasonStub {
    pub tmdb_id: Option<i64>,
    pub number: i32,
    pub year: Option<i32>,
    pub episode_count: i32,
    pub overview: Option<String>,
}

/// Everything known about a movie or show, in one shape for both kinds.
#[derive(Clone, Debug)]
pub struct TitleDetails {
    pub kind: MediaKind,
    pub tmdb_id: i64,
    pub imdb_id: Option<String>,
    pub title: String,
    pub year: Option<i32>,
    pub year_end: Option<i32>,
    pub cert: Option<String>,
    pub runtime: Option<i32>,
    pub tagline: Option<String>,
    pub synopsis: Option<String>,
    pub genres: Vec<String>,
    pub tmdb_rating: Option<f64>,
    pub director: Option<String>,
    pub creator: Option<String>,
    pub writers: Vec<String>,
    pub composer: Option<String>,
    pub studio: Option<String>,
    pub cast: Vec<CastEntry>,
    pub collection: Option<CollectionRef>,
    pub similar_tmdb_ids: Vec<i64>,
    pub trailer_url: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub seasons: Vec<SeasonStub>,
}

#[derive(Clone, Debug, Default)]
pub struct EpisodeDetails {
    pub tmdb_id: Option<i64>,
    pub number: i32,
    pub title: Option<String>,
    pub synopsis: Option<String>,
    pub runtime: Option<i32>,
    /// Display form, for example "Jan 17, 2025".
    pub air_date: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalRatings {
    pub imdb: Option<f64>,
    pub rt: Option<i32>,
}

#[async_trait]
pub trait MetadataProvider: Send + Sync {
    /// The best match for a parsed title, or None if there is none.
    async fn find(&self, kind: MediaKind, title: &str, year: Option<i32>) -> Result<Option<i64>>;
    async fn details(&self, kind: MediaKind, tmdb_id: i64) -> Result<Option<TitleDetails>>;
    async fn season_episodes(&self, show_tmdb_id: i64, season: i32) -> Result<Option<Vec<EpisodeDetails>>>;
    /// Results for free-text search, with `id` set to `w-{kind}-{tmdb_id}`.
    async fn search(&self, query: &str) -> Result<Vec<WebResult>>;
    async fn download_image(&self, remote_path: &str, size: &str, dest: &Path) -> Result<()>;
}

#[async_trait]
pub trait RatingsProvider: Send + Sync {
    async fn ratings(&self, imdb_id: &str) -> Result<Option<ExternalRatings>>;
}

/// The set of external services a scan or search talks to.
#[derive(Clone)]
pub struct Providers {
    pub metadata: Arc<dyn MetadataProvider>,
    /// None when no OMDB key is configured.
    pub ratings: Option<Arc<dyn RatingsProvider>>,
}
