use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;

use super::{ExternalRatings, RatingsProvider};
use crate::error::Result;

const API_BASE: &str = "https://www.omdbapi.com";

/// IMDb and Rotten Tomatoes scores. The free tier allows 1000 requests a day,
/// and each title is fetched once.
pub struct Omdb {
    api_key: String,
    http: reqwest::Client,
}

impl Omdb {
    pub fn new(api_key: String) -> Result<Self> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(15)).build()?;
        Ok(Self { api_key, http })
    }
}

#[async_trait]
impl RatingsProvider for Omdb {
    async fn ratings(&self, imdb_id: &str) -> Result<Option<ExternalRatings>> {
        let response: OmdbResponse = self
            .http
            .get(API_BASE)
            .query(&[("apikey", self.api_key.as_str()), ("i", imdb_id)])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(response.into_ratings())
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OmdbResponse {
    #[serde(rename = "Response")]
    response: String,
    #[serde(rename = "imdbRating")]
    imdb_rating: Option<String>,
    #[serde(rename = "Ratings")]
    ratings: Vec<OmdbRating>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OmdbRating {
    #[serde(rename = "Source")]
    source: String,
    #[serde(rename = "Value")]
    value: String,
}

impl OmdbResponse {
    fn into_ratings(self) -> Option<ExternalRatings> {
        if self.response != "True" {
            return None;
        }
        Some(ExternalRatings {
            imdb: self.imdb_rating.and_then(|r| r.parse().ok()),
            rt: self
                .ratings
                .iter()
                .find(|r| r.source == "Rotten Tomatoes")
                .and_then(|r| r.value.trim_end_matches('%').parse().ok()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Option<ExternalRatings> {
        serde_json::from_str::<OmdbResponse>(json).unwrap().into_ratings()
    }

    #[test]
    fn reads_scores() {
        let ratings = parse(
            r#"{"Response":"True","imdbRating":"9.0",
                "Ratings":[{"Source":"Rotten Tomatoes","Value":"94%"}]}"#,
        )
        .unwrap();
        assert_eq!(ratings, ExternalRatings { imdb: Some(9.0), rt: Some(94) });
    }

    #[test]
    fn handles_missing_scores() {
        let ratings = parse(r#"{"Response":"True","imdbRating":"N/A"}"#).unwrap();
        assert_eq!(ratings, ExternalRatings::default());
        assert_eq!(parse(r#"{"Response":"False","Error":"not found"}"#), None);
    }
}
