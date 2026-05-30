"""
GET /library      — full library in frontend-compatible shape
GET /movies       — movies only
GET /shows        — shows only
"""
import json
from datetime import datetime
from typing import Optional

from fastapi import APIRouter, Depends, Query
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from config import settings
from database import get_db
from models.db import Collection, Episode, MediaItem, MovieVersion, Season
from models.schemas import (
    CastMemberSchema,
    CollectionSchema,
    EpisodeSchema,
    LibrarySchema,
    MediaItemSchema,
    RatingsSchema,
    SeasonSchema,
    VersionSchema,
)

router = APIRouter()


# ── Serialisation helpers ─────────────────────────────────────────────────────

def _format_size(byte_count: Optional[int]) -> Optional[str]:
    if not byte_count:
        return None
    for unit in ("B", "KB", "MB", "GB", "TB"):
        if byte_count < 1024:
            return f"{byte_count:.1f} {unit}"
        byte_count /= 1024
    return f"{byte_count:.1f} TB"


def _format_added(date_str: Optional[str]) -> Optional[str]:
    if not date_str:
        return None
    try:
        dt = datetime.strptime(date_str[:10], "%Y-%m-%d")
        return f"Added {dt.strftime('%b')} {dt.day}"
    except ValueError:
        return None


def _json(field: Optional[str], default=None):
    if not field:
        return default if default is not None else []
    try:
        return json.loads(field)
    except (json.JSONDecodeError, TypeError):
        return default if default is not None else []


def _version_to_schema(ver: "MovieVersion", idx: int = 0) -> VersionSchema:
    return VersionSchema(
        idx=idx,
        quality=ver.quality or "Unknown",
        codec=ver.codec or None,
        hdr=ver.hdr or None,
        size=_format_size(ver.file_size),
        source=ver.source or None,
    )


def _episode_to_schema(ep: "Episode", season_number: int) -> EpisodeSchema:
    return EpisodeSchema(
        num=ep.episode_number,
        season_num=season_number,
        title=ep.title,
        runtime=ep.runtime,
        airDate=ep.air_date,
        quality=ep.quality,
        hdr=ep.hdr,
        subs=bool(ep.has_subs),
        desc=ep.synopsis,
    )


def _season_to_schema(season: "Season") -> SeasonSchema:
    return SeasonSchema(
        number=season.season_number,
        year=season.year,
        episodeCount=season.episode_count or len(season.episodes),
        episodes=[
            _episode_to_schema(ep, season.season_number)
            for ep in season.episodes if ep.file_path
        ],
    )


def _item_to_schema(
    item: "MediaItem",
    tmdb_id_to_slug: dict[int, str],
) -> MediaItemSchema:
    ratings_raw = _json(item.ratings, {})
    ratings = RatingsSchema(
        imdb=ratings_raw.get("imdb"),
        rt=ratings_raw.get("rt"),
        tmdb=ratings_raw.get("tmdb"),
    )

    _base = f"http://{settings.host}:{settings.port}"
    cast_raw = _json(item.cast, [])
    cast = [
        CastMemberSchema(
            actor=c["actor"],
            character=c["character"],
            photo=f"{_base}/images/{c['photo']}" if c.get("photo") else None,
        )
        for c in cast_raw if "actor" in c and "character" in c
    ]

    versions_raw = item.versions  # already sorted by is_primary desc
    versions = [_version_to_schema(v, i) for i, v in enumerate(versions_raw)]

    # Subtitles: union of unique language names across all versions
    sub_langs: set[str] = set()
    for ver in versions_raw:
        for track in _json(ver.subtitle_tracks, []):
            lang = track.get("lang") or track.get("language")
            if lang:
                sub_langs.add(lang)

    # Resolve similar TMDB IDs to slugs (only those in library)
    similar_slugs = [
        tmdb_id_to_slug[tid]
        for tid in _json(item.similar_tmdb_ids, [])
        if tid in tmdb_id_to_slug
    ][:8]

    seasons = []
    if item.type == "show":
        seasons = [_season_to_schema(s) for s in item.seasons]

    year_range = None
    if item.type == "show" and item.year:
        year_range = f"{item.year}–{item.year_end or ''}"

    collection_id_str = (
        str(item.collection.tmdb_id) if item.collection else None
    )

    poster_url   = f"{_base}/images/{item.poster_local}"   if item.poster_local   else None
    backdrop_url = f"{_base}/images/{item.backdrop_local}" if item.backdrop_local else None

    return MediaItemSchema(
        id=item.slug,
        type=item.type,
        title=item.title,
        year=item.year,
        yearRange=year_range,
        cert=item.cert,
        runtime=item.runtime,
        genres=_json(item.genres, []),
        tagline=item.tagline,
        synopsis=item.synopsis,
        ratings=ratings,
        director=item.director,
        creator=item.creator,
        writers=_json(item.writers, []),
        composer=item.composer,
        studio=item.studio,
        cast=cast,
        collection=collection_id_str,
        versions=versions,
        subtitles=sorted(sub_langs),
        similar=similar_slugs,
        dateAdded=item.date_added,
        added=_format_added(item.date_added),
        trailer=item.trailer_url,
        palette=_json(item.palette, ["#0e0c0a", "#3a3024"]),
        poster=poster_url,
        backdrop=backdrop_url,
        inLibrary=item.in_library,
        watchlist=item.on_watchlist,
        seasons=seasons,
    )


async def _tmdb_slug_map(db: AsyncSession) -> dict[int, str]:
    result = await db.execute(select(MediaItem.tmdb_id, MediaItem.slug))
    return {row[0]: row[1] for row in result.all() if row[0]}


async def _build_library(db: AsyncSession) -> LibrarySchema:
    """Fetch all MediaItems + related rows and build the full library payload."""
    from sqlalchemy.orm import selectinload

    result = await db.execute(
        select(MediaItem)
        .options(
            selectinload(MediaItem.versions),
            selectinload(MediaItem.seasons).selectinload(Season.episodes),
            selectinload(MediaItem.collection),
        )
        .where(MediaItem.in_library == True)  # noqa: E712
        .order_by(MediaItem.title)
    )
    items = result.scalars().all()

    # Build TMDB ID → slug lookup for similar resolution
    tmdb_id_to_slug = {item.tmdb_id: item.slug for item in items if item.tmdb_id}

    schemas = [_item_to_schema(item, tmdb_id_to_slug) for item in items]
    movies = [s for s in schemas if s.type == "movie"]
    shows = [s for s in schemas if s.type == "show"]
    by_id = {s.id: s for s in schemas}

    # Collections — eager-load items to avoid lazy-load in async context
    col_result = await db.execute(
        select(Collection).options(selectinload(Collection.items))
    )
    collections_db = col_result.scalars().all()
    collections: dict[str, CollectionSchema] = {}

    for col in collections_db:
        member_slugs = [
            tmdb_id_to_slug[item.tmdb_id]
            for item in col.items
            if item.tmdb_id in tmdb_id_to_slug
        ]
        if not member_slugs:
            continue
        # Build the "sub" descriptor line
        years = [item.year for item in col.items if item.year]
        directors = list({item.director for item in col.items if item.director})
        year_range = f"{min(years)} — {max(years)}" if years else ""
        director_str = directors[0] if len(directors) == 1 else ""
        parts = [f"{len(member_slugs)} film{'s' if len(member_slugs) != 1 else ''}"]
        if year_range:
            parts.append(year_range)
        if director_str:
            parts.append(director_str)
        sub = " · ".join(parts)

        collections[str(col.tmdb_id)] = CollectionSchema(
            id=str(col.tmdb_id),
            name=col.name,
            sub=sub,
            items=member_slugs,
        )

    return LibrarySchema(
        movies=movies,
        shows=shows,
        web=[],
        all=schemas,
        byId=by_id,
        collections=collections,
    )


# ── Routes ────────────────────────────────────────────────────────────────────

@router.get("/library", response_model=LibrarySchema)
async def get_library(db: AsyncSession = Depends(get_db)):
    return await _build_library(db)


@router.get("/movies", response_model=list[MediaItemSchema])
async def get_movies(db: AsyncSession = Depends(get_db)):
    lib = await _build_library(db)
    return lib.movies


@router.get("/shows", response_model=list[MediaItemSchema])
async def get_shows(db: AsyncSession = Depends(get_db)):
    lib = await _build_library(db)
    return lib.shows
