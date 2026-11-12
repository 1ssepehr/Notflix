use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::NaiveDate;
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use tokio::sync::Semaphore;

use super::{CastEntry, CollectionRef, EpisodeDetails, MetadataProvider, SeasonStub, TitleDetails};
use crate::error::{Error, Result};
use crate::model::{MediaKind, Ratings, WebResult};

const API_BASE: &str = "https://api.themoviedb.org/3";
const IMAGE_BASE: &str = "https://image.tmdb.org/t/p/";
const MAX_CONCURRENT_REQUESTS: usize = 15;
const MAX_ATTEMPTS: u32 = 4;
const CAST_LIMIT: usize = 15;
const SIMILAR_LIMIT: usize = 12;
const WEB_RESULTS_PER_KIND: usize = 4;
const WEB_PALETTE: [&str; 2] = ["#0e0c0a", "#3a3024"];

pub struct Tmdb {
    api_key: String,
    http: reqwest::Client,
    limit: Arc<Semaphore>,
}

impl Tmdb {
    pub fn new(api_key: String) -> Result<Self> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?;
        Ok(Self { api_key, http, limit: Arc::new(Semaphore::new(MAX_CONCURRENT_REQUESTS)) })
    }

    /// GETs a TMDB path. A 404 is `None`; rate limits and timeouts are retried.
    async fn get<T: DeserializeOwned>(&self, path: &str, params: &[(&str, &str)]) -> Result<Option<T>> {
        let _permit = self.limit.acquire().await.expect("semaphore never closed");
        let url = format!("{API_BASE}{path}");
        let mut attempt = 0;
        loop {
            attempt += 1;
            let response = self
                .http
                .get(&url)
                .query(&[("api_key", self.api_key.as_str())])
                .query(params)
                .send()
                .await;
            let response = match response {
                Ok(response) => response,
                Err(err) if err.is_timeout() && attempt < MAX_ATTEMPTS => {
                    tokio::time::sleep(Duration::from_secs(1 << attempt)).await;
                    continue;
                }
                Err(err) => return Err(err.into()),
            };
            match response.status() {
                StatusCode::NOT_FOUND => return Ok(None),
                StatusCode::UNAUTHORIZED => {
                    return Err(Error::NotConfigured(
                        "TMDB rejected the API key. Check it in Settings.".into(),
                    ))
                }
                StatusCode::TOO_MANY_REQUESTS if attempt < MAX_ATTEMPTS => {
                    let wait = response
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(10);
                    tracing::warn!(wait, "TMDB rate limit hit");
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
                _ => return Ok(Some(response.error_for_status()?.json().await?)),
            }
        }
    }

    async fn search_kind(&self, kind: MediaKind, query: &str, year: Option<i32>) -> Result<Vec<SearchHit>> {
        let (path, year_param) = match kind {
            MediaKind::Movie => ("/search/movie", "year"),
            MediaKind::Show => ("/search/tv", "first_air_date_year"),
        };
        let year_text = year.map(|y| y.to_string());
        let mut params = vec![("query", query), ("include_adult", "false")];
        if let Some(year_text) = &year_text {
            params.push((year_param, year_text));
        }
        let page: Option<SearchPage> = self.get(path, &params).await?;
        Ok(page.map(|p| p.results).unwrap_or_default())
    }
}

#[async_trait]
impl MetadataProvider for Tmdb {
    async fn find(&self, kind: MediaKind, title: &str, year: Option<i32>) -> Result<Option<i64>> {
        // Filenames lose punctuation ("McCabe and Mrs Miller"), and rip years can
        // be off by one, so widen the search until something matches.
        let ampersand = title.replace(" and ", " & ");
        let mut attempts = vec![(title, year)];
        if ampersand != title {
            attempts.push((ampersand.as_str(), year));
        }
        if year.is_some() {
            attempts.push((title, None));
            if ampersand != title {
                attempts.push((ampersand.as_str(), None));
            }
        }
        for (query, query_year) in attempts {
            let hits = self.search_kind(kind, query, query_year).await?;
            if let Some(id) = best_match(&hits, query) {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    async fn details(&self, kind: MediaKind, tmdb_id: i64) -> Result<Option<TitleDetails>> {
        let (path, append) = match kind {
            MediaKind::Movie => (
                format!("/movie/{tmdb_id}"),
                "credits,release_dates,similar,external_ids,videos",
            ),
            MediaKind::Show => (
                format!("/tv/{tmdb_id}"),
                "credits,similar,external_ids,content_ratings,videos",
            ),
        };
        let raw: Option<RawTitle> = self.get(&path, &[("append_to_response", append)]).await?;
        Ok(raw.map(|raw| raw.into_details(kind, tmdb_id)))
    }

    async fn season_episodes(&self, show_tmdb_id: i64, season: i32) -> Result<Option<Vec<EpisodeDetails>>> {
        let raw: Option<RawSeason> =
            self.get(&format!("/tv/{show_tmdb_id}/season/{season}"), &[]).await?;
        Ok(raw.map(|raw| raw.episodes.into_iter().map(RawEpisode::into_details).collect()))
    }

    async fn search(&self, query: &str) -> Result<Vec<WebResult>> {
        let mut results = Vec::new();
        for kind in [MediaKind::Movie, MediaKind::Show] {
            let hits = self.search_kind(kind, query, None).await?;
            results.extend(hits.into_iter().take(WEB_RESULTS_PER_KIND).map(|hit| WebResult {
                id: format!("w-{}-{}", kind.as_str(), hit.id),
                kind,
                year: hit.date().as_deref().and_then(year_of),
                title: hit.display_title(),
                ratings: Ratings { tmdb: rating(hit.vote_average), ..Default::default() },
                palette: WEB_PALETTE.iter().map(|c| c.to_string()).collect(),
            }));
        }
        Ok(results)
    }

    async fn download_image(&self, remote_path: &str, size: &str, dest: &Path) -> Result<()> {
        let url = format!("{IMAGE_BASE}{size}{remote_path}");
        let bytes = self.http.get(url).send().await?.error_for_status()?.bytes().await?;
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        // Rename into place so a failed download never leaves a truncated image.
        let tmp = dest.with_extension("part");
        tokio::fs::write(&tmp, &bytes).await?;
        tokio::fs::rename(&tmp, dest).await?;
        Ok(())
    }
}

fn normalize(title: &str) -> String {
    title.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Prefers an exact title match (ignoring punctuation) over TMDB's ranking.
fn best_match(hits: &[SearchHit], query: &str) -> Option<i64> {
    let wanted = normalize(query);
    hits.iter()
        .find(|hit| normalize(&hit.display_title()) == wanted)
        .or_else(|| hits.first())
        .map(|hit| hit.id)
}

fn year_of(date: &str) -> Option<i32> {
    date.get(..4)?.parse().ok()
}

fn rating(value: Option<f64>) -> Option<f64> {
    value.filter(|v| *v > 0.0).map(|v| (v * 10.0).round() / 10.0)
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

#[derive(Deserialize)]
struct SearchPage {
    #[serde(default)]
    results: Vec<SearchHit>,
}

#[derive(Deserialize)]
struct SearchHit {
    id: i64,
    title: Option<String>,
    name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    vote_average: Option<f64>,
}

impl SearchHit {
    fn display_title(&self) -> String {
        self.title.clone().or_else(|| self.name.clone()).unwrap_or_default()
    }

    fn date(&self) -> Option<String> {
        self.release_date.clone().or_else(|| self.first_air_date.clone())
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawTitle {
    title: Option<String>,
    original_title: Option<String>,
    name: Option<String>,
    original_name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    last_air_date: Option<String>,
    status: Option<String>,
    runtime: Option<i32>,
    episode_run_time: Vec<i32>,
    tagline: Option<String>,
    overview: Option<String>,
    genres: Vec<Named>,
    vote_average: Option<f64>,
    imdb_id: Option<String>,
    external_ids: ExternalIds,
    credits: Credits,
    created_by: Vec<Named>,
    production_companies: Vec<Named>,
    networks: Vec<Named>,
    release_dates: Listing<CountryReleases>,
    content_ratings: Listing<CountryRating>,
    videos: Listing<Video>,
    similar: Listing<Identified>,
    belongs_to_collection: Option<RawCollection>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    seasons: Vec<RawSeasonStub>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Named {
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ExternalIds {
    imdb_id: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Credits {
    cast: Vec<RawCast>,
    crew: Vec<RawCrew>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawCast {
    id: i64,
    name: String,
    character: Option<String>,
    profile_path: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawCrew {
    name: String,
    job: Option<String>,
    department: Option<String>,
}

#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Listing<T> {
    #[serde(default = "Vec::new")]
    results: Vec<T>,
}

impl<T> Default for Listing<T> {
    fn default() -> Self {
        Self { results: Vec::new() }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CountryReleases {
    iso_3166_1: String,
    release_dates: Vec<ReleaseDate>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReleaseDate {
    certification: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CountryRating {
    iso_3166_1: String,
    rating: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Video {
    key: String,
    site: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Identified {
    id: i64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawCollection {
    id: i64,
    name: String,
    overview: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawSeasonStub {
    id: Option<i64>,
    season_number: i32,
    air_date: Option<String>,
    episode_count: i32,
    overview: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawSeason {
    episodes: Vec<RawEpisode>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawEpisode {
    id: Option<i64>,
    episode_number: i32,
    name: Option<String>,
    overview: Option<String>,
    runtime: Option<i32>,
    air_date: Option<String>,
}

impl RawEpisode {
    fn into_details(self) -> EpisodeDetails {
        EpisodeDetails {
            tmdb_id: self.id,
            number: self.episode_number,
            title: non_empty(self.name),
            synopsis: non_empty(self.overview),
            runtime: self.runtime,
            air_date: non_empty(self.air_date).map(|date| display_date(&date)),
        }
    }
}

fn display_date(date: &str) -> String {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|d| d.format("%b %-d, %Y").to_string())
        .unwrap_or_else(|_| date.to_string())
}

impl RawTitle {
    fn into_details(self, kind: MediaKind, tmdb_id: i64) -> TitleDetails {
        let is_movie = kind == MediaKind::Movie;
        let title = non_empty(if is_movie { self.title } else { self.name })
            .or(if is_movie { self.original_title } else { self.original_name })
            .unwrap_or_else(|| "Unknown".to_string());

        let start = if is_movie { &self.release_date } else { &self.first_air_date };
        let year = start.as_deref().and_then(year_of);
        let ended = matches!(self.status.as_deref(), Some("Ended" | "Canceled"));
        let year_end = if !is_movie && ended {
            self.last_air_date.as_deref().and_then(year_of)
        } else {
            None
        };

        let crew = &self.credits.crew;
        let by_job = |job: &str| crew.iter().find(|c| c.job.as_deref() == Some(job)).map(|c| c.name.clone());
        let writers = crew
            .iter()
            .filter(|c| c.department.as_deref() == Some("Writing"))
            .map(|c| c.name.clone())
            .take(3)
            .collect();
        let creators: Vec<_> = self.created_by.iter().map(|c| c.name.as_str()).collect();

        let cert = if is_movie {
            self.release_dates
                .results
                .iter()
                .filter(|c| c.iso_3166_1 == "US")
                .flat_map(|c| &c.release_dates)
                .find_map(|r| non_empty(r.certification.clone()))
        } else {
            self.content_ratings
                .results
                .iter()
                .find(|c| c.iso_3166_1 == "US")
                .and_then(|c| non_empty(c.rating.clone()))
        };

        let trailer_url = self
            .videos
            .results
            .iter()
            .find(|v| v.site == "YouTube" && v.kind == "Trailer")
            .map(|v| format!("https://youtu.be/{}", v.key));

        let studios = if is_movie { &self.production_companies } else { &self.networks };

        TitleDetails {
            kind,
            tmdb_id,
            imdb_id: non_empty(self.external_ids.imdb_id).or(non_empty(self.imdb_id)),
            title,
            year,
            year_end,
            cert,
            runtime: if is_movie { self.runtime } else { self.episode_run_time.first().copied() },
            tagline: non_empty(self.tagline),
            synopsis: non_empty(self.overview),
            genres: self.genres.into_iter().map(|g| g.name).collect(),
            tmdb_rating: rating(self.vote_average),
            director: if is_movie { by_job("Director") } else { None },
            creator: (!is_movie && !creators.is_empty()).then(|| creators.join(", ")),
            writers,
            composer: by_job("Original Music Composer"),
            studio: studios.first().map(|s| s.name.clone()),
            cast: self
                .credits
                .cast
                .into_iter()
                .take(CAST_LIMIT)
                .map(|c| CastEntry {
                    actor: c.name,
                    character: c.character.unwrap_or_default(),
                    person_id: c.id,
                    profile_path: non_empty(c.profile_path),
                })
                .collect(),
            collection: self.belongs_to_collection.map(|c| CollectionRef {
                tmdb_id: c.id,
                name: c.name,
                overview: non_empty(c.overview),
            }),
            similar_tmdb_ids: self.similar.results.iter().take(SIMILAR_LIMIT).map(|s| s.id).collect(),
            trailer_url,
            poster_path: non_empty(self.poster_path),
            backdrop_path: non_empty(self.backdrop_path),
            seasons: self
                .seasons
                .into_iter()
                .filter(|s| s.season_number != 0) // "Specials"
                .map(|s| SeasonStub {
                    tmdb_id: s.id,
                    number: s.season_number,
                    year: s.air_date.as_deref().and_then(year_of),
                    episode_count: s.episode_count,
                    overview: non_empty(s.overview),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_a_movie() {
        let raw: RawTitle = serde_json::from_str(
            r#"{
              "title": "The Dark Knight", "release_date": "2008-07-16", "runtime": 152,
              "tagline": "", "overview": "Batman.", "vote_average": 8.516,
              "genres": [{"id": 1, "name": "Drama"}],
              "external_ids": {"imdb_id": "tt0468569"},
              "credits": {
                "cast": [{"id": 3, "name": "Christian Bale", "character": null, "profile_path": "/a.jpg"}],
                "crew": [
                  {"name": "Christopher Nolan", "job": "Director", "department": "Directing"},
                  {"name": "Jonathan Nolan", "job": "Screenplay", "department": "Writing"},
                  {"name": "Hans Zimmer", "job": "Original Music Composer", "department": "Sound"}
                ]
              },
              "release_dates": {"results": [
                {"iso_3166_1": "FR", "release_dates": [{"certification": "U"}]},
                {"iso_3166_1": "US", "release_dates": [{"certification": ""}, {"certification": "PG-13"}]}
              ]},
              "videos": {"results": [
                {"key": "x", "site": "Vimeo", "type": "Trailer"},
                {"key": "abc", "site": "YouTube", "type": "Trailer"}
              ]},
              "similar": {"results": [{"id": 1}, {"id": 2}]},
              "belongs_to_collection": {"id": 263, "name": "The Dark Knight Collection"},
              "production_companies": [{"name": "Warner Bros."}],
              "poster_path": "/p.jpg", "backdrop_path": null
            }"#,
        )
        .unwrap();
        let d = raw.into_details(MediaKind::Movie, 155);
        assert_eq!(d.title, "The Dark Knight");
        assert_eq!(d.year, Some(2008));
        assert_eq!(d.tagline, None);
        assert_eq!(d.tmdb_rating, Some(8.5));
        assert_eq!(d.director.as_deref(), Some("Christopher Nolan"));
        assert_eq!(d.composer.as_deref(), Some("Hans Zimmer"));
        assert_eq!(d.writers, vec!["Jonathan Nolan"]);
        assert_eq!(d.cert.as_deref(), Some("PG-13"));
        assert_eq!(d.imdb_id.as_deref(), Some("tt0468569"));
        assert_eq!(d.trailer_url.as_deref(), Some("https://youtu.be/abc"));
        assert_eq!(d.similar_tmdb_ids, vec![1, 2]);
        assert_eq!(d.cast[0].character, "");
        assert_eq!(d.collection.unwrap().tmdb_id, 263);
        assert_eq!(d.studio.as_deref(), Some("Warner Bros."));
    }

    #[test]
    fn maps_a_show() {
        let raw: RawTitle = serde_json::from_str(
            r#"{
              "name": "Chernobyl", "first_air_date": "2019-05-06", "last_air_date": "2019-06-03",
              "status": "Ended", "episode_run_time": [60],
              "created_by": [{"name": "Craig Mazin"}], "networks": [{"name": "HBO"}],
              "content_ratings": {"results": [{"iso_3166_1": "US", "rating": "TV-MA"}]},
              "seasons": [
                {"id": 1, "season_number": 0, "episode_count": 2},
                {"id": 2, "season_number": 1, "episode_count": 5, "air_date": "2019-05-06"}
              ]
            }"#,
        )
        .unwrap();
        let d = raw.into_details(MediaKind::Show, 87108);
        assert_eq!((d.year, d.year_end), (Some(2019), Some(2019)));
        assert_eq!(d.creator.as_deref(), Some("Craig Mazin"));
        assert_eq!(d.cert.as_deref(), Some("TV-MA"));
        assert_eq!(d.runtime, Some(60));
        assert_eq!(d.seasons.len(), 1, "specials are skipped");
        assert_eq!(d.seasons[0].year, Some(2019));
    }

    #[test]
    fn exact_title_beats_ranking() {
        let hit = |id, title: &str| SearchHit {
            id,
            title: Some(title.into()),
            name: None,
            release_date: None,
            first_air_date: None,
            vote_average: None,
        };
        let hits = [hit(1, "Silo Stories"), hit(2, "Silo")];
        assert_eq!(best_match(&hits, "Silo"), Some(2));
        assert_eq!(best_match(&hits, "Something"), Some(1));
        assert_eq!(best_match(&[hit(3, "WALL·E")], "WALLE"), Some(3));
        assert_eq!(best_match(&[], "Silo"), None);
    }

    #[test]
    fn formats_air_dates() {
        assert_eq!(display_date("2025-01-07"), "Jan 7, 2025");
        assert_eq!(display_date("soon"), "soon");
    }
}
