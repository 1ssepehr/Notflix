"""
Library scanner.

Two-phase design:
  Phase 1 (fast)  — walk filesystem, parse filenames, upsert file records.
  Phase 2 (async) — for new MediaItems only, fetch TMDB details, download images.

Idempotency: file_path is the unique key for MovieVersion / Episode rows.
  Same file, same mtime → skip entirely.
  Same TMDB ID, different file → new version row on the same MediaItem.
"""
import asyncio
import colorsys
import json
import logging
import re
import unicodedata
from datetime import datetime
from pathlib import Path
from typing import Optional

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from config import settings
from database import AsyncSessionLocal, upsert_fts
from metadata.omdb import omdb
from metadata.tmdb import tmdb
from models.db import Collection, Episode, FailedLookup, MediaItem, MovieVersion, Season
from scanner.mediainfo import get_subtitle_tracks, has_any_subs
from scanner.parser import parse_filename, quality_rank

log = logging.getLogger(__name__)

VIDEO_EXT = set(settings.video_extensions)
FAILED_LOOKUP_TTL_DAYS = 7


async def _is_failed_lookup(db: AsyncSession, file_path: str, file_mtime: str) -> bool:
    """Return True if this file recently failed a TMDB lookup and hasn't changed."""
    result = await db.execute(
        select(FailedLookup).where(FailedLookup.file_path == file_path)
    )
    row = result.scalar_one_or_none()
    if row is None or row.file_mtime != file_mtime:
        return False
    age_days = (datetime.utcnow() - datetime.fromisoformat(row.failed_at)).days
    return age_days < FAILED_LOOKUP_TTL_DAYS


async def _record_failed_lookup(db: AsyncSession, file_path: str, file_mtime: str):
    """Upsert a failed-lookup record for this file."""
    result = await db.execute(
        select(FailedLookup).where(FailedLookup.file_path == file_path)
    )
    row = result.scalar_one_or_none()
    if row is None:
        row = FailedLookup(file_path=file_path, file_mtime=file_mtime, failed_at=datetime.utcnow().isoformat())
        db.add(row)
    else:
        row.file_mtime = file_mtime
        row.failed_at = datetime.utcnow().isoformat()


# In-scan cache: prevents N TMDB searches for N episodes of the same show.
# Maps "normalized_title:year" → MediaItem.id (None = TMDB returned nothing).
# Reset at the start of each scan_library() call.
_scan_show_cache: dict[str, Optional[int]] = {}


# ── Scan status (module-level; single-process local server) ──────────────────

class _ScanStatus:
    def __init__(self):
        self.running = False
        self.total = 0
        self.processed = 0
        self.current_file = ""
        self.errors: list[str] = []
        self.started_at: Optional[str] = None


status = _ScanStatus()


# ── Public entry point ────────────────────────────────────────────────────────

async def scan_library():
    """Kick off a full library scan. No-op if already running."""
    global _scan_show_cache
    if status.running:
        log.info("Scan already in progress, skipping")
        return

    status.running = True
    status.errors = []
    status.started_at = datetime.utcnow().isoformat()
    status.processed = 0
    _scan_show_cache = {}

    try:
        movie_files = _collect_movie_files()
        tv_files = _collect_tv_files()
        status.total = len(movie_files) + len(tv_files)

        log.info("Scan started: %d movie files, %d TV episode files",
                 len(movie_files), len(tv_files))

        for fpath in movie_files:
            status.current_file = fpath.name
            try:
                async with AsyncSessionLocal() as db:
                    await _process_movie_file(db, fpath)
                    await db.commit()
            except Exception as exc:
                msg = f"{fpath.name}: {exc}"
                status.errors.append(msg)
                log.error("Movie scan error — %s", msg)
            status.processed += 1

        for fpath, parsed in tv_files:
            status.current_file = fpath.name
            try:
                async with AsyncSessionLocal() as db:
                    await _process_episode_file(db, fpath, parsed)
                    await db.commit()
            except Exception as exc:
                msg = f"{fpath.name}: {exc}"
                status.errors.append(msg)
                log.error("TV scan error — %s", msg)
            status.processed += 1

    finally:
        status.running = False
        status.current_file = ""
        log.info(
            "Scan complete: %d processed, %d errors",
            status.processed,
            len(status.errors),
        )


# ── File collection ───────────────────────────────────────────────────────────

def _collect_movie_files() -> list[Path]:
    files: list[Path] = []
    for dir_str in settings.movie_dirs:
        root = Path(dir_str)
        if not root.exists():
            log.warning("Movie dir not found: %s", root)
            continue
        for f in root.rglob("*"):
            if f.is_file() and f.suffix.lower() in VIDEO_EXT:
                files.append(f)
    return files


def _collect_tv_files() -> list[tuple[Path, dict]]:
    """
    Recursively walk all TV dirs and return (fpath, parsed) for every file
    where guessit can identify both a season and episode number.
    Folder structure is irrelevant — all metadata comes from the filename.
    """
    results: list[tuple[Path, dict]] = []
    for dir_str in settings.tv_dirs:
        root = Path(dir_str)
        if not root.exists():
            log.warning("TV dir not found: %s", root)
            continue
        for fpath in root.rglob("*"):
            if not (fpath.is_file() and fpath.suffix.lower() in VIDEO_EXT):
                continue
            parsed = parse_filename(fpath)
            if parsed.get("season") is None or parsed.get("episode") is None:
                log.debug("No S/E in filename, skipping: %s", fpath.name)
                continue
            results.append((fpath, parsed))
    return results


# ── Movie processing ──────────────────────────────────────────────────────────

async def _process_movie_file(db: AsyncSession, fpath: Path):
    stat = fpath.stat()
    mtime = datetime.fromtimestamp(stat.st_mtime).isoformat()

    # Fast path: unchanged file
    existing_ver = await _get_version_by_path(db, str(fpath))
    if existing_ver and existing_ver.file_mtime == mtime:
        return

    # Fast path: recently failed TMDB lookup, file unchanged
    if await _is_failed_lookup(db, str(fpath), mtime):
        return

    parsed = parse_filename(fpath)
    if parsed["type"] == "episode":
        log.debug("Skipping episode-named file in movie dir: %s", fpath.name)
        return

    title = parsed["title"]
    year = parsed.get("year")
    if not title:
        log.warning("No title parsed from: %s", fpath.name)
        return

    # Resolve or create MediaItem via TMDB
    item = await _resolve_movie_item(db, title, year, fpath)
    if item is None:
        await _record_failed_lookup(db, str(fpath), mtime)
        return

    # Upsert version row
    if existing_ver:
        existing_ver.file_size = stat.st_size
        existing_ver.file_mtime = mtime
        existing_ver.quality = parsed.get("quality")
        existing_ver.codec = parsed.get("codec")
        existing_ver.hdr = parsed.get("hdr")
        existing_ver.source = parsed.get("source")
        existing_ver.edition = parsed.get("edition")
        version = existing_ver
    else:
        sub_tracks = get_subtitle_tracks(fpath)
        version = MovieVersion(
            movie_id=item.id,
            file_path=str(fpath),
            file_size=stat.st_size,
            file_mtime=mtime,
            quality=parsed.get("quality"),
            codec=parsed.get("codec"),
            hdr=parsed.get("hdr"),
            source=parsed.get("source"),
            container=parsed.get("container"),
            bit_depth=parsed.get("bit_depth"),
            audio_channels=parsed.get("audio_channels"),
            is_3d=parsed.get("is_3d", False),
            edition=parsed.get("edition"),
            subtitle_tracks=json.dumps(sub_tracks),
        )
        db.add(version)
        await db.flush()

    await _recompute_primary_version(db, item.id)


async def _resolve_movie_item(
    db: AsyncSession, title: str, year: Optional[int], fpath: Path
) -> Optional["MediaItem"]:
    """
    Find existing MediaItem by TMDB match, or create one.
    Returns None if TMDB search finds nothing.
    """
    tmdb_result = await tmdb.search_movie(title, year)
    if not tmdb_result:
        log.warning("No TMDB result for '%s' (%s) — file: %s", title, year, fpath.name)
        return None

    tmdb_id = tmdb_result["id"]
    result = await db.execute(select(MediaItem).where(MediaItem.tmdb_id == tmdb_id))
    item = result.scalar_one_or_none()

    if item is None:
        item = await _create_movie_item(db, tmdb_id, fpath)

    return item


async def _create_movie_item(
    db: AsyncSession, tmdb_id: int, first_file: Path
) -> "MediaItem":
    details = await tmdb.get_movie_details(tmdb_id)

    title = details.get("title") or details.get("original_title", "Unknown")
    release_date = details.get("release_date", "")
    year = int(release_date[:4]) if release_date else None

    slug = await _unique_slug(db, _slugify(title), year)
    genres = [g["name"] for g in details.get("genres", [])]
    crew = details.get("credits", {}).get("crew", [])
    cast_raw = details.get("credits", {}).get("cast", [])[:15]
    cast = []
    for c in cast_raw:
        entry: dict = {"actor": c["name"], "character": c["character"]}
        if c.get("profile_path"):
            person_id = c["id"]
            photo_local = Path(settings.image_cache_dir) / "cast" / str(person_id) / "photo.jpg"
            asyncio.create_task(tmdb.cache_image(c["profile_path"], photo_local, "w185"))
            entry["photo"] = f"cast/{person_id}/photo.jpg"
        cast.append(entry)
    director = next((c["name"] for c in crew if c["job"] == "Director"), None)
    writers = [c["name"] for c in crew if c["department"] == "Writing"][:3]
    composer = next(
        (c["name"] for c in crew if c["job"] == "Original Music Composer"), None
    )

    tmdb_rating = details.get("vote_average")
    ratings: dict = {
        "tmdb": round(float(tmdb_rating), 1) if tmdb_rating else None,
        "imdb": None,
        "rt": None,
    }

    imdb_id = (
        details.get("external_ids", {}).get("imdb_id")
        or details.get("imdb_id")
    )

    # YouTube trailer
    videos = details.get("videos", {}).get("results", [])
    trailer = next(
        (f"https://youtu.be/{v['key']}" for v in videos
         if v.get("site") == "YouTube" and v.get("type") == "Trailer"),
        None,
    )

    # Certification (US theatrical)
    cert = _extract_cert_movie(details.get("release_dates"))

    # Collection
    collection_id = None
    cdata = details.get("belongs_to_collection")
    if cdata:
        collection_id = await _get_or_create_collection(db, cdata)

    # Similar titles stored as TMDB IDs; resolved to slugs at query time
    similar_tmdb_ids = [
        r["id"] for r in details.get("similar", {}).get("results", [])[:12]
    ]

    date_added = datetime.fromtimestamp(first_file.stat().st_mtime).strftime("%Y-%m-%d")
    palette = _generate_palette(tmdb_id)

    poster_path = details.get("poster_path", "")
    backdrop_path = details.get("backdrop_path", "")
    poster_local = None
    backdrop_local = None

    # Download images asynchronously (non-blocking)
    if poster_path:
        local = Path(settings.image_cache_dir) / "movies" / str(tmdb_id) / "poster.jpg"
        asyncio.create_task(tmdb.cache_image(poster_path, local, "w500"))
        poster_local = f"movies/{tmdb_id}/poster.jpg"
    if backdrop_path:
        local = Path(settings.image_cache_dir) / "movies" / str(tmdb_id) / "backdrop.jpg"
        asyncio.create_task(tmdb.cache_image(backdrop_path, local, "w780"))
        backdrop_local = f"movies/{tmdb_id}/backdrop.jpg"

    studio = next(
        (c["name"] for c in details.get("production_companies", [])), None
    )

    item = MediaItem(
        slug=slug,
        tmdb_id=tmdb_id,
        imdb_id=imdb_id,
        type="movie",
        title=title,
        year=year,
        cert=cert,
        runtime=details.get("runtime"),
        tagline=details.get("tagline") or None,
        synopsis=details.get("overview") or None,
        genres=json.dumps(genres),
        ratings=json.dumps(ratings),
        director=director,
        writers=json.dumps(writers),
        composer=composer,
        studio=studio,
        cast=json.dumps(cast),
        collection_id=collection_id,
        similar_tmdb_ids=json.dumps(similar_tmdb_ids),
        trailer_url=trailer,
        poster_local=poster_local,
        backdrop_local=backdrop_local,
        palette=json.dumps(palette),
        date_added=date_added,
        metadata_fetched_at=datetime.utcnow().isoformat(),
    )
    db.add(item)
    await db.flush()

    await upsert_fts(
        db, slug=slug, title=title,
        synopsis=details.get("overview") or "",
        genres=" ".join(genres),
        director_creator=director or "",
        cast_names=" ".join(c["actor"] for c in cast),
    )

    # Enrich IMDb + RT via OMDB in the background (not blocking scan)
    if imdb_id:
        asyncio.create_task(_enrich_omdb(item.id, imdb_id))

    return item


# ── TV show processing ────────────────────────────────────────────────────────

async def _process_episode_file(db: AsyncSession, fpath: Path, parsed: dict):
    season_num: int = parsed["season"]
    ep_num: int = parsed["episode"]

    stat = fpath.stat()
    mtime = datetime.fromtimestamp(stat.st_mtime).isoformat()

    # Fast path: unchanged file
    existing_ep = await _get_episode_by_path(db, str(fpath))
    if existing_ep and existing_ep.file_mtime == mtime:
        return

    # Fast path: recently failed TMDB lookup, file unchanged
    if await _is_failed_lookup(db, str(fpath), mtime):
        return

    show = await _resolve_show_by_title(db, parsed.get("title", ""), parsed.get("year"))
    if show is None:
        await _record_failed_lookup(db, str(fpath), mtime)
        return

    season = await _resolve_season(db, show, season_num)

    sub_tracks = get_subtitle_tracks(fpath)
    result = await db.execute(
        select(Episode).where(
            Episode.season_id == season.id,
            Episode.episode_number == ep_num,
        )
    )
    ep = result.scalar_one_or_none()

    if ep is None:
        ep = Episode(season_id=season.id, show_id=show.id, episode_number=ep_num)
        db.add(ep)

    ep.file_path = str(fpath)
    ep.file_size = stat.st_size
    ep.file_mtime = mtime
    ep.quality = parsed.get("quality")
    ep.codec = parsed.get("codec")
    ep.hdr = parsed.get("hdr")
    ep.source = parsed.get("source")
    ep.container = parsed.get("container")
    ep.has_subs = has_any_subs(sub_tracks)
    ep.subtitle_tracks = json.dumps(sub_tracks)
    await db.flush()


async def _resolve_show_by_title(
    db: AsyncSession, title: str, year: Optional[int]
) -> Optional["MediaItem"]:
    """Find or create a show MediaItem using guessit-parsed title + year.
    Uses _scan_show_cache to avoid duplicate TMDB searches within one scan.
    """
    cache_key = f"{title.lower()}:{year or ''}"

    if cache_key in _scan_show_cache:
        item_id = _scan_show_cache[cache_key]
        if item_id is None:
            return None
        result = await db.execute(select(MediaItem).where(MediaItem.id == item_id))
        return result.scalar_one_or_none()

    tmdb_result = await tmdb.search_tv(title, year)
    if not tmdb_result:
        log.warning("No TMDB result for show '%s' (%s)", title, year)
        _scan_show_cache[cache_key] = None
        return None

    tmdb_id = tmdb_result["id"]
    result = await db.execute(select(MediaItem).where(MediaItem.tmdb_id == tmdb_id))
    item = result.scalar_one_or_none()

    if item is None:
        item = await _create_show_item(db, tmdb_id)

    _scan_show_cache[cache_key] = item.id
    return item


async def _create_show_item(db: AsyncSession, tmdb_id: int) -> "MediaItem":
    details = await tmdb.get_tv_details(tmdb_id)

    title = details.get("name") or details.get("original_name", "Unknown")
    first_air = details.get("first_air_date", "")
    last_air = details.get("last_air_date", "")
    year = int(first_air[:4]) if first_air else None
    year_end_str = last_air[:4] if last_air else None
    is_ended = details.get("status") in ("Ended", "Canceled")
    year_end = int(year_end_str) if year_end_str and is_ended else None

    year_range = None
    if year:
        year_range = f"{year}–{year_end or ''}"

    slug = await _unique_slug(db, _slugify(title), year)
    genres = [g["name"] for g in details.get("genres", [])]
    crew = details.get("credits", {}).get("crew", [])
    cast_raw = details.get("credits", {}).get("cast", [])[:15]
    cast = []
    for c in cast_raw:
        entry: dict = {"actor": c["name"], "character": c["character"]}
        if c.get("profile_path"):
            person_id = c["id"]
            photo_local = Path(settings.image_cache_dir) / "cast" / str(person_id) / "photo.jpg"
            asyncio.create_task(tmdb.cache_image(c["profile_path"], photo_local, "w185"))
            entry["photo"] = f"cast/{person_id}/photo.jpg"
        cast.append(entry)
    creator = ", ".join(
        c.get("name", "") for c in details.get("created_by", [])
    ) or None
    writers = [c["name"] for c in crew if c["department"] == "Writing"][:3]
    composer = next(
        (c["name"] for c in crew if c["job"] == "Original Music Composer"), None
    )

    tmdb_rating = details.get("vote_average")
    ratings: dict = {
        "tmdb": round(float(tmdb_rating), 1) if tmdb_rating else None,
        "imdb": None,
        "rt": None,
    }

    imdb_id = details.get("external_ids", {}).get("imdb_id")
    cert = _extract_cert_tv(details.get("content_ratings"))

    videos = details.get("videos", {}).get("results", [])
    trailer = next(
        (f"https://youtu.be/{v['key']}" for v in videos
         if v.get("site") == "YouTube" and v.get("type") == "Trailer"),
        None,
    )

    similar_tmdb_ids = [
        r["id"] for r in details.get("similar", {}).get("results", [])[:12]
    ]

    date_added = datetime.utcnow().strftime("%Y-%m-%d")
    palette = _generate_palette(tmdb_id)

    poster_path = details.get("poster_path", "")
    backdrop_path = details.get("backdrop_path", "")
    poster_local = None
    backdrop_local = None

    if poster_path:
        local = Path(settings.image_cache_dir) / "shows" / str(tmdb_id) / "poster.jpg"
        asyncio.create_task(tmdb.cache_image(poster_path, local, "w500"))
        poster_local = f"shows/{tmdb_id}/poster.jpg"
    if backdrop_path:
        local = Path(settings.image_cache_dir) / "shows" / str(tmdb_id) / "backdrop.jpg"
        asyncio.create_task(tmdb.cache_image(backdrop_path, local, "w780"))
        backdrop_local = f"shows/{tmdb_id}/backdrop.jpg"

    studio = next(
        (n["name"] for n in details.get("networks", [])), None
    )

    item = MediaItem(
        slug=slug,
        tmdb_id=tmdb_id,
        imdb_id=imdb_id,
        type="show",
        title=title,
        year=year,
        year_end=year_end,
        cert=cert,
        runtime=details.get("episode_run_time", [None])[0] if details.get("episode_run_time") else None,
        tagline=details.get("tagline") or None,
        synopsis=details.get("overview") or None,
        genres=json.dumps(genres),
        ratings=json.dumps(ratings),
        creator=creator,
        writers=json.dumps(writers),
        composer=composer,
        studio=studio,
        cast=json.dumps(cast),
        similar_tmdb_ids=json.dumps(similar_tmdb_ids),
        trailer_url=trailer,
        poster_local=poster_local,
        backdrop_local=backdrop_local,
        palette=json.dumps(palette),
        date_added=date_added,
        metadata_fetched_at=datetime.utcnow().isoformat(),
    )
    db.add(item)
    await db.flush()

    await upsert_fts(
        db, slug=slug, title=title,
        synopsis=details.get("overview") or "",
        genres=" ".join(genres),
        director_creator=creator or "",
        cast_names=" ".join(c["actor"] for c in cast),
    )

    # Create skeleton Season rows from TMDB data so episode count is known
    # even for seasons we don't have files for.
    for s in details.get("seasons", []):
        snum = s.get("season_number", 0)
        if snum == 0:
            continue  # Skip "Specials" season 0
        season_row = Season(
            show_id=item.id,
            tmdb_id=s.get("id"),
            season_number=snum,
            year=int(s["air_date"][:4]) if s.get("air_date") else None,
            episode_count=s.get("episode_count", 0),
            overview=s.get("overview") or None,
        )
        db.add(season_row)

    await db.flush()

    # Enrich episode-level metadata from TMDB in background
    asyncio.create_task(_enrich_show_episodes(item.id, tmdb_id))

    if imdb_id:
        asyncio.create_task(_enrich_omdb(item.id, imdb_id))

    return item


async def _resolve_season(db: AsyncSession, show: "MediaItem", season_num: int) -> "Season":
    result = await db.execute(
        select(Season).where(
            Season.show_id == show.id, Season.season_number == season_num
        )
    )
    season = result.scalar_one_or_none()
    if season is None:
        season = Season(show_id=show.id, season_number=season_num)
        db.add(season)
        await db.flush()
    return season


# ── Background enrichment tasks ───────────────────────────────────────────────

async def _enrich_omdb(item_id: int, imdb_id: str):
    """Fetch IMDb + RT ratings from OMDB and patch the ratings JSON."""
    data = await omdb.get_by_imdb_id(imdb_id)
    if not data:
        return
    imdb_r = omdb.extract_imdb_rating(data)
    rt_r = omdb.extract_rt_score(data)
    if imdb_r is None and rt_r is None:
        return
    async with AsyncSessionLocal() as db:
        result = await db.execute(select(MediaItem).where(MediaItem.id == item_id))
        item = result.scalar_one_or_none()
        if not item:
            return
        try:
            ratings = json.loads(item.ratings or "{}")
        except json.JSONDecodeError:
            ratings = {}
        if imdb_r is not None:
            ratings["imdb"] = imdb_r
        if rt_r is not None:
            ratings["rt"] = rt_r
        item.ratings = json.dumps(ratings)
        await db.commit()
    log.debug("OMDB enriched %s — IMDb: %s, RT: %s", imdb_id, imdb_r, rt_r)


async def _enrich_show_episodes(show_item_id: int, tmdb_id: int):
    """
    Fetch per-episode metadata (title, synopsis, runtime, air date) from TMDB
    and patch Episode rows that were inserted during scan with just file data.
    """
    async with AsyncSessionLocal() as db:
        result = await db.execute(
            select(Season).where(Season.show_id == show_item_id)
        )
        seasons = result.scalars().all()

        for season in seasons:
            season_data = await tmdb.get_season_details(tmdb_id, season.season_number)
            if not season_data:
                continue

            season.episode_count = len(season_data.get("episodes", []))

            for ep_data in season_data.get("episodes", []):
                ep_num = ep_data.get("episode_number")
                if ep_num is None:
                    continue

                result2 = await db.execute(
                    select(Episode).where(
                        Episode.season_id == season.id,
                        Episode.episode_number == ep_num,
                    )
                )
                ep = result2.scalar_one_or_none()

                if ep is None:
                    # Episode not in our library — create a metadata-only row
                    ep = Episode(
                        season_id=season.id,
                        show_id=show_item_id,
                        episode_number=ep_num,
                    )
                    db.add(ep)

                ep.tmdb_id = ep_data.get("id")
                ep.title = ep_data.get("name")
                ep.synopsis = ep_data.get("overview") or None
                ep.runtime = ep_data.get("runtime")
                raw_air = ep_data.get("air_date", "")
                if raw_air:
                    try:
                        dt = datetime.strptime(raw_air, "%Y-%m-%d")
                        ep.air_date = f"{dt.strftime('%b')} {dt.day}, {dt.year}"
                    except ValueError:
                        ep.air_date = raw_air

        await db.commit()
    log.debug("Episode metadata enriched for show %d", show_item_id)


async def enrich_missing_episodes():
    """
    Startup task: find shows with un-enriched episode metadata and fill them in.
    Runs once at boot; exits immediately if everything is already populated.
    """
    async with AsyncSessionLocal() as db:
        result = await db.execute(
            select(MediaItem.id, MediaItem.tmdb_id, MediaItem.title)
            .join(Season, Season.show_id == MediaItem.id)
            .join(Episode, Episode.season_id == Season.id)
            .where(MediaItem.type == "show")
            .where(MediaItem.tmdb_id.isnot(None))
            .where(Episode.title.is_(None))
            .distinct()
        )
        rows = result.all()

    if not rows:
        log.debug("Episode enrichment: all shows up to date")
        return

    log.info("Episode enrichment: %d show(s) need metadata — fetching in background", len(rows))
    for item_id, tmdb_id, title in rows:
        try:
            await _enrich_show_episodes(item_id, tmdb_id)
            log.info("Episode enrichment done: %s", title)
        except Exception:
            log.exception("Episode enrichment failed for show %d (%s)", item_id, title)
        await asyncio.sleep(0.5)
    log.info("Episode enrichment: complete")


# ── Primary version logic ─────────────────────────────────────────────────────

async def _recompute_primary_version(db: AsyncSession, movie_id: int):
    """Mark the highest-quality version as primary."""
    result = await db.execute(
        select(MovieVersion).where(MovieVersion.movie_id == movie_id)
    )
    versions = result.scalars().all()
    if not versions:
        return

    best = max(versions, key=lambda v: (quality_rank(v.quality), bool(v.hdr)))
    for v in versions:
        v.is_primary = v.id == best.id


# ── DB helpers ────────────────────────────────────────────────────────────────

async def _get_version_by_path(db: AsyncSession, path: str) -> Optional["MovieVersion"]:
    r = await db.execute(select(MovieVersion).where(MovieVersion.file_path == path))
    return r.scalar_one_or_none()


async def _get_episode_by_path(db: AsyncSession, path: str) -> Optional["Episode"]:
    r = await db.execute(select(Episode).where(Episode.file_path == path))
    return r.scalar_one_or_none()


async def _get_or_create_collection(db: AsyncSession, cdata: dict) -> Optional[int]:
    tmdb_cid = cdata.get("id")
    if tmdb_cid is None:
        return None
    result = await db.execute(
        select(Collection).where(Collection.tmdb_id == tmdb_cid)
    )
    col = result.scalar_one_or_none()
    if col is None:
        col = Collection(
            tmdb_id=tmdb_cid,
            name=cdata.get("name", ""),
            overview=cdata.get("overview"),
        )
        db.add(col)
        await db.flush()
    return col.id


# ── Slug generation ───────────────────────────────────────────────────────────

def _slugify(text: str) -> str:
    text = unicodedata.normalize("NFKD", text)
    text = text.encode("ascii", "ignore").decode("ascii")
    text = text.lower()
    text = re.sub(r"[^\w\s-]", "", text)
    text = re.sub(r"[-\s]+", "-", text)
    return text.strip("-")


async def _unique_slug(db: AsyncSession, base: str, year: Optional[int] = None) -> str:
    """Return `base` or `base-year` if `base` is already taken."""
    r = await db.execute(select(MediaItem).where(MediaItem.slug == base))
    if r.scalar_one_or_none() is None:
        return base
    candidate = f"{base}-{year}" if year else f"{base}-2"
    r = await db.execute(select(MediaItem).where(MediaItem.slug == candidate))
    if r.scalar_one_or_none() is None:
        return candidate
    # Absolute fallback: append a counter
    for i in range(3, 50):
        c = f"{base}-{i}"
        r = await db.execute(select(MediaItem).where(MediaItem.slug == c))
        if r.scalar_one_or_none() is None:
            return c
    return f"{base}-{year or 'x'}"


# ── Palette generation ────────────────────────────────────────────────────────

def _generate_palette(tmdb_id: int) -> list[str]:
    """
    Deterministic two-color palette from TMDB ID using golden-angle hue spacing.
    Produces dark, slightly saturated tones matching the cinematic UI aesthetic.
    """
    hue = (tmdb_id * 137.508) % 360
    hue2 = (hue + 55) % 360

    def hsl_hex(h: float, s: float, l: float) -> str:
        r, g, b = colorsys.hls_to_rgb(h / 360, l, s)
        return "#{:02x}{:02x}{:02x}".format(int(r * 255), int(g * 255), int(b * 255))

    return [
        hsl_hex(hue, 0.40, 0.06),   # very dark, slightly warm/cool
        hsl_hex(hue2, 0.55, 0.21),  # dark but more chromatic
    ]


# ── Cert / rating helpers ─────────────────────────────────────────────────────

def _extract_cert_movie(release_dates: Optional[dict]) -> Optional[str]:
    if not release_dates:
        return None
    for country in release_dates.get("results", []):
        if country.get("iso_3166_1") == "US":
            for rd in country.get("release_dates", []):
                cert = rd.get("certification")
                if cert:
                    return cert
    return None


def _extract_cert_tv(content_ratings: Optional[dict]) -> Optional[str]:
    if not content_ratings:
        return None
    for r in content_ratings.get("results", []):
        if r.get("iso_3166_1") == "US":
            return r.get("rating")
    return None
