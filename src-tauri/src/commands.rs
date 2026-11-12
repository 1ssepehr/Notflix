//! The UI's API. Each command is one line over `notflix_core::Core`, and logic
//! never lives here. A new command must also be registered in `lib.rs` and
//! wrapped in `src/api.js`.

use std::sync::Arc;

use notflix_core::model::{Library, MediaItem, PlayRequest, ScanStatus, WebResult};
use notflix_core::{Core, Result, Settings};
use tauri::State;

type CoreState<'a> = State<'a, Arc<Core>>;

#[tauri::command]
pub async fn get_library(core: CoreState<'_>) -> Result<Library> {
    core.library().await
}

#[tauri::command]
pub async fn search_library(core: CoreState<'_>, query: String) -> Result<Vec<MediaItem>> {
    core.search_library(&query).await
}

#[tauri::command]
pub async fn search_web(core: CoreState<'_>, query: String) -> Result<Vec<WebResult>> {
    core.search_web(&query).await
}

#[tauri::command]
pub async fn set_watchlist(core: CoreState<'_>, slug: String, on_watchlist: bool) -> Result<()> {
    core.set_watchlist(&slug, on_watchlist).await
}

#[tauri::command]
pub async fn play(core: CoreState<'_>, slug: String, request: PlayRequest) -> Result<()> {
    core.play(&slug, request).await
}

#[tauri::command]
pub async fn start_scan(core: CoreState<'_>) -> Result<()> {
    core.start_scan()
}

#[tauri::command]
pub fn get_scan_status(core: CoreState<'_>) -> ScanStatus {
    core.scan_status()
}

#[tauri::command]
pub fn get_settings(core: CoreState<'_>) -> Settings {
    core.settings()
}

#[tauri::command]
pub fn update_settings(core: CoreState<'_>, settings: Settings) -> Result<()> {
    core.update_settings(settings)
}
