"""
POST /play/{slug}              — launch a media file in mpv (detached)
  Movies: ?version=0           — version index (0 = primary)
  Shows:  ?season=1&episode=3  — specific episode; omit both for first available

GET  /play/check               — confirm mpv is available in PATH
"""
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Optional

from fastapi import APIRouter, Depends, HTTPException, Query
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import selectinload

from config import settings
from database import get_db
from models.db import Episode, MediaItem, Season

router = APIRouter()


def _launch_player(file_path: str) -> str:
    """
    Launch the configured media player with file_path, fully detached.
    Returns the resolved executable path.
    Raises FileNotFoundError if the player can't be found.
    """
    player_cfg = settings.media_player
    # Try as-is (handles full paths like C:/Program Files/.../potplayer.exe)
    # then fall back to PATH lookup
    player = shutil.which(player_cfg) or (player_cfg if Path(player_cfg).is_file() else None)
    if not player:
        raise FileNotFoundError(
            f"Media player '{player_cfg}' not found. "
            "Set MEDIA_PLAYER in .env to the player name or full path."
        )

    kwargs: dict = {}
    if sys.platform == "win32":
        kwargs["creationflags"] = (
            subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP
        )
    else:
        kwargs["start_new_session"] = True

    subprocess.Popen([player, file_path], **kwargs)
    return player


@router.get("/play/check")
async def check_player():
    """Check whether the configured media player is available."""
    player_cfg = settings.media_player
    player = shutil.which(player_cfg) or (player_cfg if Path(player_cfg).is_file() else None)
    return {"player": player_cfg, "available": bool(player), "path": player}


@router.post("/play/{slug}")
async def play_item(
    slug: str,
    # Movie params
    version: int = Query(default=0, ge=0, description="Version index (movies only)"),
    # Show params — both required together; omit both for first available episode
    season: Optional[int] = Query(default=None, description="Season number (shows only)"),
    episode: Optional[int] = Query(default=None, description="Episode number (shows only)"),
    db: AsyncSession = Depends(get_db),
):
    result = await db.execute(
        select(MediaItem)
        .options(selectinload(MediaItem.versions))
        .where(MediaItem.slug == slug)
    )
    item = result.scalar_one_or_none()
    if not item:
        raise HTTPException(status_code=404, detail=f"Item '{slug}' not found")

    # ── TV show ───────────────────────────────────────────────────────────────
    if item.type == "show":
        if season is not None and episode is not None:
            # Look up specific episode
            season_result = await db.execute(
                select(Season).where(
                    Season.show_id == item.id,
                    Season.season_number == season,
                )
            )
            season_row = season_result.scalar_one_or_none()
            if not season_row:
                raise HTTPException(
                    status_code=404,
                    detail=f"Season {season} not found for '{slug}'",
                )
            ep_result = await db.execute(
                select(Episode).where(
                    Episode.season_id == season_row.id,
                    Episode.episode_number == episode,
                )
            )
            ep = ep_result.scalar_one_or_none()
            if not ep or not ep.file_path:
                raise HTTPException(
                    status_code=404,
                    detail=f"S{season:02d}E{episode:02d} has no file on disk",
                )
            file_path = ep.file_path
        else:
            # Default: first available episode (any season)
            ep_result = await db.execute(
                select(Episode)
                .join(Season, Episode.season_id == Season.id)
                .where(Episode.show_id == item.id, Episode.file_path.isnot(None))
                .order_by(Season.season_number, Episode.episode_number)
                .limit(1)
            )
            ep = ep_result.scalar_one_or_none()
            if not ep:
                raise HTTPException(
                    status_code=404,
                    detail=f"No downloaded episodes found for '{slug}'",
                )
            file_path = ep.file_path

    # ── Movie ─────────────────────────────────────────────────────────────────
    else:
        versions = sorted(item.versions, key=lambda v: (not v.is_primary, v.id))
        if not versions:
            raise HTTPException(
                status_code=404,
                detail=f"No files found for '{slug}' — try re-scanning",
            )
        if version >= len(versions):
            raise HTTPException(
                status_code=400,
                detail=f"Version {version} out of range (item has {len(versions)} version(s))",
            )
        file_path = versions[version].file_path

    # ── Common: verify file exists and launch ─────────────────────────────────
    if not file_path or not Path(file_path).exists():
        raise HTTPException(
            status_code=404,
            detail=f"File not found on disk: {file_path}",
        )

    try:
        _launch_player(file_path)
    except FileNotFoundError as e:
        raise HTTPException(status_code=503, detail=str(e))

    return {
        "launched": True,
        "file": Path(file_path).name,
        "slug": slug,
    }
