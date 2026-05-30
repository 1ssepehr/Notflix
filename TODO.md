# Notflix — backlog

## Bugs

- ~~**Back navigation**~~ — implemented: `historyStack` state array in App + `window.history.pushState` so the browser back button also works. A `←` chevron appears in the Nav whenever the stack is non-empty.

- **Hero is always the same item** — the home page hero picks the most-recently-added item, which
  never changes. Consider rotating through the top-5 most-recent on a timer, or picking randomly from
  a curated "editorial" pool.

- **Comedy filter discrepancy** — filtering to "Comedy" on the Movies tab returns results that don't
  show up on the home page. The home shelves are hand-curated (Crime+Drama, Sci-Fi, etc.) and don't
  include a Comedy shelf. Either add a dynamic "Based on your filters" shelf or make the shelves
  respond to the active filter.

- **Home is movie-light** — the hero prefers shows, and most shelves below are genre rows that
  include both. Worth adding an explicit "Films" shelf (recently added movies only) near the top.

- **Cast thumbnails missing** — cast cards show initials/gradient because the scanner never fetches
  TMDB profile images. `_create_movie_item` and `_create_show_item` download poster + backdrop
  but skip `profile_path` from the cast list. Need to download and serve cast headshots similarly.

- **TV play defaults are rough** — "Resume · S2 · E8" always picks the last downloaded episode of
  the active season, not the first unwatched one. Proper fix requires a watched-episode log in the
  DB. Stopgap: default to S1E1 ("Play from pilot") until tracking exists.

## UI / polish

- **Cast rail scrolls horizontally** — same complaint as filter chips (fixed). Should wrap into a
  multi-row grid instead. The `.cast-rail` uses `overflow-x: auto`; switch to a CSS grid.

- **Want more iconography** — feels text-heavy in places; add icons to credit rows (director 🎬,
  composer 🎵, studio), ratings (already have RatingIcon but could be used in more places), and
  the empty states.

## Feature requests

- **Custom lists** — beyond Watchlist, allow creating named lists ("Rewatches", "Show Sarah",
  "Best of 2024"). Needs a `UserList` table in the DB, a list-management UI, and an "Add to list"
  action on cards/detail pages.

- **Watch history + progress** — mark individual episodes as watched (not just the whole show),
  store resume position (percentage or seconds). Unlocks "Continue watching" shelf on home and
  fixes the TV play defaulting issue above.

- **Scheduled / continuous rescanning** — `AUTO_SCAN_INTERVAL_HOURS` exists in config but is off
  by default. Add a UI toggle in the Tweaks panel or a settings page, and show "Last scanned X ago"
  in the footer/nav.
