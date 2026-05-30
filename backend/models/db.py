from sqlalchemy import (
    Column, String, Integer, Text, Boolean, BigInteger,
    ForeignKey, UniqueConstraint,
)
from sqlalchemy.orm import DeclarativeBase, relationship
from sqlalchemy.ext.asyncio import AsyncAttrs


class Base(AsyncAttrs, DeclarativeBase):
    pass


class MediaItem(Base):
    """
    One row per unique title (movie or show).
    Multiple files for the same TMDB ID → multiple MovieVersion rows.
    """
    __tablename__ = "media_item"

    id = Column(Integer, primary_key=True, autoincrement=True)
    slug = Column(String, unique=True, nullable=False, index=True)
    tmdb_id = Column(Integer, unique=True, index=True)
    imdb_id = Column(String, index=True)
    type = Column(String, nullable=False)           # 'movie' | 'show'
    title = Column(String, nullable=False, index=True)
    year = Column(Integer)
    year_end = Column(Integer)                      # shows: last year; NULL = ongoing
    cert = Column(String)                           # 'R', 'PG-13', 'TV-MA' …
    runtime = Column(Integer)                       # minutes (movies) or avg episode (shows)
    tagline = Column(String)
    synopsis = Column(Text)
    genres = Column(Text)                           # JSON: ["Drama", "Crime"]
    ratings = Column(Text)                          # JSON: {"imdb": 8.2, "rt": 93, "tmdb": 8.0}
    director = Column(String)                       # movies
    creator = Column(String)                        # shows
    writers = Column(Text)                          # JSON: ["Name", …]
    composer = Column(String)
    studio = Column(String)
    cast = Column(Text)                             # JSON: [{"actor": "…", "character": "…"}, …]
    collection_id = Column(Integer, ForeignKey("collection.id"), nullable=True)
    # Stored as JSON list of TMDB IDs; resolved to slugs at query time
    similar_tmdb_ids = Column(Text)
    trailer_url = Column(String)
    # Relative path within image_cache_dir, e.g. "movies/155/poster.jpg"
    poster_local = Column(String)
    backdrop_local = Column(String)
    palette = Column(Text)                          # JSON: ["#0a0806", "#3a2a18"]
    in_library = Column(Boolean, default=True)
    on_watchlist = Column(Boolean, default=False)
    date_added = Column(String)                     # ISO date first scanned
    metadata_fetched_at = Column(String)            # ISO datetime of last TMDB fetch

    versions = relationship(
        "MovieVersion", back_populates="movie",
        cascade="all, delete-orphan",
        order_by="MovieVersion.is_primary.desc(), MovieVersion.id",
    )
    seasons = relationship(
        "Season", back_populates="show",
        cascade="all, delete-orphan",
        order_by="Season.season_number",
    )
    collection = relationship("Collection", back_populates="items")


class MovieVersion(Base):
    """One row per physical file for a movie. One movie → many versions."""
    __tablename__ = "movie_version"

    id = Column(Integer, primary_key=True, autoincrement=True)
    movie_id = Column(Integer, ForeignKey("media_item.id"), nullable=False)
    file_path = Column(String, unique=True, nullable=False)
    file_size = Column(BigInteger)
    file_mtime = Column(String)                     # ISO datetime
    quality = Column(String)                        # '4K', '1080p', '720p', '480p'
    codec = Column(String)                          # 'HEVC', 'H.264'
    hdr = Column(String)                            # 'Dolby Vision', 'HDR10', None
    source = Column(String)                         # 'BluRay', 'WEB-DL', 'WEBRip'
    container = Column(String)                      # 'mkv', 'mp4'
    bit_depth = Column(Integer)                     # 8 or 10
    audio_channels = Column(String)                 # '5.1', '2.0', '7.1'
    is_3d = Column(Boolean, default=False)
    edition = Column(String)                        # 'Extended', 'Theatrical', 'Remastered'
    subtitle_tracks = Column(Text)                  # JSON array of track dicts
    is_primary = Column(Boolean, default=False)     # highest-quality version for display

    movie = relationship("MediaItem", back_populates="versions")


class Season(Base):
    __tablename__ = "season"

    id = Column(Integer, primary_key=True, autoincrement=True)
    show_id = Column(Integer, ForeignKey("media_item.id"), nullable=False)
    tmdb_id = Column(Integer)
    season_number = Column(Integer, nullable=False)
    year = Column(Integer)
    episode_count = Column(Integer)
    overview = Column(Text)

    show = relationship("MediaItem", back_populates="seasons")
    episodes = relationship(
        "Episode", back_populates="season",
        cascade="all, delete-orphan",
        order_by="Episode.episode_number",
    )

    __table_args__ = (UniqueConstraint("show_id", "season_number"),)


class Episode(Base):
    __tablename__ = "episode"

    id = Column(Integer, primary_key=True, autoincrement=True)
    season_id = Column(Integer, ForeignKey("season.id"), nullable=False)
    show_id = Column(Integer, ForeignKey("media_item.id"), nullable=False)
    tmdb_id = Column(Integer)
    episode_number = Column(Integer, nullable=False)
    title = Column(String)
    runtime = Column(Integer)
    air_date = Column(String)                       # "Jan 17, 2025"
    synopsis = Column(Text)

    # NULL when episode is not downloaded
    file_path = Column(String, unique=True, nullable=True)
    file_size = Column(BigInteger)
    file_mtime = Column(String)
    quality = Column(String)
    codec = Column(String)
    hdr = Column(String)
    source = Column(String)
    container = Column(String)
    has_subs = Column(Boolean, default=False)
    subtitle_tracks = Column(Text)                  # JSON

    season = relationship("Season", back_populates="episodes")

    __table_args__ = (UniqueConstraint("season_id", "episode_number"),)


class FailedLookup(Base):
    """
    Tracks files where TMDB returned no match, to avoid retrying on every scan.
    Entries expire after FAILED_LOOKUP_TTL_DAYS days, or immediately when file mtime changes.
    """
    __tablename__ = "failed_lookup"

    id = Column(Integer, primary_key=True, autoincrement=True)
    file_path = Column(String, unique=True, nullable=False, index=True)
    file_mtime = Column(String, nullable=False)
    failed_at = Column(String, nullable=False)          # ISO datetime


class Collection(Base):
    """TMDB collection (e.g. 'The Godfather Collection')."""
    __tablename__ = "collection"

    id = Column(Integer, primary_key=True, autoincrement=True)
    tmdb_id = Column(Integer, unique=True, nullable=False)
    name = Column(String, nullable=False)
    overview = Column(Text)
    poster_local = Column(String)

    items = relationship("MediaItem", back_populates="collection")
