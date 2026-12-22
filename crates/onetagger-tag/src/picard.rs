use std::collections::HashMap;
use anyhow::Error;
use serde::{Serialize, Deserialize};
use crate::{AudioFileFormat, Field, TagDate, TagImpl};

/// Picard metadata fields, in Picard's order: (internal name, display name)
pub const PICARD_FIELDS: [(&str, &str); 37] = [
    ("title", "Title"),
    ("artist", "Artist"),
    ("album", "Album"),
    ("albumartist", "Album Artist"),
    ("tracknumber", "Track #"),
    ("totaltracks", "Total Tracks"),
    ("discnumber", "Disc #"),
    ("totaldiscs", "Total Discs"),
    ("date", "Date"),
    ("originaldate", "Original Date"),
    ("genre", "Genre"),
    ("comment", "Comment"),
    ("composer", "Composer"),
    ("lyricist", "Lyricist"),
    ("conductor", "Conductor"),
    ("bpm", "BPM"),
    ("key", "Key"),
    ("isrc", "ISRC"),
    ("lyrics", "Lyrics"),
    ("label", "Label"),
    ("catalognumber", "Catalog Number"),
    ("barcode", "Barcode"),
    ("asin", "ASIN"),
    ("script", "Script"),
    ("media", "Media"),
    ("releasestatus", "Release Status"),
    ("releasetype", "Release Type"),
    ("releasecountry", "Release Country"),
    ("musicbrainz_recordingid", "MusicBrainz Recording Id"),
    ("musicbrainz_trackid", "MusicBrainz Release Track Id"),
    ("musicbrainz_albumid", "MusicBrainz Release Id"),
    ("musicbrainz_releasegroupid", "MusicBrainz Release Group Id"),
    ("musicbrainz_artistid", "MusicBrainz Artist Id"),
    ("musicbrainz_albumartistid", "MusicBrainz Album Artist Id"),
    ("musicbrainz_workid", "MusicBrainz Work Id"),
    ("acoustid_id", "AcoustID Id"),
    ("acoustid_fingerprint", "AcoustID Fingerprint"),
];

/// Picard metadata field sent to UI
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PicardField {
    pub id: String,
    pub name: String,
    pub value: String,
    /// Raw tag name used for this format (for syncing raw tag view)
    pub tag: String,
}

/// Tag names used by MusicBrainz Picard for each format: (ID3v2, Vorbis, MP4)
fn raw_names(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "title" => ("TIT2", "TITLE", "©nam"),
        "artist" => ("TPE1", "ARTIST", "©ART"),
        "album" => ("TALB", "ALBUM", "©alb"),
        "albumartist" => ("TPE2", "ALBUMARTIST", "aART"),
        "tracknumber" => ("TRCK", "TRACKNUMBER", "trkn"),
        "totaltracks" => ("TRCK", "TRACKTOTAL", "trkn"),
        "discnumber" => ("TPOS", "DISCNUMBER", "disk"),
        "totaldiscs" => ("TPOS", "DISCTOTAL", "disk"),
        "date" => ("TDRC", "DATE", "©day"),
        "originaldate" => ("TDOR", "ORIGINALDATE", "com.apple.iTunes:originaldate"),
        "genre" => ("TCON", "GENRE", "©gen"),
        "comment" => ("COMM", "COMMENT", "©cmt"),
        "composer" => ("TCOM", "COMPOSER", "©wrt"),
        "lyricist" => ("TEXT", "LYRICIST", "com.apple.iTunes:LYRICIST"),
        "conductor" => ("TPE3", "CONDUCTOR", "com.apple.iTunes:CONDUCTOR"),
        "bpm" => ("TBPM", "BPM", "tmpo"),
        "key" => ("TKEY", "KEY", "com.apple.iTunes:initialkey"),
        "isrc" => ("TSRC", "ISRC", "com.apple.iTunes:ISRC"),
        "lyrics" => ("USLT", "LYRICS", "©lyr"),
        "label" => ("TPUB", "LABEL", "com.apple.iTunes:LABEL"),
        "catalognumber" => ("CATALOGNUMBER", "CATALOGNUMBER", "com.apple.iTunes:CATALOGNUMBER"),
        "barcode" => ("BARCODE", "BARCODE", "com.apple.iTunes:BARCODE"),
        "asin" => ("ASIN", "ASIN", "com.apple.iTunes:ASIN"),
        "script" => ("SCRIPT", "SCRIPT", "com.apple.iTunes:SCRIPT"),
        "media" => ("TMED", "MEDIA", "com.apple.iTunes:MEDIA"),
        "releasestatus" => ("MusicBrainz Album Status", "RELEASESTATUS", "com.apple.iTunes:MusicBrainz Album Status"),
        "releasetype" => ("MusicBrainz Album Type", "RELEASETYPE", "com.apple.iTunes:MusicBrainz Album Type"),
        "releasecountry" => ("MusicBrainz Album Release Country", "RELEASECOUNTRY", "com.apple.iTunes:MusicBrainz Album Release Country"),
        "musicbrainz_recordingid" => ("UFID", "MUSICBRAINZ_TRACKID", "com.apple.iTunes:MusicBrainz Track Id"),
        "musicbrainz_trackid" => ("MusicBrainz Release Track Id", "MUSICBRAINZ_RELEASETRACKID", "com.apple.iTunes:MusicBrainz Release Track Id"),
        "musicbrainz_albumid" => ("MusicBrainz Album Id", "MUSICBRAINZ_ALBUMID", "com.apple.iTunes:MusicBrainz Album Id"),
        "musicbrainz_releasegroupid" => ("MusicBrainz Release Group Id", "MUSICBRAINZ_RELEASEGROUPID", "com.apple.iTunes:MusicBrainz Release Group Id"),
        "musicbrainz_artistid" => ("MusicBrainz Artist Id", "MUSICBRAINZ_ARTISTID", "com.apple.iTunes:MusicBrainz Artist Id"),
        "musicbrainz_albumartistid" => ("MusicBrainz Album Artist Id", "MUSICBRAINZ_ALBUMARTISTID", "com.apple.iTunes:MusicBrainz Album Artist Id"),
        "musicbrainz_workid" => ("MusicBrainz Work Id", "MUSICBRAINZ_WORKID", "com.apple.iTunes:MusicBrainz Work Id"),
        "acoustid_id" => ("Acoustid Id", "ACOUSTID_ID", "com.apple.iTunes:Acoustid Id"),
        "acoustid_fingerprint" => ("Acoustid Fingerprint", "ACOUSTID_FINGERPRINT", "com.apple.iTunes:Acoustid Fingerprint"),
        _ => return None,
    })
}

/// Raw tag name for field and format
fn raw_for(format: &AudioFileFormat, id: &str) -> Option<String> {
    let (id3, vorbis, mp4) = raw_names(id)?;
    Some(match format {
        AudioFileFormat::MP3 | AudioFileFormat::AIFF | AudioFileFormat::WAV => id3,
        AudioFileFormat::FLAC | AudioFileFormat::OGG => vorbis,
        AudioFileFormat::MP4 => mp4,
    }.to_string())
}

/// Format TagDate as ISO date
fn format_date(date: &TagDate) -> String {
    match (date.month, date.day) {
        (Some(m), Some(d)) => format!("{:04}-{:02}-{:02}", date.year, m, d),
        _ => format!("{:04}", date.year),
    }
}

/// Parse date string into TagDate
fn parse_date(input: &str) -> Option<TagDate> {
    let parts: Vec<&str> = input.trim().split('-').collect();
    let year: i32 = parts.first()?.trim().parse().ok()?;
    let month = parts.get(1).and_then(|m| m.trim().parse::<u8>().ok()).filter(|m| (1..=12).contains(m));
    let day = parts.get(2).and_then(|d| d.trim().parse::<u8>().ok()).filter(|d| (1..=31).contains(d));
    Some(TagDate { year, month, day })
}

/// Take the track number part from a "n/total" string
fn number_part(values: Option<Vec<String>>) -> Option<Vec<String>> {
    let values = values?;
    let out: Vec<String> = values.into_iter()
        .map(|v| v.split('/').next().unwrap_or("").trim().to_string())
        .filter(|v| !v.is_empty())
        .collect();
    if out.is_empty() { None } else { Some(out) }
}

/// Take the total part from a "n/total" string
fn total_part(values: Option<Vec<String>>) -> Option<Vec<String>> {
    let values = values?;
    let out: Vec<String> = values.into_iter()
        .filter_map(|v| v.split('/').nth(1).map(|t| t.trim().to_string()))
        .filter(|v| !v.is_empty())
        .collect();
    if out.is_empty() { None } else { Some(out) }
}

/// Read a single Picard field value from tag
fn read_field(tag: &crate::Tag, id: &str) -> Option<Vec<String>> {
    let format = tag.format();
    let t = tag.tag();
    match id {
        "date" => t.get_date().map(|d| vec![format_date(&d)]),
        "bpm" => t.get_field(Field::BPM),
        "genre" => t.get_field(Field::Genre),
        "tracknumber" => number_part(t.get_field(Field::TrackNumber)),
        "totaltracks" => t.get_field(Field::TrackTotal).or_else(|| total_part(t.get_field(Field::TrackNumber))),
        "discnumber" => number_part(t.get_field(Field::DiscNumber)),
        "totaldiscs" => {
            let total = match tag {
                crate::Tag::ID3(id3) => id3.get_disc_total().map(|v| vec![v.to_string()]),
                crate::Tag::MP4(mp4) => mp4.get_disc_total().map(|v| vec![v.to_string()]),
                _ => raw_for(&format, id).and_then(|r| t.get_raw(&r)),
            };
            total.or_else(|| total_part(t.get_field(Field::DiscNumber)))
        }
        "musicbrainz_recordingid" => match tag {
            crate::Tag::ID3(id3) => id3.get_musicbrainz_recording_id().map(|v| vec![v]),
            _ => raw_for(&format, id).and_then(|r| t.get_raw(&r)),
        },
        _ => raw_for(&format, id).and_then(|r| t.get_raw(&r)),
    }
}

/// Read all Picard fields from loaded tag
pub fn read_fields(tag: &crate::Tag) -> Vec<PicardField> {
    let format = tag.format();
    PICARD_FIELDS.iter().map(|(id, name)| {
        let value = read_field(tag, id).unwrap_or_default().join(", ");
        PicardField {
            id: id.to_string(),
            name: name.to_string(),
            value,
            tag: raw_for(&format, id).unwrap_or_default(),
        }
    }).collect()
}

/// Multi-value fields (split input on comma)
fn is_multi_value(id: &str) -> bool {
    matches!(id, "artist" | "albumartist" | "genre" | "releasetype" | "musicbrainz_artistid" | "musicbrainz_albumartistid")
}

/// Convert UI string value to list of tag values
fn split_values(id: &str, value: &str) -> Vec<String> {
    if value.trim().is_empty() {
        return vec![];
    }
    if is_multi_value(id) {
        value.split(", ").map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect()
    } else {
        vec![value.to_string()]
    }
}

/// Remove, then set raw tag (some backends duplicate tags on overwrite)
fn write_raw(tag: &mut crate::Tag, id: &str, values: Vec<String>) {
    let format = tag.format();
    let name = match raw_for(&format, id) {
        Some(n) => n,
        None => return,
    };
    let t = tag.tag_mut();
    t.remove_raw(&name);
    if !values.is_empty() {
        t.set_raw(&name, values, true);
    }
}

/// Write track/disc numbers
fn write_numbers(tag: &mut crate::Tag, is_track: bool, number: Option<String>, total: Option<String>) {
    match tag {
        crate::Tag::ID3(t) => {
            let key = if is_track { "TRCK" } else { "TPOS" };
            t.remove_raw(key);
            let value = match (&number, &total) {
                (Some(n), Some(to)) => format!("{n}/{to}"),
                (Some(n), None) => n.clone(),
                (None, Some(to)) => format!("0/{to}"),
                (None, None) => return,
            };
            t.set_raw(key, vec![value], true);
        }
        crate::Tag::MP4(t) => {
            let n = number.and_then(|v| v.trim().parse::<u16>().ok());
            let to = total.and_then(|v| v.trim().parse::<u16>().ok());
            if is_track {
                t.set_picard_track(n, to);
            } else {
                t.set_picard_disc(n, to);
            }
        }
        crate::Tag::FLAC(t) => {
            write_vorbis_numbers(t, is_track, number, total);
        }
        crate::Tag::Vorbis(t) => {
            write_vorbis_numbers(t, is_track, number, total);
        }
    }
}

/// Write Vorbis-style numbers with TagImpl
fn write_vorbis_numbers(tag: &mut dyn TagImpl, is_track: bool, number: Option<String>, total: Option<String>) {
    let number_key = if is_track { "TRACKNUMBER" } else { "DISCNUMBER" };
    let total_key = if is_track { "TRACKTOTAL" } else { "DISCTOTAL" };
    match number {
        Some(n) => {
            tag.remove_raw(number_key);
            tag.set_raw(number_key, vec![n], true);
        }
        None => tag.remove_raw(number_key),
    }
    match total {
        Some(to) => {
            tag.remove_raw(total_key);
            tag.set_raw(total_key, vec![to], true);
        }
        None => tag.remove_raw(total_key),
    }
}

/// Apply Picard metadata changes to tag
pub fn apply_fields(tag: &mut crate::Tag, changes: &HashMap<String, String>) -> Result<(), Error> {
    if changes.is_empty() {
        return Ok(());
    }
    let format = tag.format();

    // Track numbers (number and total need to be combined)
    if changes.contains_key("tracknumber") || changes.contains_key("totaltracks") {
        let number = match changes.get("tracknumber") {
            Some(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
            None => read_field(tag, "tracknumber").and_then(|v| v.first().cloned()),
        };
        let total = match changes.get("totaltracks") {
            Some(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
            None => read_field(tag, "totaltracks").and_then(|v| v.first().cloned()),
        };
        write_numbers(tag, true, number, total);
    }

    // Disc numbers
    if changes.contains_key("discnumber") || changes.contains_key("totaldiscs") {
        let number = match changes.get("discnumber") {
            Some(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
            None => read_field(tag, "discnumber").and_then(|v| v.first().cloned()),
        };
        let total = match changes.get("totaldiscs") {
            Some(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
            None => read_field(tag, "totaldiscs").and_then(|v| v.first().cloned()),
        };
        write_numbers(tag, false, number, total);
    }

    for (id, value) in changes {
        if matches!(id.as_str(), "tracknumber" | "totaltracks" | "discnumber" | "totaldiscs") {
            continue;
        }
        let values = split_values(id, value);
        match id.as_str() {
            "bpm" => {
                tag.tag_mut().set_field(Field::BPM, values, true);
            }
            "date" => {
                if values.is_empty() {
                    match tag {
                        crate::Tag::ID3(t) => {
                            t.remove_raw("TDRC");
                            t.remove_raw("TYER");
                            t.remove_raw("TDAT");
                        }
                        _ => {
                            if let Some(name) = raw_for(&format, id) {
                                tag.tag_mut().remove_raw(&name);
                            }
                        }
                    }
                } else if let Some(date) = parse_date(&values[0]) {
                    tag.tag_mut().set_date(&date, true);
                }
            }
            "musicbrainz_recordingid" => match tag {
                crate::Tag::ID3(t) => {
                    t.set_musicbrainz_recording_id(values.first().map(|v| v.as_str()));
                }
                _ => {
                    write_raw(tag, id, values);
                }
            },
            _ => {
                write_raw(tag, id, values);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn parse_dates() {
        let d = parse_date("2025-06-06").unwrap();
        assert_eq!((d.year, d.month, d.day), (2025, Some(6), Some(6)));
        let d = parse_date("1999").unwrap();
        assert_eq!((d.year, d.month, d.day), (1999, None, None));
        assert!(parse_date("not a date").is_none());
    }

    #[test]
    pub fn split_field_values() {
        assert_eq!(split_values("genre", "Pop, Rock"), vec!["Pop", "Rock"]);
        assert_eq!(split_values("title", "Hello, World"), vec!["Hello, World"]);
        assert!(split_values("artist", "  ").is_empty());
    }
}
