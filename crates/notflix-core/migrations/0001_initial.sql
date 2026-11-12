-- One row per title. A TMDB id is only unique within a kind: movie 550 and
-- show 550 are unrelated, so uniqueness is on (kind, tmdb_id).
CREATE TABLE collection (
    id        INTEGER PRIMARY KEY,
    tmdb_id   INTEGER NOT NULL UNIQUE,
    name      TEXT NOT NULL,
    overview  TEXT
);

CREATE TABLE media_item (
    id                    INTEGER PRIMARY KEY,
    slug                  TEXT NOT NULL UNIQUE,
    kind                  TEXT NOT NULL CHECK (kind IN ('movie', 'show')),
    tmdb_id               INTEGER NOT NULL,
    imdb_id               TEXT,
    title                 TEXT NOT NULL,
    year                  INTEGER,
    year_end              INTEGER,
    cert                  TEXT,
    runtime               INTEGER,
    tagline               TEXT,
    synopsis              TEXT,
    genres                TEXT NOT NULL DEFAULT '[]',
    ratings               TEXT NOT NULL DEFAULT '{}',
    director              TEXT,
    creator               TEXT,
    writers               TEXT NOT NULL DEFAULT '[]',
    composer              TEXT,
    studio                TEXT,
    cast_members          TEXT NOT NULL DEFAULT '[]',
    collection_id         INTEGER REFERENCES collection(id),
    similar_tmdb_ids      TEXT NOT NULL DEFAULT '[]',
    trailer_url           TEXT,
    -- Remote TMDB paths, kept so missing images can be re-fetched on any scan.
    poster_remote         TEXT,
    backdrop_remote       TEXT,
    palette               TEXT NOT NULL DEFAULT '[]',
    in_library            INTEGER NOT NULL DEFAULT 1,
    on_watchlist          INTEGER NOT NULL DEFAULT 0,
    date_added            TEXT,
    metadata_fetched_at   TEXT,
    episodes_enriched_at  TEXT,
    ratings_fetched_at    TEXT,
    UNIQUE (kind, tmdb_id)
);
CREATE INDEX idx_media_item_title ON media_item(title);

CREATE TABLE movie_version (
    id               INTEGER PRIMARY KEY,
    movie_id         INTEGER NOT NULL REFERENCES media_item(id) ON DELETE CASCADE,
    file_path        TEXT NOT NULL UNIQUE,
    file_size        INTEGER,
    file_mtime       INTEGER,
    quality          TEXT,
    codec            TEXT,
    hdr              TEXT,
    source           TEXT,
    container        TEXT,
    bit_depth        INTEGER,
    audio_channels   TEXT,
    is_3d            INTEGER NOT NULL DEFAULT 0,
    edition          TEXT,
    subtitle_tracks  TEXT NOT NULL DEFAULT '[]',
    is_primary       INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_movie_version_movie ON movie_version(movie_id);

CREATE TABLE season (
    id             INTEGER PRIMARY KEY,
    show_id        INTEGER NOT NULL REFERENCES media_item(id) ON DELETE CASCADE,
    tmdb_id        INTEGER,
    season_number  INTEGER NOT NULL,
    year           INTEGER,
    episode_count  INTEGER,
    overview       TEXT,
    UNIQUE (show_id, season_number)
);

-- file_path is NULL for episodes known from TMDB but not on disk.
CREATE TABLE episode (
    id               INTEGER PRIMARY KEY,
    season_id        INTEGER NOT NULL REFERENCES season(id) ON DELETE CASCADE,
    show_id          INTEGER NOT NULL REFERENCES media_item(id) ON DELETE CASCADE,
    tmdb_id          INTEGER,
    episode_number   INTEGER NOT NULL,
    title            TEXT,
    runtime          INTEGER,
    air_date         TEXT,
    synopsis         TEXT,
    file_path        TEXT UNIQUE,
    file_size        INTEGER,
    file_mtime       INTEGER,
    quality          TEXT,
    codec            TEXT,
    hdr              TEXT,
    source           TEXT,
    container        TEXT,
    has_subs         INTEGER NOT NULL DEFAULT 0,
    subtitle_tracks  TEXT NOT NULL DEFAULT '[]',
    UNIQUE (season_id, episode_number)
);
CREATE INDEX idx_episode_show ON episode(show_id);

-- Files TMDB could not match; skipped for 7 days or until the file changes.
CREATE TABLE failed_lookup (
    file_path   TEXT PRIMARY KEY,
    file_mtime  INTEGER NOT NULL,
    failed_at   TEXT NOT NULL
);

CREATE VIRTUAL TABLE media_fts USING fts5(
    slug UNINDEXED,
    title,
    synopsis,
    genres,
    director_creator,
    cast_names,
    tokenize = 'unicode61 remove_diacritics 2'
);
