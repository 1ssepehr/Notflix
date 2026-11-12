//! User settings, stored as JSON in the app data directory. Unknown fields are
//! ignored and missing ones take defaults, so settings files survive upgrades.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::Result;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub tmdb_api_key: String,
    pub omdb_api_key: String,
    pub movie_dirs: Vec<String>,
    pub tv_dirs: Vec<String>,
    /// Application name ("IINA") or a path to an executable.
    pub media_player: String,
    /// Hours between automatic scans. 0 disables them.
    pub auto_scan_interval_hours: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tmdb_api_key: String::new(),
            omdb_api_key: String::new(),
            movie_dirs: Vec::new(),
            tv_dirs: Vec::new(),
            media_player: crate::platform::DEFAULT_PLAYER.to_string(),
            auto_scan_interval_hours: 0,
        }
    }
}

pub struct SettingsStore {
    path: PathBuf,
    current: RwLock<Settings>,
}

impl SettingsStore {
    pub fn load(path: PathBuf) -> Result<Self> {
        let current = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(err) => return Err(err.into()),
        };
        Ok(Self { path, current: RwLock::new(current) })
    }

    pub fn get(&self) -> Settings {
        self.current.read().expect("settings lock poisoned").clone()
    }

    pub fn set(&self, settings: Settings) -> Result<()> {
        write_private(&self.path, &serde_json::to_vec_pretty(&settings)?)?;
        *self.current.write().expect("settings lock poisoned") = settings;
        Ok(())
    }
}

/// Writes atomically, readable only by the current user (the file holds API keys).
fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_unknown_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");

        let store = SettingsStore::load(path.clone()).unwrap();
        assert_eq!(store.get(), Settings::default());

        let mut next = store.get();
        next.movie_dirs = vec!["/Volumes/Sep's Disk/Movies".into()];
        store.set(next.clone()).unwrap();
        assert_eq!(SettingsStore::load(path.clone()).unwrap().get(), next);

        std::fs::write(&path, r#"{"mediaPlayer":"VLC","someFutureField":1}"#).unwrap();
        let loaded = SettingsStore::load(path).unwrap().get();
        assert_eq!(loaded.media_player, "VLC");
        assert!(loaded.movie_dirs.is_empty());
    }
}
