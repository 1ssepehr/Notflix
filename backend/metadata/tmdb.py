"""
TMDB API client.

One shared singleton (tmdb) started at app lifespan. Wraps all TMDB endpoints
we use, handles 429 rate-limit responses with Retry-After backoff, and caches
poster/backdrop images to disk on first fetch.
"""
import asyncio
import logging
from pathlib import Path
from typing import Optional

import httpx

from config import settings

log = logging.getLogger(__name__)

TMDB_BASE = "https://api.themoviedb.org/3"

# Keep concurrent TMDB requests well under the 40 req/10s free-tier limit.
_semaphore = asyncio.Semaphore(15)


class TMDBClient:
    def __init__(self):
        self._key = settings.tmdb_api_key
        self._http: Optional[httpx.AsyncClient] = None
        self._image_base: Optional[str] = None  # e.g. "https://image.tmdb.org/t/p/"

    async def start(self):
        self._http = httpx.AsyncClient(
            timeout=30.0,
            limits=httpx.Limits(max_connections=20, max_keepalive_connections=10),
        )
        cfg = await self._get("/configuration")
        self._image_base = cfg["images"]["secure_base_url"]
        log.info("TMDB client ready (image base: %s)", self._image_base)

    async def stop(self):
        if self._http:
            await self._http.aclose()

    # ── Core HTTP ────────────────────────────────────────────────────────────

    async def _get(self, path: str, params: dict = None) -> dict:
        assert self._http, "TMDBClient.start() not called"
        url = f"{TMDB_BASE}{path}"
        p = {"api_key": self._key, **(params or {})}
        async with _semaphore:
            for attempt in range(4):
                try:
                    resp = await self._http.get(url, params=p)
                    if resp.status_code == 429:
                        wait = int(resp.headers.get("Retry-After", "10"))
                        log.warning("TMDB rate-limited; sleeping %ds", wait)
                        await asyncio.sleep(wait)
                        continue
                    if resp.status_code == 404:
                        return {}
                    resp.raise_for_status()
                    return resp.json()
                except httpx.TimeoutException:
                    if attempt == 3:
                        raise
                    await asyncio.sleep(2 ** attempt)
        return {}

    # ── Image helpers ────────────────────────────────────────────────────────

    def img_url(self, tmdb_path: Optional[str], size: str = "original") -> Optional[str]:
        if not tmdb_path or not self._image_base:
            return None
        return f"{self._image_base}{size}{tmdb_path}"

    async def cache_image(
        self, tmdb_path: str, local_path: Path, size: str = "w500"
    ) -> bool:
        """Download a TMDB image to local_path if not already cached."""
        if local_path.exists():
            return True
        url = self.img_url(tmdb_path, size)
        if not url:
            return False
        local_path.parent.mkdir(parents=True, exist_ok=True)
        try:
            resp = await self._http.get(url)
            resp.raise_for_status()
            local_path.write_bytes(resp.content)
            return True
        except Exception as exc:
            log.debug("Image download failed (%s): %s", url, exc)
            return False

    # ── Search ───────────────────────────────────────────────────────────────

    async def search_movie(
        self, title: str, year: Optional[int] = None
    ) -> Optional[dict]:
        """Return the top TMDB search result for a movie, or None."""
        params: dict = {"query": title, "include_adult": "false"}
        if year:
            params["year"] = str(year)
        data = await self._get("/search/movie", params)
        results = data.get("results", [])
        if not results and year:
            # Fall back without year — catches off-by-one errors and regional
            # release date differences common in rip metadata.
            params.pop("year")
            data = await self._get("/search/movie", params)
            results = data.get("results", [])
        return results[0] if results else None

    async def search_tv(
        self, title: str, year: Optional[int] = None
    ) -> Optional[dict]:
        params: dict = {"query": title}
        if year:
            params["first_air_date_year"] = str(year)
        data = await self._get("/search/tv", params)
        results = data.get("results", [])
        return results[0] if results else None

    # ── Detail endpoints ─────────────────────────────────────────────────────

    async def get_movie_details(self, tmdb_id: int) -> dict:
        return await self._get(
            f"/movie/{tmdb_id}",
            {
                "append_to_response": (
                    "credits,release_dates,similar,external_ids,"
                    "belongs_to_collection,videos"
                )
            },
        )

    async def get_tv_details(self, tmdb_id: int) -> dict:
        return await self._get(
            f"/tv/{tmdb_id}",
            {"append_to_response": "credits,similar,external_ids,content_ratings,videos"},
        )

    async def get_season_details(self, tmdb_id: int, season_number: int) -> dict:
        return await self._get(f"/tv/{tmdb_id}/season/{season_number}")

    # ── Web-search proxy (for "not in library" results) ──────────────────────

    async def web_search(self, query: str) -> list[dict]:
        """Return lightweight TMDB search hits for use in the 'web' section."""
        movies = (await self._get("/search/movie", {"query": query})).get("results", [])[:4]
        shows = (await self._get("/search/tv", {"query": query})).get("results", [])[:4]
        out = []
        for r in movies:
            out.append({
                "id": f"w-{r['id']}",
                "type": "movie",
                "title": r.get("title", ""),
                "year": int(r.get("release_date", "0")[:4] or 0) or None,
                "ratings": {"tmdb": round(r.get("vote_average", 0), 1) or None},
                "runtime": None,
                "palette": ["#0e0c0a", "#3a3024"],
            })
        for r in shows:
            out.append({
                "id": f"w-{r['id']}",
                "type": "show",
                "title": r.get("name", ""),
                "year": int(r.get("first_air_date", "0")[:4] or 0) or None,
                "ratings": {"tmdb": round(r.get("vote_average", 0), 1) or None},
                "palette": ["#0e0c0a", "#3a3024"],
            })
        return out


# Singleton — started/stopped in app lifespan.
tmdb = TMDBClient()
