//! Everything operating-system specific lives here. Porting to another OS means
//! filling in the `cfg` branches in this file and nothing else in the core.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

#[cfg(target_os = "macos")]
pub const DEFAULT_PLAYER: &str = "IINA";
#[cfg(not(target_os = "macos"))]
pub const DEFAULT_PLAYER: &str = "mpv";

/// Directories a GUI app should search on top of its PATH. An app launched from
/// Finder does not inherit the shell PATH, so Homebrew tools would not be found.
#[cfg(target_os = "macos")]
const EXTRA_TOOL_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin"];
#[cfg(not(target_os = "macos"))]
const EXTRA_TOOL_DIRS: &[&str] = &[];

pub fn find_tool(name: &str) -> Option<PathBuf> {
    let path_dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    path_dirs
        .into_iter()
        .chain(EXTRA_TOOL_DIRS.iter().map(PathBuf::from))
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Opens `file` in the configured player and returns once the launch succeeded.
pub async fn open_in_player(player: &str, file: &Path) -> Result<()> {
    let is_path = player.contains('/') || player.contains('\\');
    if is_path && !player.ends_with(".app") {
        return spawn_executable(Path::new(player), file);
    }
    open_named_player(player, file).await
}

#[cfg(target_os = "macos")]
async fn open_named_player(player: &str, file: &Path) -> Result<()> {
    // Launch Services handles a running instance, app bundles and sandboxing.
    let output = tokio::process::Command::new("/usr/bin/open")
        .arg("-a")
        .arg(player)
        .arg(file)
        .output()
        .await?;
    if output.status.success() {
        Ok(())
    } else {
        Err(Error::Player(format!(
            "Couldn't open {player}. Check that it's installed, or change the player in Settings."
        )))
    }
}

#[cfg(not(target_os = "macos"))]
async fn open_named_player(player: &str, file: &Path) -> Result<()> {
    let executable = find_tool(player).ok_or_else(|| {
        Error::Player(format!("Player '{player}' not found. Change the player in Settings."))
    })?;
    spawn_executable(&executable, file)
}

fn spawn_executable(executable: &Path, file: &Path) -> Result<()> {
    std::process::Command::new(executable)
        .arg(file)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|err| Error::Player(format!("Couldn't start {}: {err}", executable.display())))
}
