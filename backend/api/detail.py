"""
GET /movies/{slug}
GET /shows/{slug}
GET /items/{slug}   — type-agnostic
"""
from fastapi import APIRouter, Depends, HTTPException
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import selectinload

from database import get_db
from models.db import MediaItem, Season
from models.schemas import MediaItemSchema
from api.library import _build_library, _item_to_schema, _tmdb_slug_map

router = APIRouter()


async def _get_item_or_404(slug: str, db: AsyncSession) -> MediaItem:
    result = await db.execute(
        select(MediaItem)
        .options(
            selectinload(MediaItem.versions),
            selectinload(MediaItem.seasons).selectinload(Season.episodes),
            selectinload(MediaItem.collection),
        )
        .where(MediaItem.slug == slug, MediaItem.in_library == True)  # noqa: E712
    )
    item = result.scalar_one_or_none()
    if not item:
        raise HTTPException(status_code=404, detail=f"Item '{slug}' not found")
    return item


@router.get("/items/{slug}", response_model=MediaItemSchema)
async def get_item(slug: str, db: AsyncSession = Depends(get_db)):
    item = await _get_item_or_404(slug, db)
    tmdb_map = await _tmdb_slug_map(db)
    return _item_to_schema(item, tmdb_map)


@router.get("/movies/{slug}", response_model=MediaItemSchema)
async def get_movie(slug: str, db: AsyncSession = Depends(get_db)):
    item = await _get_item_or_404(slug, db)
    if item.type != "movie":
        raise HTTPException(status_code=404, detail="Not a movie")
    tmdb_map = await _tmdb_slug_map(db)
    return _item_to_schema(item, tmdb_map)


@router.get("/shows/{slug}", response_model=MediaItemSchema)
async def get_show(slug: str, db: AsyncSession = Depends(get_db)):
    item = await _get_item_or_404(slug, db)
    if item.type != "show":
        raise HTTPException(status_code=404, detail="Not a show")
    tmdb_map = await _tmdb_slug_map(db)
    return _item_to_schema(item, tmdb_map)
