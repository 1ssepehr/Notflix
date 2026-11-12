// The single boundary between the UI and the Rust core. Components call these
// functions and never touch Tauri directly. Each maps to a command in
// src-tauri/src/commands.rs. Failures reject with an Error carrying `.code`.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';

async function call(command, args) {
  try {
    return await invoke(command, args);
  } catch (err) {
    const error = new Error(err?.message ?? String(err));
    error.code = err?.code ?? 'unknown';
    throw error;
  }
}

// Commands can't be cancelled, so an aborted caller just stops waiting.
function abortable(promise, signal) {
  if (!signal) return promise;
  return new Promise((resolve, reject) => {
    const abort = () => reject(new DOMException('Aborted', 'AbortError'));
    if (signal.aborted) return abort();
    signal.addEventListener('abort', abort, { once: true });
    promise.then(resolve, reject);
  });
}

// The core sends each item once; the views the pages read are derived here.
export async function fetchLibrary() {
  const { items, collections } = await call('get_library');
  return {
    all: items,
    movies: items.filter((item) => item.type === 'movie'),
    shows: items.filter((item) => item.type === 'show'),
    byId: Object.fromEntries(items.map((item) => [item.id, item])),
    collections,
    web: [],
  };
}

export function searchLibrary(query, signal) {
  return abortable(call('search_library', { query }), signal);
}

export function searchWeb(query, signal) {
  return abortable(call('search_web', { query }), signal);
}

export function setWatchlist(slug, onWatchlist) {
  return call('set_watchlist', { slug, onWatchlist });
}

// request for movies: { versionIdx }; for shows: { season, episode }, or {} for the first episode.
export function playItem(slug, request = {}) {
  return call('play', { slug, request });
}

export function startScan() {
  return call('start_scan');
}

export function getScanStatus() {
  return call('get_scan_status');
}

// Calls back on every scan status change. Returns a function that unsubscribes.
export function onScanStatus(callback) {
  const unlisten = listen('scan:status', (event) => callback(event.payload));
  return () => { unlisten.then((stop) => stop()); };
}

export function getSettings() {
  return call('get_settings');
}

export function updateSettings(settings) {
  return call('update_settings', { settings });
}

export function pickFolder() {
  return openDialog({ directory: true, multiple: false });
}

export function openExternalUrl(url) {
  return openUrl(url);
}
