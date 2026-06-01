# Notflix

A personal media library app — browse, filter, and play your local movies and TV shows through a polished Netflix-style UI.

**Stack**: React 18 + Vite frontend · FastAPI + SQLite backend · TMDB/OMDb metadata

---

## Quick start

### 1. Configure the backend

```
cp backend/.env.example backend/.env
```

Edit `.env` and set:
- `TMDB_API_KEY` — free key from [themoviedb.org](https://www.themoviedb.org/settings/api)
- `OMDB_API_KEY` — free key from [omdbapi.com](https://www.omdbapi.com/apikey.aspx)
- `MOVIE_DIRS` / `TV_DIRS` — paths to your media folders
- `MEDIA_PLAYER` — e.g. `mpv`, `vlc`, or a full exe path

### 2. Install Python deps

```
cd backend
pip install -r requirements.txt
```

### 3. Install frontend deps

```
npm install
```

---

## Running

### Dev mode (live reload while editing)

```
# Terminal 1
cd backend
set NOTFLIX_DEV=1 && python main.py    # http://127.0.0.1:8000

# Terminal 2
npm run dev                             # http://localhost:5173
```

### Run mode (no terminals, one click)

Build the frontend once:
```
npm run build
```

Then double-click **`Launch Notflix.vbs`**. The backend starts hidden and the app opens at `http://127.0.0.1:8000`. Re-run `npm run build` after any frontend changes; backend changes take effect on next launch.

---

## Features

- Browse movies and TV shows from your local library
- Metadata, posters, and backdrops from TMDB/OMDb (with failure caching — no repeated failed lookups)
- Cast photos fetched from TMDB
- Filter by genre, rating, sort order
- Watchlist and watched tracking
- Full-text search + TMDB discovery for titles not in your library
- One-click play via mpv, VLC, or any configured player
- TV season tabs with compact episode list; defaults to S1E1
- Back navigation with scroll position restored; browser back button works
- Page transitions (rise-in forward, fade back)
- Drag-to-scroll shelves
- Daily rotating hero pick, seeded by date
- Design tweaks panel (Claude Code edit-mode integration)
