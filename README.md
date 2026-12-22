<p align='center'>
    <img alt='XTagger logo' src='https://raw.githubusercontent.com/shido275/xtagger/master/assets/xtagger-logo-github.png'>
</p>
<h1 align='center'>XTagger</h1>
<h2 align='center'>The ultimate cross-platform tagger for DJs</h2>

<p align='center'>
<b>XTagger is a fork of <a href='https://github.com/Marekkon5/onetagger'>OneTagger</a> by Marekkon5.</b>
</p>

<h3 align='center'><b>
<a href='https://github.com/shido275/xtagger/releases/'>Latest Release</a> | <a href='https://github.com/Marekkon5/onetagger'>Original OneTagger</a> | <a href='https://github.com/shido275/xtagger/issues'>Issues</a>
</b></h3>
<br>

<p align='center'>
    <img alt='Version Badge' src='https://img.shields.io/github/v/release/shido275/xtagger?label=Latest%20Release'>
    <img alt='Supported OS' src='https://img.shields.io/badge/OS-Windows%2C%20Mac%20OS%2C%20Linux-orange'>
    <img alt='Build Status' src='https://img.shields.io/github/actions/workflow/status/shido275/xtagger/build.yml?branch=master'>
</p>

<hr>

Cross-platform music tagger for DJs, written in Rust, Vue.js and Quasar.

## Features

- **Auto Tag** from Beatport, Traxsource, Juno Download, Discogs, MusicBrainz, Spotify, iTunes, Beatsource, BPMSupreme, Bandcamp, Deezer, Musixmatch and LRCLIB.
- **Lyrics** (synced and unsynced) from Musixmatch and LRCLIB in Auto Tag, Manual Tag and Quick Tag.
- **Edit Tags** with a Picard-style metadata panel. It writes tag names that match MusicBrainz Picard for ID3, Vorbis and MP4 files.
- **MusicBrainz lookup** in Edit Tags: search recordings, pick a release, load tags and fetch the front cover from the Cover Art Archive.
- **Audio Features** from Spotify, based on ISRC or exact match.
- **Quick Tag** for fast keyboard tagging of energy, mood, genre and your own tags. Manual Tag finds metadata per track.
- **Auto Rename** with filename templates.
- **Command line** tool: `xtagger-cli`.
- Supports MP3, AIFF, FLAC, M4A (AAC, ALAC), WAV and OGG.

The Edit Tags panel uses Picard tag names and a MusicBrainz lookup. It is not a full replacement for the MusicBrainz Picard app.

## Installing

You can download the latest binaries from [releases](https://github.com/shido275/xtagger/releases).

If a release has no files, get the build artifacts from the [Build workflow](https://github.com/shido275/xtagger/actions/workflows/build.yml) or build from source.

## Notes for OneTagger users

- XTagger uses its own app data folder, settings file and log file (`xtagger.log`).
- To keep your OneTagger settings and custom platforms, copy `settings.json` and the `platforms` folder from the OneTagger data folder to the XTagger data folder. You can find the XTagger data folder in the app under **Dev Tools > Data Directory**.
- The `1T_TAGGEDDATE` tag and the custom platform format stay compatible with OneTagger.

## Credits

- [OneTagger](https://github.com/Marekkon5/onetagger) by Marekkon5 - the original project that XTagger is forked from
- Bas Curtiz - original UI design and ideas
- [SongRec](https://github.com/marin-m/SongRec) - Shazam support
- [LRCLIB](https://lrclib.net) - lyrics API
- [MusicBrainz](https://musicbrainz.org) and [Cover Art Archive](https://coverartarchive.org) - metadata and cover art
- Dosis font by Impallari Type (SIL Open Font License)

## Support the original project

OneTagger is made by Marekkon5. You can support the original project on [PayPal](https://paypal.me/marekkon5) or [Patreon](https://www.patreon.com/onetagger).

## Compiling

### Linux & Mac

Install dependencies: [rustup](https://rustup.rs), [node](https://nodejs.org/en/download/package-manager/), [pnpm](https://pnpm.io/installation)

**Install remaining dependencies**
```
sudo apt install -y lld autogen libasound2-dev pkg-config make libssl-dev gcc g++ curl wget git libwebkit2gtk-4.1-dev
```

**Compile UI**
```
cd client
pnpm i
pnpm run build
cd ..
```

**Compile**
```
cargo build --release
```
Output will be in: `target/release/xtagger` and `target/release/xtagger-cli`

### Windows

You need to install dependencies: [rustup](https://rustup.rs), [nodejs](https://nodejs.org/en/download/), [Visual Studio 2019 Build Tools](https://aka.ms/vs/16/release/vs_buildtools.exe), [pnpm](https://pnpm.io/installation)

**Compile UI:**
```
cd client
pnpm i
pnpm run build
cd ..
```

**Compile XTagger:**
```
cargo build --release
```

Output will be inside the `target\release` folder: `xtagger.exe` and `xtagger-cli.exe`.

## License

XTagger is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE).
