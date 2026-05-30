"""
Pydantic response schemas — shaped to match the frontend's LIBRARY data contract
so the frontend can swap window.LIBRARY for API responses with minimal changes.
"""
from pydantic import BaseModel, Field
from typing import Optional


class VersionSchema(BaseModel):
    idx: int = 0                    # position in item.versions — used by /play endpoint
    quality: str
    codec: Optional[str] = None
    hdr: Optional[str] = None
    size: Optional[str] = None      # human-readable: "12.1 GB"
    source: Optional[str] = None


class EpisodeSchema(BaseModel):
    num: int
    season_num: Optional[int] = None  # needed by /play endpoint to look up the file
    title: Optional[str] = None
    runtime: Optional[int] = None
    airDate: Optional[str] = None   # "Jan 17, 2025"
    quality: Optional[str] = None
    hdr: Optional[str] = None
    subs: bool = False
    desc: Optional[str] = None


class SeasonSchema(BaseModel):
    number: int
    year: Optional[int] = None
    episodeCount: int = 0
    episodes: list[EpisodeSchema] = []


class RatingsSchema(BaseModel):
    imdb: Optional[float] = None
    rt: Optional[int] = None
    tmdb: Optional[float] = None


class CastMemberSchema(BaseModel):
    actor: str
    character: str
    photo: Optional[str] = None


class MediaItemSchema(BaseModel):
    id: str                             # slug, e.g. "the-dark-knight"
    type: str                           # 'movie' | 'show'
    title: str
    year: Optional[int] = None
    yearRange: Optional[str] = None     # shows: "2022–" or "2008–2013"
    cert: Optional[str] = None
    runtime: Optional[int] = None
    genres: list[str] = []
    tagline: Optional[str] = None
    synopsis: Optional[str] = None
    ratings: RatingsSchema = Field(default_factory=RatingsSchema)
    director: Optional[str] = None
    creator: Optional[str] = None
    writers: list[str] = []
    composer: Optional[str] = None
    studio: Optional[str] = None
    cast: list[CastMemberSchema] = []
    collection: Optional[str] = None   # collection slug / tmdb_id string
    versions: list[VersionSchema] = []
    subtitles: list[str] = []
    similar: list[str] = []            # slugs of library items
    dateAdded: Optional[str] = None    # "2025-09-14"
    added: Optional[str] = None        # "Added Sept 14"
    trailer: Optional[str] = None
    palette: list[str] = ["#0e0c0a", "#3a3024"]
    poster: Optional[str] = None      # full URL: "http://127.0.0.1:8000/images/..."
    backdrop: Optional[str] = None    # full URL: "http://127.0.0.1:8000/images/..."
    inLibrary: bool = True
    watchlist: bool = False
    # Shows only — empty list for movies
    seasons: list[SeasonSchema] = []


class CollectionSchema(BaseModel):
    id: str                 # tmdb_id as string
    name: str
    sub: str                # "3 films · 1972 — 1990 · Francis Ford Coppola"
    items: list[str]        # slugs of member items present in library


class LibrarySchema(BaseModel):
    movies: list[MediaItemSchema]
    shows: list[MediaItemSchema]
    web: list[dict] = []
    all: list[MediaItemSchema]
    byId: dict[str, MediaItemSchema]
    collections: dict[str, CollectionSchema]


class ScanStatusSchema(BaseModel):
    running: bool
    total: int
    processed: int
    current_file: str
    errors: list[str]
    started_at: Optional[str] = None


class WatchlistToggleSchema(BaseModel):
    on_watchlist: bool
