from sqlalchemy.ext.asyncio import create_async_engine, AsyncSession, async_sessionmaker
from sqlalchemy import text
from pathlib import Path
from models.db import Base
from config import settings
import logging

log = logging.getLogger(__name__)

engine = create_async_engine(
    f"sqlite+aiosqlite:///{settings.db_path}",
    echo=False,
)

AsyncSessionLocal = async_sessionmaker(engine, expire_on_commit=False)


async def init_db():
    Path(settings.image_cache_dir).mkdir(parents=True, exist_ok=True)

    async with engine.begin() as conn:
        # WAL mode: readers don't block writers, writers don't block readers.
        # NORMAL sync: safe enough for local use, much faster than FULL.
        await conn.execute(text("PRAGMA journal_mode=WAL"))
        await conn.execute(text("PRAGMA synchronous=NORMAL"))
        await conn.execute(text("PRAGMA foreign_keys=ON"))
        await conn.execute(text("PRAGMA cache_size=-32000"))   # 32 MB page cache

        await conn.run_sync(Base.metadata.create_all)

        # FTS5 virtual table for full-text search across all library items.
        # Populated manually (no content= link) so we control sync timing.
        await conn.execute(text("""
            CREATE VIRTUAL TABLE IF NOT EXISTS media_fts USING fts5(
                slug       UNINDEXED,
                title,
                synopsis,
                genres,
                director_creator,
                cast_names,
                tokenize   = 'unicode61 remove_diacritics 2'
            )
        """))

    log.info("Database ready: %s", settings.db_path)


async def get_db():
    async with AsyncSessionLocal() as session:
        yield session


async def upsert_fts(session: AsyncSession, slug: str, title: str,
                     synopsis: str, genres: str, director_creator: str,
                     cast_names: str):
    """Keep the FTS index in sync when a MediaItem is inserted or updated."""
    await session.execute(
        text("DELETE FROM media_fts WHERE slug = :slug"),
        {"slug": slug},
    )
    await session.execute(
        text("""
            INSERT INTO media_fts(slug, title, synopsis, genres, director_creator, cast_names)
            VALUES (:slug, :title, :synopsis, :genres, :dc, :cast)
        """),
        {
            "slug": slug,
            "title": title,
            "synopsis": synopsis or "",
            "genres": genres or "",
            "dc": director_creator or "",
            "cast": cast_names or "",
        },
    )
