"""
Notflix backend — entry point.

Run with:
    uvicorn main:app --reload --host 127.0.0.1 --port 8000

Or directly:
    python main.py
"""
import os
# Force UTF-8 for all I/O on Windows (cp1252 default chokes on Unicode in titles/filenames)
os.environ.setdefault("PYTHONUTF8", "1")

import asyncio
import logging
from contextlib import asynccontextmanager
from pathlib import Path

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import FileResponse, RedirectResponse
from fastapi.staticfiles import StaticFiles

from api import detail, library, play, scan, search, watchlist
from config import settings
from database import init_db
from metadata.omdb import omdb
from metadata.tmdb import tmdb

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
    datefmt="%H:%M:%S",
)
log = logging.getLogger(__name__)


@asynccontextmanager
async def lifespan(app: FastAPI):
    # ── Startup ───────────────────────────────────────────────────────────────
    if not settings.tmdb_api_key:
        log.warning(
            "TMDB_API_KEY is not set — metadata fetching will fail. "
            "Get a free key at https://www.themoviedb.org/settings/api"
        )

    await init_db()
    await tmdb.start()
    await omdb.start()

    from scanner.scanner import enrich_missing_episodes
    asyncio.create_task(enrich_missing_episodes())

    # Optional periodic rescan
    if settings.auto_scan_interval_hours > 0:
        asyncio.create_task(_periodic_scan())

    log.info(
        "Notflix backend ready — http://%s:%d",
        settings.host,
        settings.port,
    )
    yield

    # ── Shutdown ──────────────────────────────────────────────────────────────
    await tmdb.stop()
    await omdb.stop()
    log.info("Notflix backend stopped")


async def _periodic_scan():
    """Background task: rescan every N hours when auto_scan_interval_hours > 0."""
    from scanner.scanner import scan_library

    interval = settings.auto_scan_interval_hours * 3600
    while True:
        await asyncio.sleep(interval)
        log.info("Auto-scan triggered (interval: %dh)", settings.auto_scan_interval_hours)
        await scan_library()


app = FastAPI(
    title="Notflix API",
    description="Personal local media library backend",
    version="1.0.0",
    lifespan=lifespan,
)

# CORS: the frontend is served as file:// so Origin is "null".
# This is a local-only server — allow everything.
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

# Serve cached poster/backdrop images
image_dir = Path(settings.image_cache_dir)
image_dir.mkdir(parents=True, exist_ok=True)
app.mount("/images", StaticFiles(directory=str(image_dir)), name="images")

# API routes — all under /api prefix
app.include_router(library.router, prefix="/api", tags=["Library"])
app.include_router(detail.router, prefix="/api", tags=["Detail"])
app.include_router(search.router, prefix="/api", tags=["Search"])
app.include_router(watchlist.router, prefix="/api", tags=["Watchlist"])
app.include_router(scan.router, prefix="/api", tags=["Scanner"])
app.include_router(play.router, prefix="/api", tags=["Player"])


@app.get("/api/health")
async def health():
    return {"status": "ok", "version": app.version}


# ── Frontend (built by `npm run build`) ──────────────────────────────────────
# When dist/ exists, serve the React SPA from the same origin as the API.
# The /assets mount handles hashed JS/CSS bundles; the catch-all returns
# index.html for every other path so client-side routing works correctly.
# When dist/ is absent (pure dev mode), fall back to the API docs redirect.
_DIST = Path(__file__).parent.parent / "dist"

if _DIST.exists():
    app.mount("/assets", StaticFiles(directory=str(_DIST / "assets")), name="frontend-assets")

    @app.get("/{full_path:path}", include_in_schema=False)
    async def spa_fallback(full_path: str):
        candidate = (_DIST / full_path).resolve()
        if candidate.is_relative_to(_DIST.resolve()) and candidate.is_file():
            return FileResponse(str(candidate))
        return FileResponse(str(_DIST / "index.html"))
else:
    @app.get("/", include_in_schema=False)
    async def root():
        return RedirectResponse(url="/docs")


if __name__ == "__main__":
    import uvicorn

    # Set NOTFLIX_DEV=1 in the terminal to get hot-reload; the launcher
    # intentionally omits it so pythonw can run as a single windowless process.
    uvicorn.run(
        "main:app",
        host=settings.host,
        port=settings.port,
        reload=os.getenv("NOTFLIX_DEV") == "1",
        log_level="info",
    )
