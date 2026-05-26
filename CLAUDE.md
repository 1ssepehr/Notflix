# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Monorepo layout

```
Notflix/
├── src/          React frontend (Vite + ES modules)
├── backend/      FastAPI backend (Python)
├── styles.css    Global stylesheet (referenced by index.html)
├── index.html    Vite entry point
├── package.json  Frontend deps
└── vite.config.js
```

> **Legacy files at root**: `Notflix.html`, `app.jsx`, `components.jsx`, `data.js`, `home.jsx`, `movie.jsx`, `search.jsx`, `tv.jsx`, `tweaks-panel.jsx` are the old CDN/no-module version — dead code. The live app is entirely in `src/`.

## Running the app

**Frontend** (Vite dev server):
```
npm install      # first time only
npm run dev      # http://localhost:5173
```

**Backend** (FastAPI — must be running for the frontend to work):
```
cd backend
python main.py   # http://127.0.0.1:8000
```

The frontend fetches all data from the backend at `http://127.0.0.1:8000`. With no backend, `App.jsx` renders `<ErrorScreen>` instead.

**Backend config**: copy `backend/.env.example` → `backend/.env` and fill in TMDB/OMDB keys, media dirs, and `MEDIA_PLAYER` path.

## Architecture

### Module system

Standard Vite + React 18 + ES modules. Entry: `index.html` → `src/main.jsx` → `src/App.jsx`. All imports use `import`/`export`; no `window.*` globals, no CDN React/Babel.

### Data layer (backend API)

`src/api.js` is the single API client. All functions are named exports:

| Function | Endpoint | Returns |
|----------|----------|---------|
| `fetchLibrary()` | `GET /library` | `LibrarySchema` object |
| `searchLibrary(q, signal)` | `GET /search?q=…` | `MediaItemSchema[]` |
| `searchWeb(q, signal)` | `GET /search/web?q=…` | stub items |
| `patchWatchlist(slug, bool)` | `PATCH /watchlist/{slug}` | — |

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
| `watchlist` | `Set<id>` | Seeded from `item.watchlist` in API response; optimistic PATCH on toggle |
| `watched` | `Set<id>` | Client-side only (no backend persistence yet) |
| `query` | string | Search input |
| `filters` | `{ genres, rating, sort }` | Shared filter bar state |
| `toast` | string\|null | Ephemeral "launching mpv" toast |
| `t` (tweaks) | object | Design tokens from `useTweaks` |

Routing is purely client-side object mutation — no URL changes. `navigate({ page: 'detail', id: 'godfather' })` is the pattern. `lib={library}` is prop-threaded (not context) since it's only 1–2 levels deep.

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
| `Home` | `src/Home.jsx` | Hero (most-recently-added item) + horizontal `Shelf` rows; guards genre shelves with `.length > 0` |
| `CatalogPage` | `src/App.jsx` | Full-width grid with `FilterBar` (Films / Series tabs) |
| `WatchlistPage` | `src/App.jsx` | "Up next" + "Already watched" grids |
| `Search` | `src/Search.jsx` | AbortController-managed parallel local + web fetch; skeleton loading |
| `MovieDetail` | `src/MovieDetail.jsx` | Backdrop + poster column + metadata + versions + cast rail + similar shelf; also exports `Footer` |
| `TVDetail` | `src/TVDetail.jsx` | Same as MovieDetail + season tabs + episode list; imports `Footer` from MovieDetail |

### Shared components (`src/components.jsx`)

- `PosterCard` — universal card: hover modes (`lift`, `scale`, `glow`, `reveal`), watchlist corner button, watched badge
- `PosterArt` / `BackdropArt` — real images when `item.poster`/`item.backdrop` present; `onError` falls back to CSS gradient from `item.palette`
- `Shelf` — horizontally scrollable row with arrow buttons
- `FilterBar` + `ChipGroup` — genre multi-select, rating filter, sort dropdown
- `Nav` — top bar with Cmd+K / Ctrl+K search shortcut
- `SkeletonCard` — loading placeholder for search results
- `Icon` / `RatingIcon` — inline SVG objects (no icon-library dependency)
