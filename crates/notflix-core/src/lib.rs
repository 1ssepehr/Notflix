//! The Notflix application core. It has no UI dependency: the Tauri app and the
//! CLI are both thin clients of [`Core`], so every feature can be tested headless.
//!
//! Layout: `model` is the UI data contract; `library` reads it from the database;
//! `scanner` writes it; `metadata` and `platform` isolate the outside world.

mod db;
mod error;
mod images;
mod library;
pub mod metadata;
pub mod model;
pub mod parser;
pub mod platform;
mod scanner;
mod settings;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use sqlx::SqlitePool;
use tokio::sync::watch;

pub use error::{Error, Result};
pub use settings::Settings;

use images::ImageCache;
use metadata::{MetadataProvider, Omdb, Providers, RatingsProvider, Tmdb};
use model::{Library, MediaItem, PlayRequest, ScanStatus, WebResult};
use scanner::{ScanContext, ScanTracker};
use settings::SettingsStore;

pub struct CoreConfig {
    /// Holds the database, settings file and image cache.
    pub data_dir: PathBuf,
    /// Prefix for image URLs handed to the UI. The Tauri app serves this prefix
    /// through a custom protocol backed by [`Core::image_path`].
    pub image_base_url: String,
}

pub struct Core {
    pool: SqlitePool,
    settings: SettingsStore,
    images: ImageCache,
    image_base_url: String,
    scan: ScanTracker,
    /// Test seam: when set, used instead of providers built from settings.
    provider_override: Option<Providers>,
}

impl Core {
    pub async fn open(config: CoreConfig) -> Result<Arc<Self>> {
        Self::open_inner(config, None).await
    }

    /// Opens with fixed providers instead of live services.
    pub async fn open_with_providers(config: CoreConfig, providers: Providers) -> Result<Arc<Self>> {
        Self::open_inner(config, Some(providers)).await
    }

    async fn open_inner(config: CoreConfig, provider_override: Option<Providers>) -> Result<Arc<Self>> {
        std::fs::create_dir_all(&config.data_dir)?;
        let images_dir = config.data_dir.join("cache").join("images");
        std::fs::create_dir_all(&images_dir)?;
        Ok(Arc::new(Self {
            pool: db::open(&config.data_dir.join("notflix.db")).await?,
            settings: SettingsStore::load(config.data_dir.join("settings.json"))?,
            images: ImageCache::new(images_dir),
            image_base_url: config.image_base_url,
            scan: ScanTracker::default(),
            provider_override,
        }))
    }

    fn providers(&self, settings: &Settings) -> Result<Option<Providers>> {
        if let Some(providers) = &self.provider_override {
            return Ok(Some(providers.clone()));
        }
        if settings.tmdb_api_key.trim().is_empty() {
            return Ok(None);
        }
        let metadata: Arc<dyn MetadataProvider> = Arc::new(Tmdb::new(settings.tmdb_api_key.trim().to_string())?);
        let ratings: Option<Arc<dyn RatingsProvider>> = if settings.omdb_api_key.trim().is_empty() {
            None
        } else {
            Some(Arc::new(Omdb::new(settings.omdb_api_key.trim().to_string())?))
        };
        Ok(Some(Providers { metadata, ratings }))
    }

    pub async fn library(&self) -> Result<Library> {
        library::load(&self.pool, &self.image_base_url).await
    }

    pub async fn search_library(&self, query: &str) -> Result<Vec<MediaItem>> {
        library::search(&self.pool, &self.image_base_url, query).await
    }

    /// TMDB results that aren't in the library. Empty without an API key.
    pub async fn search_web(&self, query: &str) -> Result<Vec<WebResult>> {
        let settings = self.settings.get();
        let Some(providers) = self.providers(&settings)? else {
            return Ok(Vec::new());
        };
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let owned: HashSet<String> = library::library_ids(&self.pool)
            .await?
            .into_iter()
            .map(|(kind, id)| format!("w-{}-{id}", kind.as_str()))
            .collect();
        let results = providers.metadata.search(query).await?;
        Ok(results.into_iter().filter(|r| !owned.contains(&r.id)).collect())
    }

    pub async fn set_watchlist(&self, slug: &str, on_watchlist: bool) -> Result<()> {
        library::set_watchlist(&self.pool, slug, on_watchlist).await
    }

    pub async fn play(&self, slug: &str, request: PlayRequest) -> Result<()> {
        let path = library::resolve_play_path(&self.pool, slug, request).await?;
        if !path.exists() {
            return Err(Error::FileUnavailable(format!(
                "Can't reach {}. Is the drive connected?",
                path.display()
            )));
        }
        platform::open_in_player(&self.settings.get().media_player, &path).await
    }

    /// Starts a background scan and returns immediately. Does nothing if one is
    /// running. Must be called from within a Tokio runtime.
    pub fn start_scan(self: &Arc<Self>) -> Result<()> {
        let settings = self.settings.get();
        let providers = self.providers(&settings)?.ok_or_else(|| {
            Error::NotConfigured("Add a TMDB API key in Settings before scanning.".into())
        })?;
        if settings.movie_dirs.is_empty() && settings.tv_dirs.is_empty() {
            return Err(Error::NotConfigured("Add a media folder in Settings before scanning.".into()));
        }
        if !self.scan.try_begin() {
            return Ok(());
        }
        let context = ScanContext {
            pool: self.pool.clone(),
            images: self.images.clone(),
            providers,
            tracker: self.scan.clone(),
            settings,
        };
        tokio::spawn(async move {
            let outcome = scanner::run(&context).await;
            context.tracker.finish(outcome.err().map(|err| err.to_string()));
        });
        Ok(())
    }

    pub fn scan_status(&self) -> ScanStatus {
        self.scan.current()
    }

    pub fn subscribe_scan(&self) -> watch::Receiver<ScanStatus> {
        self.scan.subscribe()
    }

    /// Runs forever, starting scans at the configured interval. The interval is
    /// re-read each minute, so changing the setting takes effect without a restart.
    pub async fn run_auto_scan(self: Arc<Self>) {
        let mut waited_minutes: u64 = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            waited_minutes += 1;
            let hours = u64::from(self.settings.get().auto_scan_interval_hours);
            if hours > 0 && waited_minutes >= hours * 60 {
                waited_minutes = 0;
                if let Err(err) = self.start_scan() {
                    tracing::warn!(%err, "automatic scan skipped");
                }
            }
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.get()
    }

    pub fn update_settings(&self, settings: Settings) -> Result<()> {
        self.settings.set(settings)
    }

    /// The file behind an image URL, or None if the path is invalid.
    pub fn image_path(&self, relative: &str) -> Option<PathBuf> {
        self.images.resolve(relative)
    }
}
