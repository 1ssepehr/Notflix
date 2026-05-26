"""
Subtitle and media track detection via ffprobe.

ffprobe is bundled with ffmpeg and is almost certainly already present if
mpv is installed. Falls back gracefully when ffprobe isn't on PATH.
"""
import json
import logging
import subprocess
from pathlib import Path
from typing import Optional

from config import settings

log = logging.getLogger(__name__)

_FFPROBE_AVAILABLE: Optional[bool] = None


def _check_ffprobe() -> bool:
    global _FFPROBE_AVAILABLE
    if _FFPROBE_AVAILABLE is not None:
        return _FFPROBE_AVAILABLE
    try:
        subprocess.run(
            ["ffprobe", "-version"],
            capture_output=True,
            timeout=5,
            check=True,
        )
        _FFPROBE_AVAILABLE = True
    except (FileNotFoundError, subprocess.CalledProcessError, subprocess.TimeoutExpired):
        log.warning("ffprobe not found — embedded subtitle detection disabled")
        _FFPROBE_AVAILABLE = False
    return _FFPROBE_AVAILABLE


def get_subtitle_tracks(file_path: Path) -> list[dict]:
    """
    Return a list of subtitle track dicts for the given video file.
    Each dict has: {"source": "embedded"|"external", "lang": str, "format": str, "path": str|None}
    """
    tracks = []

    # 1. External subtitle files alongside the video
    for ext in settings.subtitle_extensions:
        for srt in file_path.parent.glob(f"{file_path.stem}*{ext}"):
            lang = _guess_lang_from_filename(srt.name, file_path.stem)
            tracks.append({
                "source": "external",
                "lang": lang,
                "format": ext.lstrip("."),
                "path": str(srt),
            })

    # 2. Embedded tracks via ffprobe
    if _check_ffprobe():
        tracks.extend(_probe_embedded(file_path))

    return tracks


def has_any_subs(tracks: list[dict]) -> bool:
    return len(tracks) > 0


def _probe_embedded(file_path: Path) -> list[dict]:
    try:
        result = subprocess.run(
            [
                "ffprobe", "-v", "quiet",
                "-print_format", "json",
                "-show_streams",
                str(file_path),
            ],
            capture_output=True,
            text=True,
            timeout=30,
        )
        data = json.loads(result.stdout)
    except Exception as exc:
        log.debug("ffprobe failed for %s: %s", file_path.name, exc)
        return []

    embedded = []
    for stream in data.get("streams", []):
        if stream.get("codec_type") != "subtitle":
            continue
        tags = stream.get("tags", {})
        lang = tags.get("language") or tags.get("lang") or "und"
        codec = stream.get("codec_name", "unknown")
        embedded.append({
            "source": "embedded",
            "lang": lang,
            "format": codec,
            "path": None,
        })
    return embedded


def _guess_lang_from_filename(srt_name: str, video_stem: str) -> str:
    """
    Extract language from filenames like 'Movie.en.srt', 'Movie.Spanish.srt'.
    Falls back to 'und' (undetermined).
    """
    suffix = srt_name.lower().replace(video_stem.lower(), "").strip("._- ")
    suffix = suffix.rsplit(".", 1)[0]  # drop extension

    lang_map = {
        "en": "English", "eng": "English",
        "es": "Spanish", "spa": "Spanish", "spanish": "Spanish",
        "fr": "French", "fre": "French", "french": "French",
        "de": "German", "ger": "German", "german": "German",
        "it": "Italian", "ita": "Italian", "italian": "Italian",
        "pt": "Portuguese", "por": "Portuguese",
        "ar": "Arabic", "ara": "Arabic",
        "ja": "Japanese", "jpn": "Japanese",
        "ko": "Korean", "kor": "Korean",
        "zh": "Chinese", "chi": "Chinese", "zho": "Chinese",
        "hi": "Hindi", "hin": "Hindi",
        "fa": "Persian", "per": "Persian",
        "sdh": "English [SDH]",
    }
    return lang_map.get(suffix, suffix.capitalize() or "Unknown")
