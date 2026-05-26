"""
OMDB client — used solely to enrich IMDb ratings after a TMDB match.
Free tier: 1000 req/day. We call it once per newly indexed title, not per request.
"""
import logging
from typing import Optional

import httpx

from config import settings

log = logging.getLogger(__name__)

OMDB_BASE = "https://www.omdbapi.com"


class OMDBClient:
    def __init__(self):
        self._key = settings.omdb_api_key
        self._http: Optional[httpx.AsyncClient] = None

    async def start(self):
        self._http = httpx.AsyncClient(timeout=15.0)

    async def stop(self):
        if self._http:
            await self._http.aclose()

    async def get_by_imdb_id(self, imdb_id: str) -> Optional[dict]:
        if not self._key or not imdb_id:
            return None
        try:
            resp = await self._http.get(
                OMDB_BASE, params={"apikey": self._key, "i": imdb_id}
            )
            resp.raise_for_status()
            data = resp.json()
            return data if data.get("Response") == "True" else None
        except Exception as exc:
            log.debug("OMDB lookup failed (%s): %s", imdb_id, exc)
            return None

    def extract_imdb_rating(self, data: dict) -> Optional[float]:
        try:
            return float(data.get("imdbRating", "N/A"))
        except (ValueError, TypeError):
            return None

    def extract_rt_score(self, data: dict) -> Optional[int]:
        for r in data.get("Ratings", []):
            if r.get("Source") == "Rotten Tomatoes":
                try:
                    return int(r["Value"].rstrip("%"))
                except (ValueError, TypeError):
                    pass
        return None


omdb = OMDBClient()
