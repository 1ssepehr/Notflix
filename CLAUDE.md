# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Notflix is a macOS desktop app: Tauri 2 shell, Rust core, React UI, SQLite. Read
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) before adding a feature: it has the
layer rules and step-by-step recipes.

## Layout

```
crates/notflix-core/   All behaviour. No UI dependency.
crates/notflix-cli/    `notflix parse|scan|library`, the core without a UI.
src-tauri/             Thin shell: commands, scan events, image protocol.
src/                   React UI. src/api.js is the only file that talks to Tauri.
styles.css             Global stylesheet.
```

## Commands

```bash
npm run app:dev     # app with hot reload
npm run app:build   # target/release/bundle/macos/Notflix.app
npm test            # cargo test --workspace
cargo clippy --workspace --all-targets
```

The CLI reads the app's data unless `NOTFLIX_DATA_DIR` is set:
`cargo run -p notflix-cli -- scan`.

## Rules

- Logic goes in `notflix-core`, with a test. A Tauri command is one line.
- Schema changes are new files in `crates/notflix-core/migrations/`. Never edit a shipped one.
- `model.rs` defines what the UI receives. Fields serialize as camelCase.
- OS-specific code goes in `platform.rs`.
- Never modify or delete media files. Pruning only touches database rows.
- The library is on an external exFAT drive that may be unplugged. Handle missing paths.

## UI notes

- All mutable state lives in `App()` in `src/App.jsx`; routing is `route` plus a
  `historyStack` synced with `window.history`.
- Theme tokens are CSS custom properties set in `App`. `TweaksPanel` is the design panel.
- `PosterArt` and `BackdropArt` fall back to palette gradients when an image fails.
