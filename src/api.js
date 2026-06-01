// In dev (Vite HMR server) hit the backend directly; in the built app
// everything is served from the same origin so no prefix is needed.
export const API_BASE = import.meta.env.DEV ? 'http://127.0.0.1:8000' : '';

export async function fetchLibrary() {
  const r = await fetch(`${API_BASE}/api/library`);
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}

export async function searchLibrary(q, signal) {
  const r = await fetch(`${API_BASE}/api/search?q=${encodeURIComponent(q)}`, { signal });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}

export async function searchWeb(q, signal) {
  const r = await fetch(`${API_BASE}/api/search/web?q=${encodeURIComponent(q)}`, { signal });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}

export async function patchWatchlist(slug, on_watchlist) {
  return fetch(`${API_BASE}/api/watchlist/${slug}`, {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ on_watchlist }),
  });
}

export async function playItem(slug, opts = {}) {
  // opts for movies: { versionIdx: 0 }
  // opts for shows:  { season: 1, episode: 3 }  — omit both for first available
  const params = new URLSearchParams();
  if (opts.versionIdx != null) params.set('version', opts.versionIdx);
  if (opts.season   != null) params.set('season',  opts.season);
  if (opts.episode  != null) params.set('episode', opts.episode);
  const r = await fetch(`${API_BASE}/api/play/${slug}?${params}`, { method: 'POST' });
  if (!r.ok) {
    const body = await r.json().catch(() => ({}));
    throw new Error(body.detail || `HTTP ${r.status}`);
  }
  return r.json();
}

export async function triggerScan() {
  const r = await fetch(`${API_BASE}/api/scan`, { method: 'POST' });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}

export async function getScanStatus() {
  const r = await fetch(`${API_BASE}/api/scan/status`);
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}
