//! The data contract between the core and the UI. Field names here are the
//! names the React code reads, so serialized output is camelCase throughout.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum MediaKind {
    Movie,
    Show,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MediaKind::Movie => "movie",
            MediaKind::Show => "show",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ratings {
    pub imdb: Option<f64>,
    pub rt: Option<i32>,
    pub tmdb: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CastMember {
    pub actor: String,
    pub character: String,
    pub photo: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    /// Position in `MediaItem::versions`, passed back when playing.
    pub idx: usize,
    pub quality: String,
    pub codec: Option<String>,
    pub hdr: Option<String>,
    pub size: Option<String>,
    pub source: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub num: i32,
    pub season_num: i32,
    pub title: Option<String>,
    pub runtime: Option<i32>,
    pub air_date: Option<String>,
    pub quality: Option<String>,
    pub hdr: Option<String>,
    pub subs: bool,
    pub desc: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    pub number: i32,
    pub year: Option<i32>,
    pub episode_count: i32,
    pub episodes: Vec<Episode>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    /// Stable slug, for example "the-dark-knight".
    pub id: String,
    #[serde(rename = "type")]
    pub kind: MediaKind,
    pub title: String,
    pub year: Option<i32>,
    pub year_range: Option<String>,
    pub cert: Option<String>,
    pub runtime: Option<i32>,
    pub genres: Vec<String>,
    pub tagline: Option<String>,
    pub synopsis: Option<String>,
    pub ratings: Ratings,
    pub director: Option<String>,
    pub creator: Option<String>,
    pub writers: Vec<String>,
    pub composer: Option<String>,
    pub studio: Option<String>,
    pub cast: Vec<CastMember>,
    pub collection: Option<String>,
    pub versions: Vec<Version>,
    pub subtitles: Vec<String>,
    pub similar: Vec<String>,
    pub date_added: Option<String>,
    pub added: Option<String>,
    pub trailer: Option<String>,
    pub palette: Vec<String>,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub in_library: bool,
    pub watchlist: bool,
    pub seasons: Vec<Season>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub sub: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub items: Vec<MediaItem>,
    pub collections: HashMap<String, Collection>,
}

/// A TMDB result that isn't in the library.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebResult {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: MediaKind,
    pub title: String,
    pub year: Option<i32>,
    pub ratings: Ratings,
    pub palette: Vec<String>,
}

/// What to play. Movies use `version_idx`; shows use `season` + `episode`, or
/// neither for the first available episode.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PlayRequest {
    pub version_idx: Option<usize>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanPhase {
    #[default]
    Idle,
    Discovering,
    Files,
    Pruning,
    Episodes,
    Ratings,
    Images,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub running: bool,
    pub phase: ScanPhase,
    /// Progress within the current phase.
    pub total: usize,
    pub processed: usize,
    pub current_file: String,
    pub errors: Vec<String>,
    /// Files TMDB had no match for.
    pub unmatched: Vec<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}
