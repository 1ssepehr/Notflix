"""
Filename parser — thin, opinionated wrapper around guessit.

guessit is lazy-loaded on first call (~300ms startup cost); subsequent calls
are fast. Mappings normalise the many source/codec/quality strings seen in
real rip filenames into the small set the frontend expects.
"""
from pathlib import Path
from typing import Optional
import re

# guessit import deferred so startup doesn't pay the cost until first scan
_guessit = None

def _load_guessit():
    global _guessit
    if _guessit is None:
        from guessit import guessit as _gf
        _guessit = _gf
    return _guessit


def parse_filename(file_path: str | Path) -> dict:
    """
    Returns a normalised dict with the fields the scanner cares about.
    All values are Python-native types; nothing is a guessit Babelstone.
    """
    path = Path(file_path)
    gf = _load_guessit()
    try:
        raw = gf(path.name)
    except Exception:
        raw = {}

    # Convert any guessit Babelstone containers to plain Python
    raw = {k: _unwrap(v) for k, v in raw.items()}

    item_type = "episode" if ("season" in raw or "episode" in raw) else "movie"

    return {
        "title": str(raw.get("title", "")).strip(),
        "year": raw.get("year"),
        "type": item_type,
        # TV episode fields
        "season": raw.get("season"),
        "episode": raw.get("episode"),
        "episode_title": raw.get("episode_title"),
        # Technical
        "quality": _map_quality(raw.get("screen_size", "")),
        "codec": _map_codec(raw.get("video_codec", "")),
        "source": _map_source(raw.get("source", "")),
        "hdr": _map_hdr(raw.get("hdr")),
        "bit_depth": raw.get("bit_depth"),
        "audio_channels": _str_or_none(raw.get("audio_channels")),
        "is_3d": bool(raw.get("3d")),
        "edition": _flatten_edition(raw.get("edition")),
        "release_group": raw.get("release_group"),
        "container": raw.get("container") or path.suffix.lstrip(".").lower(),
    }


def _unwrap(v):
    """Collapse guessit list values to scalars where a single value is expected."""
    if isinstance(v, list):
        return v[0] if len(v) == 1 else v
    return v


def _str_or_none(v) -> Optional[str]:
    return str(v) if v is not None else None


def _flatten_edition(edition) -> Optional[str]:
    if edition is None:
        return None
    if isinstance(edition, list):
        return " + ".join(str(e) for e in edition)
    return str(edition)


def _map_quality(screen_size: str) -> str:
    s = str(screen_size).upper()
    if "2160" in s or s == "4K":
        return "4K"
    if "1080" in s:
        return "1080p"
    if "720" in s:
        return "720p"
    if "480" in s:
        return "480p"
    if "576" in s:
        return "576p"
    return screen_size or "Unknown"


def _map_codec(codec: str) -> str:
    c = str(codec).upper()
    if any(x in c for x in ("H.265", "HEVC", "X265")):
        return "HEVC"
    if any(x in c for x in ("H.264", "X264", "AVC")):
        return "H.264"
    if "AV1" in c:
        return "AV1"
    if "VP9" in c:
        return "VP9"
    return codec or ""


def _map_source(source: str) -> str:
    s = str(source).upper()
    if any(x in s for x in ("BLU-RAY", "BLURAY", "BDRIP", "BRRIP", "BRIP")):
        return "BluRay"
    if "WEB-DL" in s:
        return "WEB-DL"
    if "WEBRIP" in s or "WEB-RIP" in s:
        return "WEBRip"
    if "HDTV" in s:
        return "HDTV"
    if "DVDSCR" in s or "DVD" in s:
        return "DVD"
    if "AMZN" in s or "AMAZON" in s:
        return "WEB-DL"
    if "ATVP" in s or "APPLE" in s:
        return "WEB-DL"
    return source or ""


def _map_hdr(hdr) -> Optional[str]:
    if not hdr:
        return None
    if isinstance(hdr, list):
        hdr = hdr[0]
    h = str(hdr).upper()
    if "DOLBY" in h or h == "DV":
        return "Dolby Vision"
    if "HDR10+" in h:
        return "HDR10+"
    if "HDR10" in h:
        return "HDR10"
    if "HDR" in h:
        return "HDR"
    return str(hdr)


# ── Quality ordering ──────────────────────────────────────────────────────────

_QUALITY_RANK = {"4K": 4, "1080p": 3, "720p": 2, "480p": 1, "Unknown": 0}

def quality_rank(q: Optional[str]) -> int:
    return _QUALITY_RANK.get(q or "Unknown", 0)
