# Notflix

A personal media library for macOS: browse your local movies and shows in a
cinematic interface, and play them in IINA.

**Stack**: Tauri 2 · Rust core · React 18 · SQLite · TMDB and OMDb metadata

## Build

Needs the Xcode Command Line Tools, Rust (`brew install rust`) and Node.

```bash
npm install
```

```bash
npm run app:build
```

The app is at `target/release/bundle/macos/Notflix.app`. Drag it to Applications.

For development with hot reload, run `npm run app:dev`. Run tests with `npm test`.

## Set up

Open **Settings** in the app (the slider icon, top right):

1. Add your movie and TV folders.
2. Add a TMDB API key (free at [themoviedb.org](https://www.themoviedb.org/settings/api)).
3. Optionally add an OMDb key for IMDb and Rotten Tomatoes scores ([omdbapi.com](https://www.omdbapi.com/apikey.aspx)).
4. Press **Scan now**.

`ffprobe` (`brew install ffmpeg`) enables detection of embedded subtitles.

Data lives in `~/Library/Application Support/app.notflix.desktop/`. Your media
files are never modified.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how it's built and how to extend it.
