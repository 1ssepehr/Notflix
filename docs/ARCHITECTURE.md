# Architecture

Notflix is a Tauri 2 desktop app: a React UI in the system webview over a Rust
core, with SQLite for state and TMDB and OMDb for metadata. Playback is handed
to an external player (IINA by default).

```
React UI (src/)
   │  src/api.js: the only file that talks to Tauri
   ▼
Tauri shell (src-tauri/): commands, scan events, image protocol, window. No logic.
   ▼
notflix-core (crates/notflix-core/): all behaviour. No UI dependency.
   ├─ model.rs      the data contract with the UI
   ├─ library.rs    database → model, watchlist, resolving what to play
   ├─ scanner/      discover → files → prune → episodes → ratings → images
   ├─ parser.rs     release filename → title, year, episode, quality
   ├─ metadata/     MetadataProvider and RatingsProvider traits; TMDB and OMDb
   ├─ images.rs     on-disk image cache
   ├─ settings.rs   settings.json
   ├─ platform.rs   everything OS-specific
   └─ db.rs + migrations/

notflix-cli (crates/notflix-cli/): the same core without a UI, for diagnostics.
```

## Rules that keep it scalable

1. **Behaviour lives in the core.** A Tauri command is one line calling `Core`. If
   a feature can't be exercised from a test or the CLI, it's in the wrong layer.
2. **`model.rs` is the contract.** The React code reads these field names, always
   camelCase. Database rows are private to `library.rs` and the scanner.
3. **Schema changes are migrations.** Add `migrations/000N_name.sql`; it runs on
   next launch. Never edit a migration that has shipped.
4. **Scan phases are resumable.** Each works out what is still missing from the
   database rather than relying on in-memory state, so an interrupted scan just
   continues. Network failures never lose work.
5. **External services sit behind traits.** Tests use in-memory providers.
6. **OS differences live in `platform.rs`** plus `image_base_url` in the shell.

## Recipes

**A new user-facing feature** (for example custom lists):
1. Migration for the tables.
2. Core: a module with the queries, a method on `Core`, types in `model.rs`.
3. Test in `crates/notflix-core/tests/`.
4. `src-tauri/src/commands.rs`: a one-line command; register it in `lib.rs`.
5. `src/api.js`: a wrapper. Then the React page, plus a `route.page` case in `App.jsx`.

**A new enrichment step**: write a function that queries for what's missing, add
a `ScanPhase`, and call it from `scanner::run`.

**A new metadata source**: implement the trait in `metadata/` and construct it in
`Core::providers`.

**Windows support**: fill in the `cfg` branches in `platform.rs`, add `msi` or
`nsis` to `bundle.targets`, and test image URLs (`image_base_url` already uses the
WebView2 form). Nothing else in the core is OS-specific.

## Decisions worth knowing

- **Own filename parser.** Checked against the real library (1,194 files): it
  matches `guessit` on all but 5, and those favour it ("Part 1" is kept, so two
  films don't merge). Add a test case to `parser.rs` for any new naming style.
- **A TMDB id is unique only within a kind.** Movie 155 and show 155 are unrelated.
- **Files are never modified.** Pruning edits database rows only, and only under a
  folder read completely in that scan, so an unplugged drive changes nothing.
  Titles with no files left are hidden, keeping metadata and watchlist state.
- **Images are a custom protocol** (`notflix-image://`), so the webview gets no
  general filesystem access. The core rejects paths that leave the cache.
- **Settings are a JSON file** with mode 0600, not the Keychain: an ad-hoc signed
  app would trigger a Keychain prompt after each rebuild.
- **Hidden files are skipped** because macOS writes `._name` files to exFAT drives.

## Known gaps

- "Watched" state is held in React and lost on restart (backlog: watch history).
- The Google Fonts stylesheet needs a connection; offline falls back to system fonts.
- The app is ad-hoc signed, so macOS may ask again for drive access after a rebuild.
