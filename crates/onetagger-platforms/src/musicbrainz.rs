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
        .user_agent("XTagger/1.0 (https://github.com/shido275/xtagger)")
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
