//! Subtitle detection: sidecar files plus embedded tracks via ffprobe. If
//! ffprobe isn't installed, only sidecars are reported.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use serde::Deserialize;

use crate::library::SubtitleTrack;
use crate::platform::find_tool;

const PROBE_TIMEOUT: Duration = Duration::from_secs(30);

static FFPROBE: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    let tool = find_tool("ffprobe");
    if tool.is_none() {
        tracing::warn!("ffprobe not found; embedded subtitles won't be detected");
    }
    tool
});

fn language_name(code: &str) -> String {
    let lower = code.to_ascii_lowercase();
    let name = match lower.as_str() {
        "" | "und" => "und",
        "en" | "eng" | "english" => "English",
        "es" | "spa" | "spanish" => "Spanish",
        "fr" | "fre" | "fra" | "french" => "French",
        "de" | "ger" | "deu" | "german" => "German",
        "it" | "ita" | "italian" => "Italian",
        "pt" | "por" | "portuguese" => "Portuguese",
        "ru" | "rus" | "russian" => "Russian",
        "ar" | "ara" | "arabic" => "Arabic",
        "ja" | "jpn" | "japanese" => "Japanese",
        "ko" | "kor" | "korean" => "Korean",
        "zh" | "chi" | "zho" | "chinese" => "Chinese",
        "hi" | "hin" | "hindi" => "Hindi",
        "fa" | "per" | "fas" | "persian" | "farsi" => "Persian",
        "sdh" => "English [SDH]",
        _ => return titlecase(&lower),
    };
    name.to_string()
}

fn titlecase(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// The language is usually the last dotted part: "Movie.en.srt" or "Movie.Spanish.srt".
fn sidecar_language(sidecar: &Path) -> String {
    let code = sidecar
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|stem| stem.rsplit('.').next())
        .filter(|part| (2..=10).contains(&part.len()) && part.chars().all(char::is_alphabetic))
        .unwrap_or("und");
    let name = language_name(code);
    if known_language(&name) { name } else { "und".to_string() }
}

/// Keeps release-group names ("PSA") from being reported as languages.
fn known_language(name: &str) -> bool {
    matches!(
        name,
        "English" | "Spanish" | "French" | "German" | "Italian" | "Portuguese" | "Russian" | "Arabic"
            | "Japanese" | "Korean" | "Chinese" | "Hindi" | "Persian" | "English [SDH]"
    )
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ProbeOutput {
    streams: Vec<ProbeStream>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ProbeStream {
    codec_name: Option<String>,
    tags: ProbeTags,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ProbeTags {
    language: Option<String>,
}

fn tracks_from_probe(output: &[u8]) -> Vec<SubtitleTrack> {
    serde_json::from_slice::<ProbeOutput>(output)
        .unwrap_or_default()
        .streams
        .into_iter()
        .map(|stream| SubtitleTrack {
            source: "embedded".to_string(),
            lang: language_name(stream.tags.language.as_deref().unwrap_or("und")),
            format: stream.codec_name.unwrap_or_else(|| "unknown".to_string()),
            path: None,
        })
        .collect()
}

async fn probe_embedded(file: &Path) -> Vec<SubtitleTrack> {
    let Some(ffprobe) = FFPROBE.as_ref() else {
        return Vec::new();
    };
    let run = tokio::process::Command::new(ffprobe)
        .args(["-v", "quiet", "-print_format", "json", "-show_streams", "-select_streams", "s"])
        .arg(file)
        .kill_on_drop(true)
        .output();
    match tokio::time::timeout(PROBE_TIMEOUT, run).await {
        Ok(Ok(output)) => tracks_from_probe(&output.stdout),
        Ok(Err(err)) => {
            tracing::debug!(file = %file.display(), %err, "ffprobe failed");
            Vec::new()
        }
        Err(_) => {
            tracing::debug!(file = %file.display(), "ffprobe timed out");
            Vec::new()
        }
    }
}

pub(super) async fn subtitle_tracks(file: &Path, sidecars: &[PathBuf]) -> Vec<SubtitleTrack> {
    let mut tracks: Vec<SubtitleTrack> = sidecars
        .iter()
        .map(|sidecar| SubtitleTrack {
            source: "external".to_string(),
            lang: sidecar_language(sidecar),
            format: sidecar.extension().and_then(|e| e.to_str()).unwrap_or("srt").to_ascii_lowercase(),
            path: sidecar.to_str().map(str::to_string),
        })
        .collect();
    tracks.extend(probe_embedded(file).await);
    tracks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_sidecar_languages() {
        assert_eq!(sidecar_language(Path::new("Movie.en.srt")), "English");
        assert_eq!(sidecar_language(Path::new("Movie.Spanish.srt")), "Spanish");
        assert_eq!(sidecar_language(Path::new("Movie.fa.srt")), "Persian");
        assert_eq!(sidecar_language(Path::new("The.Imitation.Game.2014.720p.PSA.srt")), "und");
        assert_eq!(sidecar_language(Path::new("Movie_2014.srt")), "und");
    }

    #[test]
    fn reads_ffprobe_output() {
        let tracks = tracks_from_probe(
            br#"{"streams":[
                {"codec_name":"subrip","tags":{"language":"eng"}},
                {"codec_name":"ass"}
            ]}"#,
        );
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].lang, "English");
        assert_eq!(tracks[1].lang, "und");
        assert!(tracks_from_probe(b"not json").is_empty());
    }
}
