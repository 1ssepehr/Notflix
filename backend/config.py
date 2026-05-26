from pydantic_settings import BaseSettings, SettingsConfigDict
from pydantic import field_validator
from typing import Annotated
import json


class Settings(BaseSettings):
    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        env_parse_none_str="null",
    )

    # API keys
    tmdb_api_key: str = ""
    omdb_api_key: str = ""

    # Media library roots
    movie_dirs: list[str] = ["H:/Movies"]
    tv_dirs: list[str] = ["H:/TV Shows"]

    # Storage
    db_path: str = "notflix.db"
    image_cache_dir: str = "cache/images"

    # Server
    host: str = "127.0.0.1"
    port: int = 8000

    # Scanner
    auto_scan_interval_hours: int = 0  # 0 = disabled

    # Player — name or full path to the video player executable
    # Examples: "mpv", "vlc", "potplayer64", "C:/Program Files/DAUM/PotPlayer/PotPlayerMini64.exe"
    media_player: str = "mpv"

    # File extensions recognised as video
    video_extensions: list[str] = [".mkv", ".mp4", ".avi", ".mov", ".m4v", ".ts", ".wmv"]
    subtitle_extensions: list[str] = [".srt", ".ass", ".sub", ".vtt", ".ssa"]

    @field_validator("movie_dirs", "tv_dirs", "video_extensions", "subtitle_extensions", mode="before")
    @classmethod
    def parse_json_list(cls, v):
        if isinstance(v, str):
            try:
                return json.loads(v)
            except json.JSONDecodeError:
                return [v]
        return v


settings = Settings()
