use std::collections::HashMap;
use std::time::Duration;
use anyhow::Error;
use regex::Regex;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use onetagger_tagger::{AutotaggerSource, AudioFileInfo, TaggerConfig, Track, Lyrics, LyricsLine, AutotaggerSourceBuilder, PlatformInfo, PlatformCustomOptions, supported_tags, TrackMatch, MatchingUtils, SupportedTag};

/// Identify this client to LRCLIB (required for higher rate limit)
const USER_AGENT: &str = "OneTagger/1.0 (https://github.com/shido275/xtagger)";

/// LRCLIB API client
#[derive(Debug, Clone)]
pub struct Lrclib {
    client: Client,
}

impl Lrclib {
    /// Create new instance
    pub fn new() -> Lrclib {
        let mut header_map = HeaderMap::new();
        header_map.insert("User-Agent", HeaderValue::from_static(USER_AGENT));
        Lrclib {
            client: Client::builder()
                .default_headers(header_map)
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap(),
        }
    }

    /// Search lyrics records. Returns empty on 404.
    pub fn search(&self, title: &str, artist: &str) -> Result<Vec<LrclibRecord>, Error> {
        let mut query: Vec<(&str, &str)> = vec![("track_name", title)];
        if !artist.trim().is_empty() {
            query.push(("artist_name", artist.trim()));
        }

        // Be polite to the public API
        std::thread::sleep(Duration::from_millis(250));
        debug!("LRCLIB search: {:?}", query);
        let mut response = self.client
            .get("https://lrclib.net/api/search")
            .query(&query)
            .send()?;

        // Rate limited, wait and retry once
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            let wait = response.headers().get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(5)
                .min(30);
            warn!("LRCLIB rate limit hit, waiting for {wait}s...");
            std::thread::sleep(Duration::from_secs(wait));
            response = self.client
                .get("https://lrclib.net/api/search")
                .query(&query)
                .send()?;
        }

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(vec![]);
        }
        if !response.status().is_success() {
            return Err(anyhow!("LRCLIB API error: {}", response.status()));
        }
        Ok(response.json()?)
    }
}

/// LRCLIB lyrics record
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LrclibRecord {
    pub id: u64,
    pub name: Option<String>,
    pub track_name: Option<String>,
    pub artist_name: Option<String>,
    pub album_name: Option<String>,
    pub duration: Option<f64>,
    #[serde(default)]
    pub instrumental: bool,
    pub plain_lyrics: Option<String>,
    pub synced_lyrics: Option<String>,
}

impl LrclibRecord {
    /// Title of the track
    pub fn title(&self) -> String {
        self.track_name.clone().or(self.name.clone()).unwrap_or_default()
    }

    /// Split artist string into artists
    pub fn artists(&self) -> Vec<String> {
        let input = self.artist_name.as_deref().unwrap_or("");
        let mut out: Vec<String> = vec![];
        for part in input.split(" / ") {
            let part = part.trim();
            if !part.is_empty() && !out.iter().any(|a: &String| a.eq_ignore_ascii_case(part)) {
                out.push(part.to_string());
            }
        }
        if out.is_empty() && !input.trim().is_empty() {
            out.push(input.trim().to_string());
        }
        out
    }

    /// Has synced lyrics
    pub fn has_synced(&self) -> bool {
        self.synced_lyrics.as_ref().map(|l| !l.trim().is_empty()).unwrap_or(false)
    }

    /// Has plain lyrics
    pub fn has_plain(&self) -> bool {
        self.plain_lyrics.as_ref().map(|l| !l.trim().is_empty()).unwrap_or(false)
    }
}

/// Parse timestamp from LRC parts
fn parse_lrc_timestamp(minutes: &str, seconds: &str, fraction: Option<&str>) -> Option<Duration> {
    let minutes: u64 = minutes.parse().ok()?;
    let seconds: f64 = seconds.parse().ok()?;
    let millis = match fraction {
        Some(f) => {
            let digits: String = f.chars().take(3).collect();
            let value: u64 = digits.parse().ok()?;
            match digits.len() {
                1 => value * 100,
                2 => value * 10,
                _ => value,
            }
        }
        None => 0,
    };
    Some(Duration::from_secs(minutes * 60) + Duration::from_secs_f64(seconds) + Duration::from_millis(millis))
}

/// Parse LRC formatted synced lyrics into Lyrics
pub fn parse_lrc(input: &str) -> Lyrics {
    let ts_re = Regex::new(r"\[(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?\]").unwrap();
    let word_re = Regex::new(r"<\d{1,3}:\d{1,2}(?:[.:]\d{1,3})?>").unwrap();
    let mut lines: Vec<LyricsLine> = vec![];

    for raw in input.lines() {
        let mut rest = raw.trim();
        let mut timestamps: Vec<Duration> = vec![];
        // Read one or more timestamps from the start of the line
        loop {
            let caps = match ts_re.captures(rest) {
                Some(c) if c.get(0).unwrap().start() == 0 => c,
                _ => break,
            };
            let full = caps.get(0).unwrap();
            if let Some(ts) = parse_lrc_timestamp(&caps[1], &caps[2], caps.get(3).map(|m| m.as_str())) {
                timestamps.push(ts);
            }
            rest = &rest[full.end()..];
        }
        // Skip metadata lines and empty lines
        if timestamps.is_empty() {
            continue;
        }
        let text = word_re.replace_all(rest.trim(), "").trim().to_string();
        if text.is_empty() {
            continue;
        }
        for ts in timestamps {
            lines.push(LyricsLine {
                text: text.clone(),
                start: Some(ts),
                end: None,
                parts: vec![],
            });
        }
    }

    lines.sort_by_key(|l| l.start);
    Lyrics {
        paragraphs: vec![lines],
        language: "und".to_string(),
    }
}

/// Parse plain unsynced lyrics into Lyrics
pub fn parse_plain(input: &str) -> Lyrics {
    let paragraphs = input
        .replace("\r\n", "\n")
        .split("\n\n")
        .map(|p| {
            p.lines()
                .map(|l| LyricsLine {
                    text: l.trim_end().to_string(),
                    start: None,
                    end: None,
                    parts: vec![],
                })
                .filter(|l| !l.text.trim().is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>();
    Lyrics {
        paragraphs,
        language: "und".to_string(),
    }
}

/// Build Lyrics from record, prefers synced lyrics
fn build_lyrics(record: &LrclibRecord) -> Option<Lyrics> {
    if record.instrumental {
        return None;
    }
    if let Some(synced) = record.synced_lyrics.as_ref() {
        if !synced.trim().is_empty() {
            let lyrics = parse_lrc(synced);
            if lyrics.iter_lines().next().is_some() {
                return Some(lyrics);
            }
        }
    }
    if let Some(plain) = record.plain_lyrics.as_ref() {
        if !plain.trim().is_empty() {
            let lyrics = parse_plain(plain);
            if lyrics.iter_lines().next().is_some() {
                return Some(lyrics);
            }
        }
    }
    None
}

impl AutotaggerSource for Lrclib {
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        if !config.any_tag_enabled(&supported_tags!(UnsyncedLyrics, SyncedLyrics)) {
            return Ok(vec![]);
        }
        let _ = info.artist()?;
        let title = info.title()?;
        let artist = info.artists.first().cloned().unwrap_or_default();

        // Search with artist first, then fall back to title only
        let mut records = self.search(title, &artist)?;
        if records.is_empty() {
            records = self.search(title, "")?;
        }

        let synced_only = config.tag_enabled(SupportedTag::SyncedLyrics) && !config.tag_enabled(SupportedTag::UnsyncedLyrics);
        // Deduplicate records by title + artist, prefer records with synced lyrics
        let lyrics_score = |r: &LrclibRecord| (r.has_synced() as u8) * 2 + (r.has_plain() as u8);
        let mut unique: HashMap<(String, String), LrclibRecord> = HashMap::new();
        for record in records {
            let title = record.title().trim().to_lowercase();
            if title.is_empty() {
                continue;
            }
            let key = (title, record.artist_name.clone().unwrap_or_default().trim().to_lowercase());
            match unique.get(&key) {
                Some(existing) if lyrics_score(existing) >= lyrics_score(&record) => continue,
                _ => { unique.insert(key, record); }
            }
        }
        let mut records: Vec<LrclibRecord> = unique.into_values().collect();
        records.sort_by(|a, b| lyrics_score(b).cmp(&lyrics_score(a)).then(a.title().to_lowercase().cmp(&b.title().to_lowercase())));

        let mut tracks: Vec<Track> = vec![];
        let mut records_by_id: HashMap<String, LrclibRecord> = HashMap::new();
        for record in records {
            // Skip empty and instrumental tracks
            if record.title().trim().is_empty() || record.instrumental {
                continue;
            }
            if synced_only && !record.has_synced() {
                continue;
            }
            if !record.has_synced() && !record.has_plain() {
                continue;
            }
            let artists = record.artists();
            if artists.is_empty() {
                continue;
            }
            let duration = record.duration.unwrap_or(0.0);
            let duration = if duration.is_finite() && duration > 0.0 {
                Duration::from_secs_f64(duration)
            } else {
                Duration::ZERO
            };
            let track = Track {
                platform: "lrclib".to_string(),
                title: record.title(),
                artists,
                album: record.album_name.clone(),
                duration,
                track_id: Some(record.id.to_string()),
                ..Default::default()
            };
            records_by_id.insert(record.id.to_string(), record);
            tracks.push(track);
        }

        let mut matches = MatchingUtils::match_track(info, &tracks, config, true);
        for track_match in matches.iter_mut() {
            let id = track_match.track.track_id.clone().unwrap_or_default();
            if let Some(record) = records_by_id.get(&id) {
                track_match.track.lyrics = build_lyrics(record);
            }
        }
        matches.retain(|m| m.track.lyrics.is_some());
        // Deduplicate by clean title + artists, prefer synced lyrics
        matches.sort_by(|a, b| {
            let sa = a.track.lyrics.as_ref().map(|l| l.synced() as u8).unwrap_or(0);
            let sb = b.track.lyrics.as_ref().map(|l| l.synced() as u8).unwrap_or(0);
            sb.cmp(&sa).then(b.accuracy.partial_cmp(&a.accuracy).unwrap_or(std::cmp::Ordering::Equal))
        });
        let mut seen: std::collections::HashSet<(String, Vec<String>)> = std::collections::HashSet::new();
        matches.retain(|m| seen.insert((
            MatchingUtils::clean_title_matching(&m.track.title),
            MatchingUtils::clean_artists(&m.track.artists)
        )));
        Ok(matches)
    }

    fn extend_track(&mut self, _track: &mut Track, _config: &TaggerConfig) -> Result<(), Error> {
        Ok(())
    }
}

/// OneTagger source builder
#[derive(Debug, Clone)]
pub struct LrclibBuilder;

impl AutotaggerSourceBuilder for LrclibBuilder {
    fn new() -> Self {
        LrclibBuilder
    }

    fn get_source(&mut self, _config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        Ok(Box::new(Lrclib::new()))
    }

    fn info(&self) -> PlatformInfo {
        PlatformInfo {
            id: "lrclib".to_string(),
            name: "LRCLIB".to_string(),
            description: "Free and open lyrics database with synced (LRC) lyrics".to_string(),
            version: "1.0.0".to_string(),
            icon: include_bytes!("../assets/lrclib.png"),
            max_threads: 1,
            custom_options: PlatformCustomOptions::new(),
            supported_tags: supported_tags!(SyncedLyrics, UnsyncedLyrics),
            requires_auth: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn parse_synced_lyrics() {
        let input = "[ar:Test]\n[00:01.50] First line\n[00:02.25][00:05.00] Second line\n[00:03.5] <00:03.8> Word synced\n";
        let lyrics = parse_lrc(input);
        let lines = lyrics.iter_lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].text, "First line");
        assert_eq!(lines[0].start, Some(Duration::from_millis(1500)));
        assert_eq!(lines[1].text, "Second line");
        assert_eq!(lines[1].start, Some(Duration::from_millis(2250)));
        assert_eq!(lines[2].text, "Word synced");
        assert_eq!(lines[2].start, Some(Duration::from_millis(3500)));
        assert_eq!(lines[3].text, "Second line");
        assert_eq!(lines[3].start, Some(Duration::from_secs(5)));
        assert!(lyrics.synced());
    }

    #[test]
    pub fn parse_unsynced_lyrics() {
        let input = "Line one\nLine two\n\nLine three";
        let lyrics = parse_plain(input);
        assert_eq!(lyrics.paragraphs.len(), 2);
        assert_eq!(lyrics.text(), "Line one\nLine two\n\nLine three");
        assert!(!lyrics.synced());
    }
}
