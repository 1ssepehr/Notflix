# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Monorepo layout

```
Notflix/
├── src/                React frontend (Vite + ES modules)
├── backend/            FastAPI backend (Python)
├── styles.css          Global stylesheet (referenced by index.html)
├── index.html          Vite entry point
├── package.json        Frontend deps
├── vite.config.js
└── Launch Notflix.vbs  One-click launcher (windowless backend + browser open)
```

> **Legacy files at root**: `Notflix.html`, `app.jsx`, `components.jsx`, `data.js`, `home.jsx`, `movie.jsx`, `search.jsx`, `tv.jsx`, `tweaks-panel.jsx` are the old CDN/no-module version — dead code. The live app is entirely in `src/`.

## Running the app

### Dev mode (hot-reload)

```
# Terminal 1 — backend with auto-reload
cd backend
set NOTFLIX_DEV=1    # Windows; enables uvicorn --reload
python main.py       # http://127.0.0.1:8000

# Terminal 2 — frontend Vite HMR server
npm install          # first time only
npm run dev          # http://localhost:5173
```

### Run mode (no terminals)

```
npm run build                # once; re-run after any frontend change
```
Then double-click **`Launch Notflix.vbs`**. It starts the backend via `pythonw` (no console window) and opens `http://127.0.0.1:8000` in the default browser. The built `dist/` is served by FastAPI directly — no Vite process needed.

**Backend config**: copy `backend/.env.example` → `backend/.env` and fill in TMDB/OMDB keys, media dirs, and `MEDIA_PLAYER` path.

## Architecture

### Module system

Standard Vite + React 18 + ES modules. Entry: `index.html` → `src/main.jsx` → `src/App.jsx`. All imports use `import`/`export`; no `window.*` globals, no CDN React/Babel.

### Data layer (backend API)

`src/api.js` is the single API client. `API_BASE` is `'http://127.0.0.1:8000'` in dev (detected via `import.meta.env.DEV`) and `''` (same-origin) in the built app.

| Function | Endpoint | Returns |
|----------|----------|---------|
| `fetchLibrary()` | `GET /api/library` | `LibrarySchema` object |
| `searchLibrary(q, signal)` | `GET /api/search?q=…` | `MediaItemSchema[]` |
| `searchWeb(q, signal)` | `GET /api/search/web?q=…` | stub items |
| `patchWatchlist(slug, bool)` | `PATCH /api/watchlist/{slug}` | — |
| `playItem(slug, opts)` | `POST /api/play/{slug}` | — |
| `triggerScan()` | `POST /api/scan` | — |
| `getScanStatus()` | `GET /api/scan/status` | — |

The library shape is:
```js
{ movies, shows, web, all, byId, collections }
```
`byId` is the O(1) lookup used by the detail pages. `web` items are TMDB results not in library — shown in Search with a "Request" CTA.

Poster and backdrop images are served from the backend as full URLs (`http://127.0.0.1:8000/images/…`). `PosterArt` and `BackdropArt` in `components.jsx` display them with an `onError` fallback to palette-based gradient art.

### State and routing (`src/App.jsx`)

All mutable state lives in `App()`. The library is fetched on mount; `LoadingScreen` / `ErrorScreen` handle the pending/error states.

| State | Type | Purpose |
|-------|------|---------|
| `library` | `LibrarySchema \| null` | Full backend payload |
| `route` | `{ page, id? }` | Current view |
| `historyStack` | `{ route, scrollY, railScrolls }[]` | Back-navigation stack; synced with `window.history` so the browser back button works |
| `watchlist` | `Set<id>` | Seeded from `item.watchlist` in API response; optimistic PATCH on toggle |
| `watched` | `Set<id>` | Client-side only (no backend persistence yet) |
| `query` | string | Search input |
| `filters` | `{ genres, rating, sort }` | Shared filter bar state |
| `toast` | string\|null | Ephemeral "launching mpv" toast |
| `t` (tweaks) | object | Design tokens from `useTweaks` |

**Navigation**: `navigate({ page, id? })` pushes to `historyStack` and calls `window.history.pushState`. On back, scroll position (`scrollY`) and each `.shelf-rail` scroll offset (`railScrolls`) are restored via `requestAnimationFrame` after the previous page re-mounts.

**Page transitions**: forward navigation applies `.page-enter` (rise-in); back navigation applies `.page-enter-back` (fade). Both are CSS animations defined in `styles.css`.

### TweaksPanel protocol (`src/TweaksPanel.jsx`)

Bottom-right floating design panel. `useTweaks(defaults)` hook:
- Reads initial values from the `/*EDITMODE-BEGIN*/…/*EDITMODE-END*/` JSON block in `App.jsx`
- Persists changes via `postMessage({ type: '__edit_mode_set_keys', edits })` to the Claude Code edit-mode harness
- Applies theme tokens as CSS custom properties

Panel activated by `__activate_edit_mode` postMessage; closing posts `__edit_mode_dismissed`.

### Theming

CSS custom properties set on `:root` by `App`'s `useEffect`. Key vars: `--accent`, `--accent-ink`, `--serif`, `--sans`, `--mono`, `--poster-w`, `--bd-mix`, `--bd-grain`. `document.body.dataset.corners` switches `soft` vs `sharp` corner styles. Accent luminance is computed inline to pick `--accent-ink` (dark or light text on top of the accent colour).

### Page components

| Component | File | What it renders |
|-----------|------|-----------------|
| `Home` | `src/Home.jsx` | Hero (daily rotating pick from well-rated items with backdrops, seeded by date) + horizontal `Shelf` rows; guards genre shelves with `.length > 0` |
| `CatalogPage` | `src/App.jsx` | Full-width grid with `FilterBar` (Films / Series tabs) |
| `WatchlistPage` | `src/App.jsx` | "Up next" + "Already watched" grids |
| `Search` | `src/Search.jsx` | AbortController-managed parallel local + web fetch; skeleton loading |
| `MovieDetail` | `src/MovieDetail.jsx` | Backdrop + poster column + metadata + versions + cast rail + similar shelf; also exports `Footer` |
| `TVDetail` | `src/TVDetail.jsx` | Same as MovieDetail + season tabs + compact episode list; defaults play to S1E1 ("Play from pilot"); imports `Footer` from MovieDetail |

### Shared components (`src/components.jsx`)

- `PosterCard` — universal card: hover modes (`lift`, `scale`, `glow`, `reveal`), watchlist corner button, watched badge
- `PosterArt` / `BackdropArt` — real images when `item.poster`/`item.backdrop` present; `onError` falls back to CSS gradient from `item.palette`
- `CastCard` — actor name + character overlaid on a real TMDB profile photo (if available) or a palette gradient fallback
- `Shelf` — horizontally scrollable row with arrow buttons and drag-to-scroll; shelf title is the clickable "See all" link
- `FilterBar` + `ChipGroup` — genre multi-select, rating filter, sort dropdown
- `Nav` — top bar with Cmd+K / Ctrl+K search shortcut; ← back button when `historyStack` is non-empty
- `SkeletonCard` — loading placeholder for search results
- `Icon` / `RatingIcon` — inline SVG objects (no icon-library dependency)

### Backend (`backend/`)

All API routes are registered under `/api`. FastAPI serves the built frontend from `../dist/` when that directory exists; a `/{full_path:path}` catch-all returns `index.html` for SPA routing. When `dist/` is absent (dev mode) the root redirects to `/docs`.

**Scanner** (`backend/scanner/scanner.py`):
- `enrich_missing_episodes()` runs as a background task on startup, filling in TMDB metadata for episodes that have a file but no metadata yet.
- `FailedLookup` DB table: if TMDB returns no match for a file, the lookup is skipped for 7 days or until the file's mtime changes, preventing repeated failed network calls on every scan.

**Cast photos**: TMDB credits include `profile_path`; the scanner downloads `w185` thumbnails to `cache/cast/{person_id}/photo.jpg` and exposes them as full URLs in `CastMemberSchema.photo`.
