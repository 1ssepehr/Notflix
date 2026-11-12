//! Writes new titles to the database, whichever kind they are.

use chrono::Utc;
use sqlx::types::Json;
use sqlx::{Sqlite, SqlitePool, Transaction};
use unicode_normalization::UnicodeNormalization;

use crate::error::Result;
use crate::library::StoredCast;
use crate::metadata::TitleDetails;
use crate::model::{MediaKind, Ratings};

pub(super) async fn find_item(pool: &SqlitePool, kind: MediaKind, tmdb_id: i64) -> Result<Option<i64>> {
    Ok(sqlx::query_scalar("SELECT id FROM media_item WHERE kind = ? AND tmdb_id = ?")
        .bind(kind)
        .bind(tmdb_id)
        .fetch_optional(pool)
        .await?)
}

/// Inserts a title, its collection, its season skeleton and its search entry
/// in one transaction.
pub(super) async fn create_item(pool: &SqlitePool, d: &TitleDetails, date_added: &str) -> Result<i64> {
    let mut tx = pool.begin().await?;

    let slug = unique_slug(&mut tx, &slugify(&d.title), d.year, d.tmdb_id).await?;
    let collection_id = match &d.collection {
        Some(c) => {
            sqlx::query(
                "INSERT INTO collection (tmdb_id, name, overview) VALUES (?, ?, ?)
                 ON CONFLICT(tmdb_id) DO NOTHING",
            )
            .bind(c.tmdb_id)
            .bind(&c.name)
            .bind(&c.overview)
            .execute(&mut *tx)
            .await?;
            let id: i64 = sqlx::query_scalar("SELECT id FROM collection WHERE tmdb_id = ?")
                .bind(c.tmdb_id)
                .fetch_one(&mut *tx)
                .await?;
            Some(id)
        }
        None => None,
    };

    let ratings = Ratings { tmdb: d.tmdb_rating, ..Default::default() };
    let cast: Vec<StoredCast> = d
        .cast
        .iter()
        .map(|c| StoredCast {
            actor: c.actor.clone(),
            character: c.character.clone(),
            person_id: c.person_id,
            profile_path: c.profile_path.clone(),
        })
        .collect();

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO media_item (
            slug, kind, tmdb_id, imdb_id, title, year, year_end, cert, runtime, tagline, synopsis,
            genres, ratings, director, creator, writers, composer, studio, cast_members,
            collection_id, similar_tmdb_ids, trailer_url, poster_remote, backdrop_remote, palette,
            date_added, metadata_fetched_at
         ) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
         RETURNING id",
    )
    .bind(&slug)
    .bind(d.kind)
    .bind(d.tmdb_id)
    .bind(&d.imdb_id)
    .bind(&d.title)
    .bind(d.year)
    .bind(d.year_end)
    .bind(&d.cert)
    .bind(d.runtime)
    .bind(&d.tagline)
    .bind(&d.synopsis)
    .bind(Json(&d.genres))
    .bind(Json(&ratings))
    .bind(&d.director)
    .bind(&d.creator)
    .bind(Json(&d.writers))
    .bind(&d.composer)
    .bind(&d.studio)
    .bind(Json(&cast))
    .bind(collection_id)
    .bind(Json(&d.similar_tmdb_ids))
    .bind(&d.trailer_url)
    .bind(&d.poster_path)
    .bind(&d.backdrop_path)
    .bind(Json(palette(d.tmdb_id)))
    .bind(date_added)
    .bind(Utc::now().to_rfc3339())
    .fetch_one(&mut *tx)
    .await?;

    for season in &d.seasons {
        sqlx::query(
            "INSERT INTO season (show_id, tmdb_id, season_number, year, episode_count, overview)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(season.tmdb_id)
        .bind(season.number)
        .bind(season.year)
        .bind(season.episode_count)
        .bind(&season.overview)
        .execute(&mut *tx)
        .await?;
    }

    let people = d.director.as_deref().or(d.creator.as_deref()).unwrap_or_default();
    let cast_names = d.cast.iter().map(|c| c.actor.as_str()).collect::<Vec<_>>().join(" ");
    sqlx::query(
        "INSERT INTO media_fts (slug, title, synopsis, genres, director_creator, cast_names)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&slug)
    .bind(&d.title)
    .bind(d.synopsis.as_deref().unwrap_or_default())
    .bind(d.genres.join(" "))
    .bind(people)
    .bind(cast_names)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(id)
}

fn slugify(title: &str) -> String {
    let ascii: String = title.nfkd().filter(char::is_ascii).collect::<String>().to_lowercase();
    let mut slug = String::with_capacity(ascii.len());
    let mut pending_dash = false;
    for c in ascii.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(c);
        } else if c.is_whitespace() || c == '-' {
            pending_dash = true;
        }
    }
    slug
}

/// `base`, then `base-year`, then `base-tmdbid`, which is always free for a new
/// title of the same kind and practically free across kinds.
async fn unique_slug(
    tx: &mut Transaction<'_, Sqlite>,
    base: &str,
    year: Option<i32>,
    tmdb_id: i64,
) -> Result<String> {
    let base = if base.is_empty() { "title" } else { base };
    let mut candidates = vec![base.to_string()];
    if let Some(year) = year {
        candidates.push(format!("{base}-{year}"));
    }
    candidates.push(format!("{base}-{tmdb_id}"));
    for candidate in &candidates {
        let taken: Option<i64> = sqlx::query_scalar("SELECT id FROM media_item WHERE slug = ?")
            .bind(candidate)
            .fetch_optional(&mut **tx)
            .await?;
        if taken.is_none() {
            return Ok(candidate.clone());
        }
    }
    Ok(format!("{base}-{tmdb_id}-2"))
}

fn hsl_to_hex(hue: f64, saturation: f64, lightness: f64) -> String {
    let c = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = lightness - c / 2.0;
    let (r, g, b) = match hue as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let channel = |v: f64| ((v + m) * 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", channel(r), channel(g), channel(b))
}

/// A dark two-colour fallback gradient, stable per title (golden-angle hues).
fn palette(tmdb_id: i64) -> Vec<String> {
    let hue = (tmdb_id as f64 * 137.508) % 360.0;
    let hue2 = (hue + 55.0) % 360.0;
    vec![hsl_to_hex(hue, 0.40, 0.06), hsl_to_hex(hue2, 0.55, 0.21)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slugify("The Dark Knight"), "the-dark-knight");
        assert_eq!(slugify("WALL·E"), "walle");
        assert_eq!(slugify("Amélie"), "amelie");
        assert_eq!(slugify("Spider-Man: Far From Home"), "spider-man-far-from-home");
        assert_eq!(slugify("  --Dune-- "), "dune");
        assert_eq!(slugify("千と千尋"), "");
    }

    #[test]
    fn palettes_are_stable_valid_colours() {
        let p = palette(155);
        assert_eq!(p, palette(155));
        assert_eq!(p.len(), 2);
        assert!(p.iter().all(|c| c.len() == 7 && c.starts_with('#')));
    }
}
