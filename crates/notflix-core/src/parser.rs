//! Turns a release filename into a title, year, episode position and technical
//! details. Pure and synchronous; see the tests for the naming styles it covers.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedName {
    pub title: String,
    pub year: Option<i32>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub quality: Option<String>,
    pub codec: Option<String>,
    pub source: Option<String>,
    pub hdr: Option<String>,
    pub bit_depth: Option<i32>,
    pub audio_channels: Option<String>,
    pub is_3d: bool,
    pub edition: Option<String>,
    pub container: Option<String>,
}

impl ParsedName {
    pub fn is_episode(&self) -> bool {
        self.season.is_some() && self.episode.is_some()
    }
}

/// Orders qualities for choosing a movie's primary version.
pub fn quality_rank(quality: Option<&str>) -> u8 {
    match quality {
        Some("4K") => 5,
        Some("1080p") => 4,
        Some("720p") => 3,
        Some("576p") => 2,
        Some("480p") => 1,
        _ => 0,
    }
}

static WEBSITE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[(\[]?\bwww\.[^\s)\]]+[)\]]?").unwrap());
static CHANNEL_DOT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(^|[\s._-])([257])\.([01])(ch)?($|[\s._-])").unwrap());
static CODEC_DOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(^|[\s._-])h\.(26[45])").unwrap());
static SEASON_EPISODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^s(\d{1,2})[-._]?e(\d{1,3})(?:-?e?\d{1,3})*$").unwrap());
static ALT_EPISODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,2})x(\d{2,3})$").unwrap());
static RESOLUTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(\d{3,4})[pi]$").unwrap());
static CHANNELS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:([257]\.[01])(?:ch)?|([268])ch)$").unwrap());
static BIT_DEPTH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(8|10|12)-?bit$").unwrap());

/// Placeholder that keeps "5.1" whole while dots are treated as separators.
const KEPT_DOT: char = '\u{1}';

#[derive(Clone, Debug, PartialEq)]
enum Tag {
    Resolution(String),
    FourK,
    Codec(&'static str),
    Source(&'static str),
    Hdr(&'static str),
    BitDepth(i32),
    Channels(String),
    Edition(&'static str),
    ThreeD,
}

impl Tag {
    /// Editions can appear before the year ("Movie_EXTENDED_2009_1080p"), and
    /// words like "Extended" can be part of a title, so they don't end one.
    fn ends_title(&self) -> bool {
        !matches!(self, Tag::Edition(_))
    }
}

fn classify_word(word: &str) -> Option<Tag> {
    if let Some(caps) = RESOLUTION.captures(word) {
        let quality = match &caps[1] {
            "2160" => "4K".to_string(),
            "1080" | "720" | "576" | "480" => format!("{}p", &caps[1]),
            _ => return None,
        };
        return Some(Tag::Resolution(quality));
    }
    if let Some(caps) = BIT_DEPTH.captures(word) {
        return caps[1].parse().ok().map(Tag::BitDepth);
    }
    if let Some(caps) = CHANNELS.captures(word) {
        let channels = match caps.get(1) {
            Some(explicit) => explicit.as_str().to_string(),
            None => match &caps[2] {
                "2" => "2.0",
                "6" => "5.1",
                _ => "7.1",
            }
            .to_string(),
        };
        return Some(Tag::Channels(channels));
    }
    Some(match word.to_ascii_lowercase().as_str() {
        "4k" | "uhd" => Tag::FourK,
        "x265" | "h265" | "hevc" => Tag::Codec("HEVC"),
        "x264" | "h264" | "avc" => Tag::Codec("H.264"),
        "av1" => Tag::Codec("AV1"),
        "vp9" => Tag::Codec("VP9"),
        "xvid" | "divx" => Tag::Codec("XviD"),
        "bluray" | "blu-ray" | "brrip" | "bdrip" | "bdremux" | "remux" => Tag::Source("BluRay"),
        "web-dl" | "webdl" => Tag::Source("WEB-DL"),
        "webrip" | "web-rip" => Tag::Source("WEBRip"),
        "hdtv" | "hdrip" => Tag::Source("HDTV"),
        "dvdrip" | "dvd" | "dvdscr" => Tag::Source("DVD"),
        "hdr" => Tag::Hdr("HDR"),
        "hdr10" => Tag::Hdr("HDR10"),
        "hdr10+" | "hdr10plus" => Tag::Hdr("HDR10+"),
        "dv" | "dovi" => Tag::Hdr("Dolby Vision"),
        "extended" => Tag::Edition("Extended"),
        "unrated" => Tag::Edition("Unrated"),
        "uncut" => Tag::Edition("Uncut"),
        "remastered" => Tag::Edition("Remastered"),
        "theatrical" => Tag::Edition("Theatrical"),
        "imax" => Tag::Edition("IMAX"),
        "criterion" => Tag::Edition("Criterion"),
        "3d" => Tag::ThreeD,
        _ => return None,
    })
}

/// Classifies a token as written, then each hyphen-separated part ("x265-PSA").
fn classify(token: &str) -> Option<Tag> {
    classify_word(token).or_else(|| token.split('-').find_map(classify_word))
}

fn year_of(token: &str) -> Option<i32> {
    let year: i32 = token.parse().ok()?;
    (token.len() == 4 && (1900..=2099).contains(&year)).then_some(year)
}

fn episode_position(token: &str) -> Option<(i32, i32)> {
    let caps = SEASON_EPISODE.captures(token).or_else(|| ALT_EPISODE.captures(token))?;
    Some((caps[1].parse().ok()?, caps[2].parse().ok()?))
}

fn tokenize(stem: &str) -> Vec<String> {
    let cleaned = WEBSITE.replace_all(stem, " ");
    let cleaned = CODEC_DOT.replace_all(&cleaned, "${1}h$2");
    let cleaned = CHANNEL_DOT.replace_all(&cleaned, format!("${{1}}${{2}}{KEPT_DOT}${{3}}${{4}}${{5}}").as_str());
    cleaned
        .split(|c: char| c == '.' || c == '_' || c.is_whitespace())
        .map(|t| t.trim_matches(|c: char| "()[]{},-".contains(c)).replace(KEPT_DOT, "."))
        .filter(|t| !t.is_empty())
        .collect()
}

pub fn parse_filename(file_name: &str) -> ParsedName {
    let path = Path::new(file_name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(file_name);
    let tokens = tokenize(stem);

    let mut parsed = ParsedName {
        container: path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase),
        ..Default::default()
    };

    let marker = tokens.iter().enumerate().find_map(|(i, t)| episode_position(t).map(|p| (i, p)));
    let title_tokens: &[String] = match marker {
        Some((index, (season, episode))) => {
            parsed.season = Some(season);
            parsed.episode = Some(episode);
            let mut end = index;
            if end > 1 {
                if let Some(year) = year_of(&tokens[end - 1]) {
                    parsed.year = Some(year);
                    end -= 1;
                }
            }
            &tokens[..end]
        }
        None => {
            // The title may contain numbers ("1917_2019", "2001_A_Space_Odyssey_1968"),
            // so the year is the last one before the technical tags, never the first token.
            let tags_start = tokens
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, t)| classify(t).is_some_and(|tag| tag.ends_title()))
                .map_or(tokens.len(), |(i, _)| i);
            let year_at = (1..tags_start).rev().find(|&i| year_of(&tokens[i]).is_some());
            match year_at {
                Some(i) => {
                    parsed.year = year_of(&tokens[i]);
                    &tokens[..i]
                }
                None => {
                    // Without a year, a trailing edition word isn't part of the title.
                    let mut end = tags_start;
                    while end > 1 && classify(&tokens[end - 1]).is_some() {
                        end -= 1;
                    }
                    &tokens[..end]
                }
            }
        }
    };
    parsed.title = title_tokens.join(" ");

    let mut four_k = false;
    let mut editions: Vec<&str> = Vec::new();
    for token in &tokens[title_tokens.len()..] {
        match classify(token) {
            Some(Tag::Resolution(q)) => parsed.quality = Some(q),
            Some(Tag::FourK) => four_k = true,
            Some(Tag::Codec(c)) => parsed.codec = parsed.codec.or(Some(c.to_string())),
            Some(Tag::Source(s)) => parsed.source = parsed.source.or(Some(s.to_string())),
            Some(Tag::Hdr(h)) => parsed.hdr = parsed.hdr.or(Some(h.to_string())),
            Some(Tag::BitDepth(b)) => parsed.bit_depth = Some(b),
            Some(Tag::Channels(c)) => parsed.audio_channels = Some(c),
            Some(Tag::Edition(e)) if !editions.contains(&e) => editions.push(e),
            Some(Tag::ThreeD) => parsed.is_3d = true,
            _ => {}
        }
    }
    // "2005_4K_REMASTERED_1080p" is a 1080p file: an explicit resolution wins.
    if parsed.quality.is_none() && four_k {
        parsed.quality = Some("4K".to_string());
    }
    if !editions.is_empty() {
        parsed.edition = Some(editions.join(" + "));
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie(name: &str, title: &str, year: i32) -> ParsedName {
        let parsed = parse_filename(name);
        assert_eq!(parsed.title, title, "title of {name}");
        assert_eq!(parsed.year, Some(year), "year of {name}");
        assert!(!parsed.is_episode(), "{name} is not an episode");
        parsed
    }

    fn episode(name: &str, title: &str, season: i32, number: i32) -> ParsedName {
        let parsed = parse_filename(name);
        assert_eq!(parsed.title, title, "title of {name}");
        assert_eq!((parsed.season, parsed.episode), (Some(season), Some(number)), "{name}");
        parsed
    }

    #[test]
    fn titles_with_numbers_keep_them() {
        movie("1917_2019_1080p_x265_WEB-DL_6CH_PSA.mkv", "1917", 2019);
        movie("12_Angry_Men_1957_720p_Ganool.mkv", "12 Angry Men", 1957);
        movie("2001_A_Space_Odyssey_1968_1080p_BluRay_RARBG.mp4", "2001 A Space Odyssey", 1968);
        movie("Blade_Runner_2049_2017_1080p_BrRip.mkv", "Blade Runner 2049", 2017);
        movie(
            "Harry_Potter_and_the_Deathly_Hallows_Part_1_2010_720p_BrRip_x265_30nama_30NAMA.mkv",
            "Harry Potter and the Deathly Hallows Part 1",
            2010,
        );
    }

    #[test]
    fn episode_words_in_movie_titles_are_not_episodes() {
        movie(
            "Star_Wars_Episode_VIII_The_Last_Jedi_2017_1080p_BrRip_YIFY.mkv",
            "Star Wars Episode VIII The Last Jedi",
            2017,
        );
    }

    #[test]
    fn reads_technical_details() {
        let p = movie(
            "How_to_Train_Your_Dragon_2010_10bit_1080p_x265_BluRay_AAC_5.1_Tigole_30NAMA.mkv",
            "How to Train Your Dragon",
            2010,
        );
        assert_eq!(p.quality.as_deref(), Some("1080p"));
        assert_eq!(p.codec.as_deref(), Some("HEVC"));
        assert_eq!(p.source.as_deref(), Some("BluRay"));
        assert_eq!(p.bit_depth, Some(10));
        assert_eq!(p.audio_channels.as_deref(), Some("5.1"));
        assert_eq!(p.container.as_deref(), Some("mkv"));

        let p = movie("1917_2019_1080p_x265_WEB-DL_6CH_PSA.mkv", "1917", 2019);
        assert_eq!(p.source.as_deref(), Some("WEB-DL"));
        assert_eq!(p.audio_channels.as_deref(), Some("5.1"));
    }

    #[test]
    fn explicit_resolution_beats_4k_marketing() {
        let p = movie(
            "Batman_Begins_2005_4K_REMASTERED_10bit_1080p_x265_BrRip_MkvCage_30NAMA.mkv",
            "Batman Begins",
            2005,
        );
        assert_eq!(p.quality.as_deref(), Some("1080p"));
        assert_eq!(p.edition.as_deref(), Some("Remastered"));
    }

    #[test]
    fn editions() {
        let p = movie(
            "Angels_and_Demons_2009_EXTENDED_1080p_BrRip_x265_30nama.mkv",
            "Angels and Demons",
            2009,
        );
        assert_eq!(p.edition.as_deref(), Some("Extended"));
        let p = movie("The_Dark_Knight_2008_IMAX_1080p_BluRay_AC3_AdiT_30NAMA.mkv", "The Dark Knight", 2008);
        assert_eq!(p.edition.as_deref(), Some("IMAX"));
    }

    #[test]
    fn episodes_in_every_separator_style() {
        episode("Breaking_Bad_S05E16_x265_720p_BluRay_30nama_30NAMA.mkv", "Breaking Bad", 5, 16);
        episode("Friends S01E01 720p BluRay x264.mkv", "Friends", 1, 1);
        episode(
            "Rick.and.Morty.S01E01.720p.BluRay.x265.HEVC-DLHA (www.Downloadha.com).mkv",
            "Rick and Morty",
            1,
            1,
        );
    }

    #[test]
    fn multi_episode_files_use_the_first_number() {
        let p = episode("Friends S10E17-E18 720p BluRay x264.mkv", "Friends", 10, 17);
        assert_eq!(p.codec.as_deref(), Some("H.264"));
    }

    #[test]
    fn show_year_before_the_marker_is_captured() {
        let p = episode("The.Office.2005.S02E03.1080p.mkv", "The Office", 2, 3);
        assert_eq!(p.year, Some(2005));
    }

    #[test]
    fn no_year() {
        let p = parse_filename("Some_Home_Video_1080p.mkv");
        assert_eq!(p.title, "Some Home Video");
        assert_eq!(p.year, None);
        assert_eq!(parse_filename("plain_title.mp4").title, "plain title");
    }

    #[test]
    fn apostrophes_survive() {
        movie(
            "It's_A_Beautiful_Day_In_The_Neighborhood_2019_720p_x265_PSA.mkv",
            "It's A Beautiful Day In The Neighborhood",
            2019,
        );
    }

    #[test]
    fn dotted_title_numbers_are_not_channels() {
        movie("Apollo.13.1995.1080p.mkv", "Apollo 13", 1995);
    }

    #[test]
    fn ranks_quality() {
        assert!(quality_rank(Some("4K")) > quality_rank(Some("1080p")));
        assert!(quality_rank(Some("720p")) > quality_rank(None));
    }
}
