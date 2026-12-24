use anyhow::Error;
use std::collections::HashMap;
use std::time::Duration;
use chrono::NaiveDate;
use rand::Rng;
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use onetagger_tagger::{Track, AutotaggerSource, AudioFileInfo, TaggerConfig, MatchingUtils, TrackNumber, AutotaggerSourceBuilder, PlatformInfo, supported_tags, TrackMatch};

pub struct MusicBrainz {
    client: Client
}

impl MusicBrainz {
    pub fn new() -> MusicBrainz {
        MusicBrainz {
            client: Client::builder()
                .user_agent("XTagger/1.0 (https://github.com/shido275/xtagger)")
                .build()
                .unwrap()
        }
    }

    /// Make GET request to MusicBrainz, rate limit inlcuded
    fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, Error> {
        let mut new_query = query.to_owned();
        new_query.push(("fmt", "json"));
        debug!("MusicBrainz GET: {} {:?}", path, new_query);

        let response = self.client.get(&format!("https://musicbrainz.org/ws/2{}", path))
            .query(&new_query)
            .send()?;
        if response.status() == StatusCode::SERVICE_UNAVAILABLE {
            warn!("MusicBrainz rate limit hit! Waiting...");
            // Use random rate limit delay because threading
            std::thread::sleep(Duration::from_millis(rand::rng().random_range(1000..3000)));
            return self.get(path, &query);
        }
        Ok(response.error_for_status()?.json()?)
    }

    /// Search tracks (recordings)
    pub fn search(&self, query: &str) -> Result<RecordingSearchResults, Error> {
        let results: RecordingSearchResults = self.get("/recording", &[
            ("query", query),
            ("limit", "100")
        ])?;
        Ok(results)
    }

    /// Get full release for recording
    pub fn full_release(&self, recording_id: &str) -> Result<BrowseReleases, Error> {
        let results: BrowseReleases = self.get("/release", &[
            ("recording", recording_id),
            ("inc", "labels isrcs recordings genres tags")
        ])?;
        Ok(results)
    }

    /// Add info from release to track
    pub fn extend_track(track: &mut Track, releases: BrowseReleases) {
        if let Some(release) = releases.releases.first() {
            // Add cover
            if release.cover_art_archive.back || release.cover_art_archive.front {
                track.art = Some(format!("https://coverartarchive.org/release/{}/{}", release.id, match release.cover_art_archive.front {
                    true => "front",
                    false => "back"
                }));
            }
            track.album = Some(release.title.to_string());
            track.release_id = Some(release.id.to_string());
            // Label
            if let Some(label_info) = match &release.label_info {
                LabelInfoResult::Array(labels) => labels.first(),
                LabelInfoResult::Single(label) => Some(label),
            } {
                if let Some(label) = &label_info.label {
                    track.label = Some(label.name.to_string());
                }
                track.catalog_number = label_info.catalog_number.clone();
            }
            // Get track for track number
            if let Some(mb_track) = release.media.iter().filter_map(
                |m| m.tracks.iter().find(|t| &t.recording.id == track.track_id.as_ref().unwrap())
            ).next() {
                track.track_number = Some(TrackNumber::Number(mb_track.position as i32));
            }

            // Genres
            track.genres = release.genres.iter().map(|g| g.name.to_string()).collect();
        }
    }
}

impl AutotaggerSource for MusicBrainz {
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        let query = format!("{} {}~", info.artist()?, MatchingUtils::clean_title(info.title()?));
        match self.search(&query) {
            Ok(results) => {
                let tracks: Vec<Track> = results.recordings.into_iter().map(|r| r.into()).collect();
                return Ok(MatchingUtils::match_track(&info, &tracks, &config, true));
            }
            Err(e) => {
                error!("MusicBrainz search failed. Query: {}. {}", query, e);
                return Err(e);
            }
        }

    }

    fn extend_track(&mut self, track: &mut Track, _config: &TaggerConfig) -> Result<(), Error> {
        let releases = self.full_release(track.track_id.as_ref().unwrap())?;
        MusicBrainz::extend_track(track, releases);
        Ok(())
    }

    
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingSearchResults {
    pub count: usize,
    pub offset: usize,
    pub recordings: Vec<Recording>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Recording {
    pub id: String,
    pub title: String,
    pub length: Option<u64>,
    pub artist_credit: Option<Vec<ArtistCredit>>,
    pub first_release_date: Option<String>,
    pub releases: Option<Vec<ReleaseSmall>>,
    pub isrcs: Option<Vec<String>>
}

impl Into<Track> for Recording {
    fn into(self) -> Track {
        // Find release with priority to not use compilations
        let mut release = None;
        if let Some(releases) = self.releases.as_ref() {
            for r in releases {
                if !r.release_group.secondary_types.as_ref().unwrap_or(&vec![]).contains(&"compilation".to_string()) {
                    release = Some(r);
                    break;
                }
            }
            if release.is_none() {
                release = releases.first();
            }
        }

        Track {
            platform: "musicbrainz".to_string(),
            title: self.title,
            version: None,
            artists: self.artist_credit.unwrap_or(Vec::new()).into_iter().map(|a| a.name).collect(),
            album_artists: release
                .map(|r| r.artist_credit.as_ref().map(|a| a.into_iter().map(|artist| artist.name.to_string()).collect()))
                .flatten().unwrap_or(vec![]),
            album: release.map(|a| a.title.to_string()),
            url: format!("https://musicbrainz.org/recording/{}", self.id),
            track_id: Some(self.id),
            release_id: release.map(|r| r.id.to_string()),
            duration: self.length.map(|l| Duration::from_millis(l)).unwrap_or(Duration::ZERO).into(),
            release_year: self.first_release_date.clone().map(|d| (d.len() >= 4).then(|| d[0..4].parse().ok()).flatten()).flatten(),
            release_date: self.first_release_date.map(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok()).flatten(),
            isrc: self.isrcs.map(|v| v.first().map(String::from)).flatten(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ReleaseSmall {
    pub id: String,
    pub title: String,
    pub artist_credit: Option<Vec<ArtistCredit>>,
    pub release_group: ReleaseGroup,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Release {
    pub id: String,
    pub title: String,
    pub artist_credit: Option<Vec<ArtistCredit>>,
    pub date: Option<String>,
    pub barcode: Option<String>,
    pub genres: Vec<Genre>,
    pub label_info: LabelInfoResult,
    pub media: Vec<ReleaseMedia>,
    pub cover_art_archive: CoverArtArchive
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CoverArtArchive {
    pub back: bool,
    pub front: bool,
    pub artwork: bool,
    pub count: usize
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LabelInfoResult {
    Array(Vec<LabelInfo>),
    Single(LabelInfo)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ReleaseMedia {
    pub tracks: Vec<MusicBrainzTrack>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MusicBrainzTrack {
    pub id: String,
    pub position: usize,
    pub recording: Recording
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Genre {
    pub id: String,
    pub name: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ArtistCredit {
    pub name: String,
    pub artist: Artist
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Artist {
    pub name: String,
    pub id: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ReleaseGroup {
    pub id: String,
    pub title: String,
    pub secondary_types: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct LabelInfo {
    pub catalog_number: Option<String>,
    pub label: Option<Label>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Label {
    pub name: String,
    pub id: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct BrowseReleases {
    pub release_offset: usize,
    pub release_count: usize,
    pub releases: Vec<Release>
}

#[derive(Debug, Clone)]
pub struct MusicBrainzBuilder;

impl AutotaggerSourceBuilder for MusicBrainzBuilder {
    fn new() -> MusicBrainzBuilder {
        MusicBrainzBuilder
    }

    fn get_source(&mut self, _config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        Ok(Box::new(MusicBrainz::new()))
    }

    fn info(&self) -> PlatformInfo {
        PlatformInfo {
            id: "musicbrainz".to_string(),
            name: "MusicBrainz".to_string(),
            description: "Published & unpublished, western & non-western".to_string(),
            icon: include_bytes!("../assets/musicbrainz.png"),
            max_threads: 4,
            version: "1.0.0".to_string(),
            custom_options: Default::default(),
            requires_auth: false,
            supported_tags: supported_tags!(Title, Artist, AlbumArtist, Album, URL, ReleaseId, TrackId, Duration, ISRC, Label, CatalogNumber, TrackNumber, Genre),
        }
    }
}


/// Test if API works properly
mod tests {
    #[test]
    pub fn test_search_serialization() {
        let m = super::MusicBrainz::new();
        m.search("marting garrix animals").expect("Search 1 failed");
        m.search("illenium needed you").expect("Search 2 failed");
        m.search("michael jackson").expect("Search 3 failed");
        m.search("test").expect("Search 4 failed");
    }

    #[test]
    pub fn text_full_release_serialization() {
        let m = super::MusicBrainz::new();
        let results = m.search("illenium needed you").expect("Search failed!");
        for r in results.recordings {
            println!("ID: {}", r.id);
            m.full_release(&r.id).expect("Failed getting full release info");
        }
    }
}

// ---------------------------------------------------------------------------
// MusicBrainz Picard-style lookup (used by Edit Tags)
// ---------------------------------------------------------------------------

/// A release candidate for a recording, shown in Edit Tags lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PicardCandidate {
    pub recording_id: String,
    pub release_id: String,
    pub track_id: Option<String>,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub track_number: Option<String>,
    pub track_total: Option<u32>,
    pub disc_number: Option<u32>,
    pub release_type: Option<String>,
    pub release_status: Option<String>,
    pub release_country: Option<String>,
}

/// Cover art downloaded from Cover Art Archive
#[derive(Debug, Clone)]
pub struct PicardCover {
    pub mime: String,
    pub data: Vec<u8>,
}

/// Result of MusicBrainz release lookup
#[derive(Debug, Clone)]
pub struct PicardLoadResult {
    pub fields: HashMap<String, String>,
    pub cover: Option<PicardCover>,
}

fn picard_client() -> Client {
    Client::builder()
        .user_agent(format!("XTagger/{} (https://github.com/shido275/xtagger)", onetagger_shared::VERSION))
        .build()
        .unwrap()
}

/// GET JSON from MusicBrainz, respects 1 request per second rate limit
fn picard_get<T: DeserializeOwned>(client: &Client, url: &str, query: &[(&str, &str)]) -> Result<T, Error> {
    std::thread::sleep(Duration::from_millis(1100));
    let mut tries = 0;
    loop {
        debug!("MusicBrainz Picard GET: {} {:?}", url, query);
        let response = client.get(url).query(query).send()?;
        if response.status() == StatusCode::SERVICE_UNAVAILABLE && tries < 6 {
            tries += 1;
            let wait = response.headers().get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(2)
                .clamp(1, 15);
            warn!("MusicBrainz rate limit hit, waiting for {wait}s...");
            std::thread::sleep(Duration::from_secs(wait));
            continue;
        }
        return Ok(response.error_for_status()?.json()?);
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardArtistRef {
    id: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardArtistCredit {
    name: Option<String>,
    joinphrase: Option<String>,
    artist: Option<PicardArtistRef>,
}

fn credit_text(credits: &[PicardArtistCredit]) -> String {
    let mut out = String::new();
    for credit in credits {
        out.push_str(credit.name.as_deref()
            .or_else(|| credit.artist.as_ref().and_then(|a| a.name.as_deref()))
            .unwrap_or(""));
        if let Some(join) = &credit.joinphrase {
            out.push_str(join);
        }
    }
    out.trim().to_string()
}

fn credit_ids(credits: &[PicardArtistCredit]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for credit in credits {
        if let Some(id) = credit.artist.as_ref().and_then(|a| a.id.clone()) {
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchResults {
    #[serde(default)]
    recordings: Vec<PicardSearchRecording>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchRecording {
    id: String,
    title: Option<String>,
    #[serde(default)]
    score: Option<i32>,
    artist_credit: Option<Vec<PicardArtistCredit>>,
    #[serde(default)]
    releases: Vec<PicardSearchRelease>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchRelease {
    id: String,
    title: Option<String>,
    status: Option<String>,
    artist_credit: Option<Vec<PicardArtistCredit>>,
    release_group: Option<PicardSearchReleaseGroup>,
    track_count: Option<u32>,
    #[serde(default)]
    media: Vec<PicardSearchMedia>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchReleaseGroup {
    primary_type: Option<String>,
    secondary_types: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchMedia {
    position: Option<u32>,
    track_count: Option<u32>,
    #[serde(default, alias = "tracks")]
    track: Vec<PicardSearchTrack>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardSearchTrack {
    id: Option<String>,
    number: Option<String>,
}

fn release_type_string(primary: &Option<String>, secondary: &Option<Vec<String>>) -> Option<String> {
    let mut parts: Vec<String> = vec![];
    if let Some(primary) = primary {
        let primary = primary.trim().to_lowercase();
        if !primary.is_empty() {
            parts.push(primary);
        }
    }
    if let Some(secondary) = secondary {
        for kind in secondary {
            let kind = kind.trim().to_lowercase();
            if !kind.is_empty() && !parts.contains(&kind) {
                parts.push(kind);
            }
        }
    }
    if parts.is_empty() { None } else { Some(parts.join(", ")) }
}

/// Sort key for release candidates: not karaoke, official, album first, fewer secondary types
fn release_sort_key(release: &PicardSearchRelease) -> (u8, u8, u8, u8) {
    let release_group = release.release_group.as_ref();
    let secondary_types = release_group.and_then(|g| g.secondary_types.as_ref());
    let karaoke = secondary_types
        .map(|types| types.iter().any(|t| t.eq_ignore_ascii_case("Karaoke")))
        .unwrap_or(false)
        || release.title.as_deref().map(|t| t.to_lowercase().contains("karaoke")).unwrap_or(false);
    let official = match release.status.as_deref() {
        Some("Official") => 0,
        None => 1,
        _ => 2,
    };
    let type_rank = match release_group.and_then(|g| g.primary_type.as_deref()) {
        Some("Album") => 0,
        Some("EP") => 1,
        Some("Single") => 2,
        Some(_) => 3,
        None => 4,
    };
    let secondary_rank = secondary_types.map(|t| t.len().min(3) as u8).unwrap_or(0);
    (karaoke as u8, official, type_rank, secondary_rank)
}

/// Search MusicBrainz recordings and their releases (Picard lookup)
pub fn picard_search(query: &str) -> Result<Vec<PicardCandidate>, Error> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(vec![]);
    }
    let client = picard_client();
    let results: PicardSearchResults = picard_get(&client, "https://musicbrainz.org/ws/2/recording", &[
        ("query", query),
        ("limit", "10"),
        ("fmt", "json"),
    ])?;

    let mut recordings = results.recordings;
    recordings.sort_by_key(|r| -(r.score.unwrap_or(0)));
    let mut candidates: Vec<((u8, u8, u8, u8), PicardCandidate)> = vec![];
    for recording in recordings {
        let title = recording.title.clone().unwrap_or_default();
        let artist = recording.artist_credit.as_ref().map(|c| credit_text(c)).unwrap_or_default();
        let mut releases = recording.releases;
        releases.sort_by_key(release_sort_key);
        for release in releases.into_iter().take(8) {
            let key = release_sort_key(&release);
            let album_artist = release.artist_credit.as_ref().map(|c| credit_text(c)).unwrap_or_default();
            let release_group = release.release_group.as_ref();
            let release_type = release_group
                .map(|g| release_type_string(&g.primary_type, &g.secondary_types))
                .flatten();
            let media = release.media.first();
            let track = media.and_then(|m| m.track.first());
            candidates.push((key, PicardCandidate {
                recording_id: recording.id.clone(),
                release_id: release.id.clone(),
                track_id: track.and_then(|t| t.id.clone()),
                title: title.clone(),
                artist: artist.clone(),
                album: release.title.clone().unwrap_or_default(),
                album_artist,
                track_number: track.and_then(|t| t.number.clone()),
                track_total: media.and_then(|m| m.track_count).or(release.track_count),
                disc_number: media.and_then(|m| m.position),
                release_type,
                release_status: release.status.clone(),
                release_country: None,
            }));
        }
    }
    // Stable sort keeps recording search order for equal release keys
    candidates.sort_by_key(|(key, _)| *key);
    Ok(candidates.into_iter().take(30).map(|(_, c)| c).collect())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardFullRelease {
    id: String,
    title: Option<String>,
    date: Option<String>,
    country: Option<String>,
    barcode: Option<String>,
    asin: Option<String>,
    status: Option<String>,
    release_group: Option<PicardFullReleaseGroup>,
    artist_credit: Option<Vec<PicardArtistCredit>>,
    #[serde(default)]
    label_info: Vec<PicardLabelInfo>,
    #[serde(default)]
    genres: Vec<Genre>,
    #[serde(default)]
    media: Vec<PicardFullMedia>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardFullReleaseGroup {
    id: Option<String>,
    primary_type: Option<String>,
    secondary_types: Option<Vec<String>>,
    first_release_date: Option<String>,
    #[serde(default)]
    genres: Vec<Genre>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardLabelInfo {
    catalog_number: Option<String>,
    label: Option<PicardLabel>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardLabel {
    name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardFullMedia {
    position: Option<u32>,
    format: Option<String>,
    track_count: Option<u32>,
    #[serde(default)]
    tracks: Vec<PicardFullTrack>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardFullTrack {
    id: Option<String>,
    position: Option<u32>,
    number: Option<String>,
    title: Option<String>,
    recording: Option<PicardFullRecording>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardFullRecording {
    id: String,
    title: Option<String>,
    artist_credit: Option<Vec<PicardArtistCredit>>,
    #[serde(default)]
    isrcs: Vec<String>,
    #[serde(default)]
    relations: Vec<PicardRelation>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardRelation {
    work: Option<PicardWork>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PicardWork {
    id: String,
}

/// Download front cover from Cover Art Archive
fn picard_cover(client: &Client, release_id: &str) -> Option<PicardCover> {
    let url = format!("https://coverartarchive.org/release/{release_id}/front-500");
    let response = client.get(&url).send().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mime = response.headers().get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or("").trim().to_string())
        .filter(|v| v.starts_with("image/"))
        .unwrap_or_else(|| "image/jpeg".to_string());
    let data = response.bytes().ok()?.to_vec();
    if data.is_empty() {
        return None;
    }
    Some(PicardCover { mime, data })
}

/// Load metadata for a specific release and track (Picard lookup result)
pub fn picard_load(release_id: &str, recording_id: &str, track_id: Option<&str>) -> Result<PicardLoadResult, Error> {
    let client = picard_client();
    let url = format!("https://musicbrainz.org/ws/2/release/{release_id}");
    let release: PicardFullRelease = picard_get(&client, &url, &[
        ("inc", "artists labels recordings release-groups genres isrcs work-rels recording-level-rels"),
        ("fmt", "json"),
    ])?;

    // Find track: prefer release track id, fall back to recording id
    let mut found: Option<(&PicardFullMedia, &PicardFullTrack)> = None;
    if let Some(track_id) = track_id {
        for media in &release.media {
            if let Some(track) = media.tracks.iter().find(|t| t.id.as_deref() == Some(track_id)) {
                found = Some((media, track));
                break;
            }
        }
    }
    if found.is_none() {
        'outer: for media in &release.media {
            for track in &media.tracks {
                if track.recording.as_ref().map(|r| r.id.as_str()) == Some(recording_id) {
                    found = Some((media, track));
                    break 'outer;
                }
            }
        }
    }
    let (media, track) = found.ok_or(anyhow!("Track not found in MusicBrainz release!"))?;
    let recording = track.recording.as_ref();
    let release_group = release.release_group.as_ref();

    let mut fields: HashMap<String, String> = HashMap::new();
    let mut put = |key: &str, value: Option<String>| {
        if let Some(value) = value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
            fields.insert(key.to_string(), value);
        }
    };

    // Basic metadata
    put("title", track.title.clone().or_else(|| recording.and_then(|r| r.title.clone())));
    put("artist", recording.and_then(|r| r.artist_credit.as_ref()).map(|c| credit_text(c)));
    put("album", release.title.clone());
    put("albumartist", release.artist_credit.as_ref().map(|c| credit_text(c)));
    put("tracknumber", track.number.clone().or_else(|| track.position.map(|p| p.to_string())));
    let track_total = media.track_count.or(if media.tracks.is_empty() { None } else { Some(media.tracks.len() as u32) });
    put("totaltracks", track_total.map(|v| v.to_string()));
    put("discnumber", media.position.map(|v| v.to_string()));
    if !release.media.is_empty() {
        put("totaldiscs", Some(release.media.len().to_string()));
    }
    put("date", release.date.clone());
    put("originaldate", release_group.and_then(|g| g.first_release_date.clone()));

    // Genres from release and release group
    let mut genres: Vec<String> = vec![];
    for genre in release.genres.iter().chain(release_group.map(|g| g.genres.iter()).into_iter().flatten()) {
        let name = genre.name.trim().to_string();
        if !name.is_empty() && !genres.iter().any(|g| g.eq_ignore_ascii_case(&name)) {
            genres.push(name);
        }
    }
    put("genre", if genres.is_empty() { None } else { Some(genres.join(", ")) });

    // Label
    let mut labels: Vec<String> = vec![];
    let mut catalog_numbers: Vec<String> = vec![];
    for info in &release.label_info {
        if let Some(name) = info.label.as_ref().and_then(|l| l.name.clone()) {
            let name = name.trim().to_string();
            if !name.is_empty() && !labels.contains(&name) {
                labels.push(name);
            }
        }
        if let Some(number) = info.catalog_number.clone() {
            let number = number.trim().to_string();
            if !number.is_empty() && number != "[none]" && !catalog_numbers.contains(&number) {
                catalog_numbers.push(number);
            }
        }
    }
    put("label", if labels.is_empty() { None } else { Some(labels.join(", ")) });
    put("catalognumber", catalog_numbers.first().cloned());
    put("barcode", release.barcode.clone());
    put("asin", release.asin.clone());
    put("media", media.format.clone());
    put("releasestatus", release.status.clone().map(|v| v.to_lowercase()));
    put("releasetype", release_group.map(|g| release_type_string(&g.primary_type, &g.secondary_types)).flatten());
    put("releasecountry", release.country.clone());
    put("isrc", recording.and_then(|r| r.isrcs.first().cloned()));

    // MusicBrainz IDs
    put("musicbrainz_recordingid", recording.map(|r| r.id.clone()));
    put("musicbrainz_trackid", track.id.clone());
    put("musicbrainz_albumid", Some(release.id.clone()));
    put("musicbrainz_releasegroupid", release_group.and_then(|g| g.id.clone()));
    let artist_ids = recording.and_then(|r| r.artist_credit.as_ref()).map(|c| credit_ids(c)).unwrap_or_default();
    put("musicbrainz_artistid", if artist_ids.is_empty() { None } else { Some(artist_ids.join(", ")) });
    let album_artist_ids = release.artist_credit.as_ref().map(|c| credit_ids(c)).unwrap_or_default();
    put("musicbrainz_albumartistid", if album_artist_ids.is_empty() { None } else { Some(album_artist_ids.join(", ")) });
    let work_id = recording
        .map(|r| r.relations.iter().filter_map(|rel| rel.work.as_ref().map(|w| w.id.clone())).next())
        .flatten();
    put("musicbrainz_workid", work_id);

    let cover = picard_cover(&client, &release.id);
    Ok(PicardLoadResult { fields, cover })
}

// ---------------------------------------------------------------------------
// MusicBrainz submissions (Picard "Submit" style)
// ---------------------------------------------------------------------------

/// Data to submit to MusicBrainz from Edit Tags
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicBrainzSubmission {
    pub recording_id: Option<String>,
    pub release_id: Option<String>,
    #[serde(default)]
    pub isrcs: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub barcode: Option<String>,
}

/// Result of a MusicBrainz submission
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicBrainzSubmitResult {
    pub tags: usize,
    pub isrcs: usize,
    pub barcode: bool,
    pub errors: Vec<String>,
}

/// Submit tags, ISRCs and a barcode to MusicBrainz with a user token.
/// Uses HTTP Digest authentication (MusicBrainz account token or password).
pub fn submit(username: &str, token: &str, submission: &MusicBrainzSubmission) -> Result<MusicBrainzSubmitResult, Error> {
    let username = username.trim();
    let token = token.trim();
    if username.is_empty() || token.is_empty() {
        return Err(anyhow!("Enter your MusicBrainz username and token."));
    }

    let recording_id = submission.recording_id.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(String::from);
    let release_id = submission.release_id.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(String::from);
    if let Some(id) = &recording_id {
        if !is_uuid(id) {
            return Err(anyhow!("The MusicBrainz recording ID is not valid: {id}"));
        }
    }
    if let Some(id) = &release_id {
        if !is_uuid(id) {
            return Err(anyhow!("The MusicBrainz release ID is not valid: {id}"));
        }
    }

    // Clean and check all values before any request
    let mut tags: Vec<String> = vec![];
    for raw in &submission.tags {
        for part in raw.split(',') {
            let tag: String = part.trim().chars().filter(|c| !c.is_control()).collect();
            let tag = tag.trim().to_string();
            if tag.is_empty() {
                continue;
            }
            if !tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                tags.push(tag);
            }
        }
    }
    let mut isrcs: Vec<String> = vec![];
    for raw in &submission.isrcs {
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let isrc = clean_isrc(part).ok_or(anyhow!("ISRC is not valid: {part}"))?;
            if !isrcs.contains(&isrc) {
                isrcs.push(isrc);
            }
        }
    }
    let barcode = match submission.barcode.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(value) => Some(clean_barcode(value).ok_or(anyhow!("Barcode is not a valid GTIN: {value}"))?),
        None => None,
    };

    let has_recording_data = !tags.is_empty() || !isrcs.is_empty();
    if has_recording_data && recording_id.is_none() {
        return Err(anyhow!("This file has no MusicBrainz recording ID. Use MusicBrainz Lookup first."));
    }
    if barcode.is_some() && release_id.is_none() {
        return Err(anyhow!("This file has no MusicBrainz release ID. Use MusicBrainz Lookup first."));
    }
    if !has_recording_data && barcode.is_none() {
        return Err(anyhow!("Nothing to submit. Add an ISRC, genre tags or a barcode first."));
    }

    let client = picard_client();
    let client_param = format!("client=XTagger-{}", onetagger_shared::VERSION);
    let mut result = MusicBrainzSubmitResult::default();

    if let Some(recording_id) = &recording_id {
        if !tags.is_empty() {
            let mut list = String::new();
            for tag in &tags {
                list.push_str(&format!("<user-tag vote=\"upvote\"><name>{}</name></user-tag>", xml_escape(tag)));
            }
            let body = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><metadata xmlns=\"http://musicbrainz.org/ns/mmd-2.0#\"><recording-list><recording id=\"{}\"><user-tag-list>{}</user-tag-list></recording></recording-list></metadata>",
                xml_escape(recording_id), list
            );
            match mb_post(&client, &format!("/ws/2/tag?{client_param}"), &body, username, token) {
                Ok(_) => result.tags = tags.len(),
                Err(e) => result.errors.push(format!("Tags: {e}")),
            }
        }
        if !isrcs.is_empty() {
            let mut list = String::new();
            for isrc in &isrcs {
                list.push_str(&format!("<isrc id=\"{}\" />", xml_escape(isrc)));
            }
            let body = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><metadata xmlns=\"http://musicbrainz.org/ns/mmd-2.0#\"><recording-list><recording id=\"{}\"><isrc-list count=\"{}\">{}</isrc-list></recording></recording-list></metadata>",
                xml_escape(recording_id), isrcs.len(), list
            );
            match mb_post(&client, &format!("/ws/2/recording/?{client_param}"), &body, username, token) {
                Ok(_) => result.isrcs = isrcs.len(),
                Err(e) => result.errors.push(format!("ISRC: {e}")),
            }
        }
    }
    if let (Some(release_id), Some(barcode)) = (&release_id, &barcode) {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><metadata xmlns=\"http://musicbrainz.org/ns/mmd-2.0#\"><release-list><release id=\"{}\"><barcode>{}</barcode></release></release-list></metadata>",
            xml_escape(release_id), xml_escape(barcode)
        );
        match mb_post(&client, &format!("/ws/2/release/?{client_param}"), &body, username, token) {
            Ok(_) => result.barcode = true,
            Err(e) => result.errors.push(format!("Barcode: {e}")),
        }
    }

    if result.tags == 0 && result.isrcs == 0 && !result.barcode && !result.errors.is_empty() {
        return Err(anyhow!(result.errors.join(" ")));
    }
    Ok(result)
}

fn is_uuid(value: &str) -> bool {
    value.len() == 36 && value.chars().enumerate().all(|(i, c)| match i {
        8 | 13 | 18 | 23 => c == '-',
        _ => c.is_ascii_hexdigit(),
    })
}

fn clean_isrc(value: &str) -> Option<String> {
    let isrc: String = value.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    let bytes = isrc.as_bytes();
    if bytes.len() != 12 {
        return None;
    }
    if !bytes[0].is_ascii_alphabetic() || !bytes[1].is_ascii_alphabetic() {
        return None;
    }
    if !bytes[2..5].iter().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    if !bytes[5..].iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(isrc)
}

fn clean_barcode(value: &str) -> Option<String> {
    let barcode: String = value.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    if !matches!(barcode.len(), 8 | 12 | 13 | 14) || !barcode.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let digits: Vec<u32> = barcode.chars().map(|c| c.to_digit(10).unwrap()).collect();
    let mut sum = 0u32;
    let mut weight = 3u32;
    for digit in digits[..digits.len() - 1].iter().rev() {
        sum += digit * weight;
        weight = if weight == 3 { 1 } else { 3 };
    }
    let check = (10 - (sum % 10)) % 10;
    if check != *digits.last().unwrap() {
        return None;
    }
    Some(barcode)
}

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xml_unescape(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Read an error message from a MusicBrainz XML or JSON error body
fn mb_error_text(body: &str) -> String {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(message) = json.get("error").and_then(|e| e.as_str()) {
            return message.to_string();
        }
    }
    let mut texts: Vec<String> = vec![];
    let mut rest = body;
    while let Some(start) = rest.find("<text>") {
        let after = &rest[start + 6..];
        if let Some(end) = after.find("</text>") {
            texts.push(xml_unescape(&after[..end]));
            rest = &after[end + 7..];
        } else {
            break;
        }
    }
    if !texts.is_empty() {
        return texts.join(" ");
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        "Unknown MusicBrainz error".to_string()
    } else {
        trimmed.chars().take(300).collect()
    }
}

fn parse_retry_after(response: &reqwest::blocking::Response) -> u64 {
    response.headers().get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(2)
        .clamp(1, 15)
}

/// POST XML to MusicBrainz with HTTP Digest authentication.
/// Sleeps between requests to keep the 1 request per second limit.
fn mb_post(client: &Client, path: &str, body: &str, username: &str, token: &str) -> Result<(), Error> {
    let url = format!("https://musicbrainz.org{path}");
    let mut auth: Option<String> = None;
    let mut tries = 0;
    loop {
        std::thread::sleep(Duration::from_millis(1100));
        let mut request = client.post(&url)
            .header("Content-Type", "application/xml; charset=utf-8")
            .body(body.to_string());
        if let Some(auth) = &auth {
            request = request.header("Authorization", auth);
        }
        let response = request.send()?;
        let status = response.status();

        if status == StatusCode::SERVICE_UNAVAILABLE || status == StatusCode::TOO_MANY_REQUESTS {
            if tries < 6 {
                tries += 1;
                let wait = parse_retry_after(&response);
                warn!("MusicBrainz rate limit hit, waiting for {wait}s...");
                std::thread::sleep(Duration::from_secs(wait));
                continue;
            }
            let text = mb_error_text(&response.text().unwrap_or_default());
            return Err(anyhow!("MusicBrainz is busy. Try again later. {text}"));
        }

        if status == StatusCode::UNAUTHORIZED && auth.is_none() {
            // First call: take the Digest challenge and try again with credentials
            let challenge = response.headers().get_all("www-authenticate").iter()
                .filter_map(|v| v.to_str().ok())
                .find(|v| v.trim_start().to_ascii_lowercase().starts_with("digest "))
                .map(parse_digest_challenge);
            let challenge = challenge.ok_or(anyhow!("MusicBrainz did not send a login challenge."))?;
            auth = Some(digest_authorization("POST", path, username, token, &challenge)
                .ok_or(anyhow!("MusicBrainz sent a login challenge that XTagger cannot read."))?);
            continue;
        }

        if status.is_success() {
            return Ok(());
        }

        let text = mb_error_text(&response.text().unwrap_or_default());
        if status == StatusCode::UNAUTHORIZED {
            return Err(anyhow!("MusicBrainz login failed. Check your username and token. {text}"));
        }
        if status == StatusCode::FORBIDDEN {
            return Err(anyhow!("MusicBrainz did not allow the submission: {text}"));
        }
        return Err(anyhow!("MusicBrainz rejected the submission ({}): {text}", status.as_u16()));
    }
}

/// Parse a `WWW-Authenticate: Digest ...` header into key/value pairs
fn parse_digest_challenge(header: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = header.trim();
    if rest.len() >= 7 && rest[..7].eq_ignore_ascii_case("digest ") {
        rest = &rest[7..];
    }
    let mut chars = rest.chars().peekable();
    loop {
        // Skip commas and spaces
        while let Some(&c) = chars.peek() {
            if c == ',' || c.is_whitespace() {
                chars.next();
            } else {
                break;
            }
        }
        // Read key
        let mut key = String::new();
        while let Some(&c) = chars.peek() {
            if c == '=' {
                chars.next();
                break;
            }
            if c == ',' {
                break;
            }
            key.push(c);
            chars.next();
        }
        if key.trim().is_empty() {
            break;
        }
        // Read value (quoted or bare)
        let mut value = String::new();
        if let Some(&c) = chars.peek() {
            if c == '"' {
                chars.next();
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        if let Some(next) = chars.next() {
                            value.push(next);
                        }
                        continue;
                    }
                    if c == '"' {
                        break;
                    }
                    value.push(c);
                }
            } else {
                while let Some(&c) = chars.peek() {
                    if c == ',' {
                        break;
                    }
                    value.push(c);
                    chars.next();
                }
            }
        }
        map.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
    }
    map
}

/// Build an HTTP Digest `Authorization` header for a Digest challenge
fn digest_authorization(method: &str, uri: &str, username: &str, password: &str, challenge: &HashMap<String, String>) -> Option<String> {
    let realm = challenge.get("realm")?;
    let nonce = challenge.get("nonce")?;
    let use_qop = challenge.get("qop")
        .map(|qop| qop.split(',').any(|v| v.trim().eq_ignore_ascii_case("auth")))
        .unwrap_or(false);
    let nc = "00000001";
    let cnonce = format!("{:016x}", rand::rng().random::<u64>());
    let ha1 = md5_hex(format!("{username}:{realm}:{password}").as_bytes());
    let ha2 = md5_hex(format!("{method}:{uri}").as_bytes());
    let response = if use_qop {
        md5_hex(format!("{ha1}:{nonce}:{nc}:{cnonce}:auth:{ha2}").as_bytes())
    } else {
        md5_hex(format!("{ha1}:{nonce}:{ha2}").as_bytes())
    };
    let quote = |value: &str| value.replace('\\', "\\\\").replace('"', "\\\"");
    let mut header = format!(
        "Digest username=\"{}\", realm=\"{}\", nonce=\"{}\", uri=\"{}\", response=\"{}\", algorithm=MD5",
        quote(username), quote(realm), quote(nonce), quote(uri), response
    );
    if use_qop {
        header.push_str(&format!(", qop=auth, nc={nc}, cnonce=\"{cnonce}\""));
    }
    if let Some(opaque) = challenge.get("opaque") {
        header.push_str(&format!(", opaque=\"{}\"", quote(opaque)));
    }
    Some(header)
}

/// MD5 digest as lowercase hex (RFC 1321). Used for HTTP Digest authentication.
fn md5_hex(data: &[u8]) -> String {
    md5(data).iter().map(|b| format!("{:02x}", b)).collect()
}

fn md5(data: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee,
        0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be,
        0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa,
        0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c,
        0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05,
        0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039,
        0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1,
        0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let mut a0: u32 = 0x67452301;
    let mut b0: u32 = 0xefcdab89;
    let mut c0: u32 = 0x98badcfe;
    let mut d0: u32 = 0x10325476;
    for chunk in msg.chunks(64) {
        let mut m = [0u32; 16];
        for (i, word) in m.iter_mut().enumerate() {
            *word = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | (!b & d), i),
                16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(K[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&a0.to_le_bytes());
    out[4..8].copy_from_slice(&b0.to_le_bytes());
    out[8..12].copy_from_slice(&c0.to_le_bytes());
    out[12..16].copy_from_slice(&d0.to_le_bytes());
    out
}

#[cfg(test)]
mod submit_tests {
    use super::*;

    #[test]
    pub fn md5_vectors() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(b"message digest"), "f96b697d7cb7938d525a2f31aaf161d0");
    }

    #[test]
    pub fn digest_challenge_parse() {
        let header = "Digest realm=\"musicbrainz.org\", charset=UTF-8, qop=\"auth,auth-int\", nonce=\"abc123\", opaque=\"def456\", algorithm=\"MD5\"";
        let challenge = parse_digest_challenge(header);
        assert_eq!(challenge.get("realm").map(String::as_str), Some("musicbrainz.org"));
        assert_eq!(challenge.get("nonce").map(String::as_str), Some("abc123"));
        assert_eq!(challenge.get("opaque").map(String::as_str), Some("def456"));
        let auth = digest_authorization("POST", "/ws/2/tag?client=XTagger-1.9.1", "user", "token", &challenge).unwrap();
        assert!(auth.starts_with("Digest username=\"user\", realm=\"musicbrainz.org\", nonce=\"abc123\""));
        assert!(auth.contains("qop=auth, nc=00000001"));
    }

    #[test]
    pub fn value_validation() {
        assert!(is_uuid("047ea202-b98d-46ae-97f7-0180a20ee5cf"));
        assert!(!is_uuid("b98d-46ae"));
        assert_eq!(clean_isrc("usrc17607839").as_deref(), Some("USRC17607839"));
        assert!(clean_isrc("USRC1760783").is_none());
        assert_eq!(clean_barcode("4050538793819").as_deref(), Some("4050538793819"));
        assert!(clean_barcode("4050538793818").is_none());
        assert!(clean_barcode("12345").is_none());
    }

    #[test]
    pub fn error_text_parse() {
        let xml = "<?xml version=\"1.0\"?><error><text>Bad &amp; wrong</text><text>Second.</text></error>";
        assert_eq!(mb_error_text(xml), "Bad & wrong Second.");
        assert_eq!(mb_error_text("{\"error\": \"Busy\"}"), "Busy");
    }
}
