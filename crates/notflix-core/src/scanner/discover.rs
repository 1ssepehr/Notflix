//! Walks the configured folders. No network and no database.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chrono::{DateTime, Local};
use walkdir::WalkDir;

const VIDEO_EXTENSIONS: &[&str] = &["mkv", "mp4", "avi", "mov", "m4v", "ts", "wmv"];
const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "sub", "vtt", "ssa"];

#[derive(Clone, Debug)]
pub(super) struct VideoFile {
    pub path: PathBuf,
    pub path_text: String,
    pub file_name: String,
    /// First folder below the library root; a fallback title for shows.
    pub top_folder: Option<String>,
    pub size: i64,
    pub mtime: i64,
    /// Subtitle files next to the video whose names start with its name.
    pub sidecars: Vec<PathBuf>,
}

impl VideoFile {
    pub fn modified_date(&self) -> String {
        DateTime::from_timestamp(self.mtime, 0)
            .map(|d| d.with_timezone(&Local).format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string())
    }
}

#[derive(Debug, Default)]
pub(super) struct Discovery {
    pub files: Vec<VideoFile>,
    pub errors: Vec<String>,
    /// Roots read completely. Only these can be used to decide a file is gone:
    /// an unplugged drive must never look like a deleted library.
    pub complete_roots: Vec<String>,
}

/// macOS writes "._name" and ".fseventsd" onto non-native drives such as exFAT;
/// "._movie.mkv" would otherwise look like a video.
fn is_hidden(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('$')
}

fn extension_in(path: &Path, set: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| set.iter().any(|s| e.eq_ignore_ascii_case(s)))
}

/// Compares names ignoring separators: "Movie.2014.srt" belongs to "Movie_2014.mkv".
fn normalized(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '.' | '_' | ' ' | '-'))
        .flat_map(char::to_lowercase)
        .collect()
}

pub(super) fn discover(roots: &[String]) -> Discovery {
    let mut out = Discovery::default();
    let mut seen = HashSet::new();

    for root in roots {
        let root_path = Path::new(root);
        if !root_path.is_dir() {
            out.errors.push(format!("Folder not found: {root}. Is the drive connected?"));
            continue;
        }

        let mut complete = true;
        let mut videos = Vec::new();
        let mut subtitles: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
        let walker = WalkDir::new(root_path).into_iter().filter_entry(|entry| {
            entry.depth() == 0 || !entry.file_name().to_str().is_some_and(is_hidden)
        });
        for entry in walker {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    complete = false;
                    out.errors.push(format!("Couldn't read part of {root}: {err}"));
                    continue;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if extension_in(path, SUBTITLE_EXTENSIONS) {
                if let Some(parent) = path.parent() {
                    subtitles.entry(parent.to_path_buf()).or_default().push(path.to_path_buf());
                }
            } else if extension_in(path, VIDEO_EXTENSIONS) {
                match entry.metadata() {
                    Ok(meta) => videos.push((path.to_path_buf(), meta)),
                    Err(err) => {
                        complete = false;
                        out.errors.push(format!("Couldn't read {}: {err}", path.display()));
                    }
                }
            }
        }

        // An empty result is treated as unreliable too (for example a bare mount point).
        if complete && !videos.is_empty() {
            out.complete_roots.push(root.clone());
        }

        for (path, meta) in videos {
            if !seen.insert(path.clone()) {
                continue;
            }
            let Some(path_text) = path.to_str().map(str::to_string) else {
                out.errors.push(format!("Skipped a file with an unreadable name: {}", path.display()));
                continue;
            };
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            let stem = path.file_stem().and_then(|s| s.to_str()).map(normalized).unwrap_or_default();
            let sidecars = path
                .parent()
                .and_then(|parent| subtitles.get(parent))
                .map(|subs| {
                    subs.iter()
                        .filter(|sub| {
                            sub.file_stem()
                                .and_then(|s| s.to_str())
                                .is_some_and(|name| normalized(name).starts_with(&stem))
                        })
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            let relative = path.strip_prefix(root_path).ok();
            let top_folder = relative.filter(|r| r.components().count() > 1).and_then(|r| {
                r.components().next().and_then(|c| c.as_os_str().to_str()).map(str::to_string)
            });
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            out.files.push(VideoFile {
                path,
                path_text,
                file_name,
                top_folder,
                size: meta.len() as i64,
                mtime,
                sidecars,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn finds_videos_and_skips_macos_junk() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        touch(&root.join("Movie_2014_1080p.mkv"));
        touch(&root.join("Movie.2014.1080p.en.srt"));
        touch(&root.join("._Movie_2014_1080p.mkv"));
        touch(&root.join(".fseventsd/ghost.mkv"));
        touch(&root.join("$RECYCLE.BIN/deleted.mkv"));
        touch(&root.join("Show (2020)/S1/Show_S01E01.MP4"));
        touch(&root.join("notes.txt"));

        let found = discover(&[root.to_str().unwrap().to_string()]);
        let mut names: Vec<_> = found.files.iter().map(|f| f.file_name.as_str()).collect();
        names.sort();
        assert_eq!(names, vec!["Movie_2014_1080p.mkv", "Show_S01E01.MP4"]);
        assert_eq!(found.complete_roots.len(), 1);

        let movie = found.files.iter().find(|f| f.file_name.starts_with("Movie")).unwrap();
        assert_eq!(movie.sidecars.len(), 1, "separators are ignored when matching subtitles");
        assert_eq!(movie.top_folder, None);
        let episode = found.files.iter().find(|f| f.file_name.starts_with("Show")).unwrap();
        assert_eq!(episode.top_folder.as_deref(), Some("Show (2020)"));
    }

    #[test]
    fn missing_or_empty_roots_are_never_complete() {
        let dir = tempfile::tempdir().unwrap();
        let empty = dir.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        let found = discover(&[
            "/Volumes/Not Plugged In/Movies".to_string(),
            empty.to_str().unwrap().to_string(),
        ]);
        assert!(found.complete_roots.is_empty());
        assert_eq!(found.errors.len(), 1);
        assert!(found.errors[0].contains("Is the drive connected?"));
    }
}
