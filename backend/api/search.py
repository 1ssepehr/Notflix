"""
GET /search?q=query          — search local library via FTS5
GET /search/web?q=query      — search TMDB for titles NOT in library
"""
from fastapi import APIRouter, Depends, Query
from sqlalchemy import select, text
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import selectinload

from database import get_db
from metadata.tmdb import tmdb
from models.db import MediaItem, Season
from models.schemas import MediaItemSchema
from api.library import _item_to_schema, _tmdb_slug_map

router = APIRouter()


@router.get("/search", response_model=list[MediaItemSchema])
async def search_library(
    q: str = Query("", min_length=0),
    db: AsyncSession = Depends(get_db),
):
    if not q.strip():
        return []

    # FTS5 query: match* prefix search so partial words work (e.g. "God" → Godfather)
    safe_q = q.strip().replace('"', "")  # prevent FTS5 syntax injection
    fts_query = " OR ".join(f'"{tok}"*' for tok in safe_q.split())

    fts_result = await db.execute(
        text("SELECT slug FROM media_fts WHERE media_fts MATCH :q ORDER BY rank"),
        {"q": fts_query},
    )
    slugs = [row[0] for row in fts_result.all()]
    if not slugs:
        return []

    result = await db.execute(
        select(MediaItem)
        .options(
            selectinload(MediaItem.versions),
            selectinload(MediaItem.seasons).selectinload(Season.episodes),
            selectinload(MediaItem.collection),
        )
        .where(MediaItem.slug.in_(slugs), MediaItem.in_library == True)  # noqa: E712
    )
    items = result.scalars().all()

    # Preserve FTS rank order
    slug_order = {slug: i for i, slug in enumerate(slugs)}
    items.sort(key=lambda it: slug_order.get(it.slug, 999))

    tmdb_map = await _tmdb_slug_map(db)
    return [_item_to_schema(item, tmdb_map) for item in items]


@router.get("/search/web", response_model=list[dict])
async def search_web(
    q: str = Query("", min_length=1),
    db: AsyncSession = Depends(get_db),
):
    """
    Query TMDB for titles not already in the local library.
    Used by the frontend's 'On the web' results section.
    """
    if not q.strip():
        return []

    # Get all TMDB IDs already in library to exclude them
    result = await db.execute(select(MediaItem.tmdb_id))
    library_tmdb_ids = {row[0] for row in result.all() if row[0]}

    candidates = await tmdb.web_search(q)
    # Filter out library items (the frontend shows "NOT IN LIBRARY" for these;
    # we exclude entirely so the UI never shows a badge on a known title)
    web_only = [
        c for c in candidates
        if int(c["id"].replace("w-", "")) not in library_tmdb_ids
    ]
    return web_only
