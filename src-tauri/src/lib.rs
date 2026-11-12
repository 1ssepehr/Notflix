mod commands;

use std::sync::Arc;
use std::time::Duration;

use notflix_core::{Core, CoreConfig};
use tauri::http::{header, Response, StatusCode};
use tauri::{Emitter, Manager};

const IMAGE_SCHEME: &str = "notflix-image";
/// The scan event the UI listens for. Named in `src/api.js` too.
const SCAN_STATUS_EVENT: &str = "scan:status";
/// Scans can change status many times per second; the UI needs far fewer updates.
const SCAN_EVENT_INTERVAL: Duration = Duration::from_millis(250);

/// How WebKit (macOS) and WebView2 (Windows) spell a custom-scheme URL.
fn image_base_url() -> String {
    if cfg!(windows) {
        format!("http://{IMAGE_SCHEME}.localhost")
    } else {
        format!("{IMAGE_SCHEME}://localhost")
    }
}

/// Serves cached images. Cached paths are written once and never change.
fn image_response(core: &Core, uri_path: &str) -> Response<Vec<u8>> {
    let bytes = core
        .image_path(uri_path.trim_start_matches('/'))
        .and_then(|path| std::fs::read(path).ok());
    let builder = Response::builder().header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    match bytes {
        Some(bytes) => builder
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
            .body(bytes),
        None => builder.status(StatusCode::NOT_FOUND).body(Vec::new()),
    }
    .expect("static response headers are valid")
}

/// Pushes scan progress to the UI, at most once per interval.
async fn forward_scan_status(app: tauri::AppHandle, core: Arc<Core>) {
    let mut updates = core.subscribe_scan();
    while updates.changed().await.is_ok() {
        let status = updates.borrow_and_update().clone();
        let _ = app.emit(SCAN_STATUS_EVENT, status);
        tokio::time::sleep(SCAN_EVENT_INTERVAL).await;
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "notflix_core=info,warn".into()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .register_asynchronous_uri_scheme_protocol(IMAGE_SCHEME, |ctx, request, responder| {
            let core = ctx.app_handle().state::<Arc<Core>>().inner().clone();
            let path = request.uri().path().to_string();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(image_response(&core, &path));
            });
        })
        .setup(|app| {
            let config = CoreConfig {
                // Same override as the CLI, for running against a scratch library.
                data_dir: match std::env::var_os("NOTFLIX_DATA_DIR") {
                    Some(dir) => dir.into(),
                    None => app.path().app_data_dir()?,
                },
                image_base_url: image_base_url(),
            };
            let core = tauri::async_runtime::block_on(Core::open(config))?;
            app.manage(core.clone());
            tauri::async_runtime::spawn(forward_scan_status(app.handle().clone(), core.clone()));
            tauri::async_runtime::spawn(core.run_auto_scan());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_library,
            commands::search_library,
            commands::search_web,
            commands::set_watchlist,
            commands::play,
            commands::start_scan,
            commands::get_scan_status,
            commands::get_settings,
            commands::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Notflix");
}
