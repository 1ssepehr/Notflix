"""
GET    /watchlist          — all watchlisted items
POST   /watchlist/{slug}   — add to watchlist
DELETE /watchlist/{slug}   — remove from watchlist
PATCH  /watchlist/{slug}   — toggle (body: {"on_watchlist": true/false})
"""
from fastapi import APIRouter, Depends, HTTPException
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import selectinload

from database import get_db
from models.db import MediaItem, Season
from models.schemas import MediaItemSchema, WatchlistToggleSchema
from api.library import _item_to_schema, _tmdb_slug_map

router = APIRouter()


async def _get_item(slug: str, db: AsyncSession) -> MediaItem:
    result = await db.execute(
        select(MediaItem)
        .options(
            selectinload(MediaItem.versions),
            selectinload(MediaItem.seasons).selectinload(Season.episodes),
            selectinload(MediaItem.collection),
        )
        .where(MediaItem.slug == slug)
    )
    item = result.scalar_one_or_none()
    if not item:
        raise HTTPException(status_code=404, detail=f"'{slug}' not found")
    return item


@router.get("/watchlist", response_model=list[MediaItemSchema])
async def get_watchlist(db: AsyncSession = Depends(get_db)):
    result = await db.execute(
        select(MediaItem)
        .options(
            selectinload(MediaItem.versions),
            selectinload(MediaItem.seasons).selectinload(Season.episodes),
            selectinload(MediaItem.collection),
        )
        .where(MediaItem.on_watchlist == True)  # noqa: E712
        .order_by(MediaItem.title)
    )
    items = result.scalars().all()
    tmdb_map = await _tmdb_slug_map(db)
    return [_item_to_schema(item, tmdb_map) for item in items]


@router.post("/watchlist/{slug}", response_model=MediaItemSchema, status_code=201)
async def add_to_watchlist(slug: str, db: AsyncSession = Depends(get_db)):
    item = await _get_item(slug, db)
    item.on_watchlist = True
    await db.commit()
    await db.refresh(item)
    tmdb_map = await _tmdb_slug_map(db)
    return _item_to_schema(item, tmdb_map)


@router.delete("/watchlist/{slug}", status_code=204)
async def remove_from_watchlist(slug: str, db: AsyncSession = Depends(get_db)):
    item = await _get_item(slug, db)
    item.on_watchlist = False
    await db.commit()


@router.patch("/watchlist/{slug}", response_model=MediaItemSchema)
async def toggle_watchlist(
    slug: str,
    body: WatchlistToggleSchema,
    db: AsyncSession = Depends(get_db),
):
    item = await _get_item(slug, db)
    item.on_watchlist = body.on_watchlist
    await db.commit()
    await db.refresh(item)
    tmdb_map = await _tmdb_slug_map(db)
    return _item_to_schema(item, tmdb_map)
