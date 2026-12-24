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
</p>

<hr>

Cross-platform music tagger for DJs, written in Rust, Vue.js and Quasar.

## Features

- **Auto Tag** from Beatport, Traxsource, Juno Download, Discogs, MusicBrainz, Spotify, iTunes, Beatsource, BPMSupreme, Bandcamp, Deezer, Musixmatch and LRCLIB.
- **Lyrics** (synced and unsynced) from Musixmatch and LRCLIB in Auto Tag, Manual Tag and Quick Tag.
- **Edit Tags** with a Picard-style metadata panel. It writes tag names that match MusicBrainz Picard for ID3, Vorbis and MP4 files.
- **MusicBrainz lookup** in Edit Tags: search recordings, pick a release, load tags and fetch the front cover from the Cover Art Archive.
- **Submit to MusicBrainz** in Edit Tags: send ISRCs, genre tags and the release barcode from the file to MusicBrainz with your MusicBrainz account and application token.
- **Audio Features** from Spotify, based on ISRC or exact match.
- **Quick Tag** for fast keyboard tagging of energy, mood, genre and your own tags. Manual Tag finds metadata per track.
- **Auto Rename** with filename templates.
- **Command line** tool: `xtagger-cli`.
- Supports MP3, AIFF, FLAC, M4A (AAC, ALAC), WAV and OGG.

The Edit Tags panel uses Picard tag names and a MusicBrainz lookup. It is not a full replacement for the MusicBrainz Picard app.

## Installing

Every release on the [releases page](https://github.com/shido275/xtagger/releases) carries the same app for each platform:

| Platform | Download |
| --- | --- |
| Windows | `XTagger-Setup-<version>.exe` installer, `XTagger-<version>-windows-x64-portable.exe`, `XTagger-<version>-windows-x64-cli.exe` |
| macOS | `XTagger-<version>-universal.dmg` (Intel and Apple silicon), `XTagger-<version>-macos-universal-cli.zip` |
| Linux | `XTagger-<version>-amd64.deb`, `XTagger-<version>-x86_64.rpm`, `XTagger-<version>-x86_64.AppImage`, `XTagger-<version>-x86_64.flatpak`, `XTagger-<version>-linux-x86_64.tar.gz` |
| Android | `XTagger-<version>.apk`, `XTagger-<version>.aab` |
| iOS | `XTagger-<version>-unsigned.ipa` |

`SHA256SUMS.txt` sits beside every download. If a release has no files, get the build artifacts from the workflows or build from source.

Install notes:

- Windows may show a SmartScreen warning because the installer is not code signed. Choose **More info > Run anyway**.
- The macOS app is ad-hoc signed and not notarized. On the first start, right-click the app and choose **Open**.
- If the AppImage does not start on a system without FUSE 2, run it with `--appimage-extract-and-run`.

## Notes for OneTagger users

- XTagger uses its own app data folder, settings file and log file (`xtagger.log`).
- To keep your OneTagger settings and custom platforms, copy `settings.json` and the `platforms` folder from the OneTagger data folder to the XTagger data folder. You can find the XTagger data folder in the app under **Dev Tools > Data Directory**.
- The `1T_TAGGEDDATE` tag and the custom platform format stay compatible with OneTagger.

## Mobile app

The Android and iOS builds are [Capacitor](https://capacitorjs.com) shells around the same XTagger web UI. The app has two modes. Pick one on first start; the connection button in the header changes the mode later.

- **On this device (standalone)**: the app runs the full XTagger engine on the phone (127.0.0.1). No computer is needed. On Android, grant file access when the app asks (the system screen opens: allow access to all files), then tag music in your `Music` folder. On iOS, put music in the XTagger folder in the Files app (On My iPhone > XTagger) and tag it there.
- **Server**: the app connects to XTagger on your computer over the local network. Start XTagger on the computer with:

```
xtagger --expose              # desktop app, server on 0.0.0.0:36913
xtagger-cli server --expose   # command line server
```

Enter the computer's address (for example `http://192.168.1.20:36913`). Both devices must be on the same network.

In standalone mode the phone does the tagging and plays audio in the app. Spotify login in Audio features needs the browser callback on a computer, so use server mode for Spotify.

- Android release builds use the upload key from the repository secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD` when they are set. `ANDROID_KEYSTORE_TYPE` is optional: `PKCS12` (the default) or `JKS`. If `ANDROID_KEYSTORE_BASE64` is set without the password and alias, the release fails. Without a keystore, the APK and AAB are signed with the Android debug key, so they still install.
- The iOS `.ipa` is unsigned; sign it with your own Apple ID before installing.

## Cutting a release

The codephrase for a release is **`giv it`**. When it appears, cut the next version in order and publish it. Do not ask which number comes next. The version ladder matches the author's Flowstate project: the last digit goes up by one, carries into the minor at ten, and carries into the major after `9.9.9`.

| Current | Next |
| --- | --- |
| `1.9.0` | `1.9.1` |
| `1.9.9` | `2.0.0` |

`node scripts/next-version.js` prints what the ladder produces from `client/package.json`; `node scripts/set-version.js next` writes it into `client/package.json`, the three `Cargo.toml` files, `Cargo.lock`, `assets/installer.nsi` and the iOS project defaults. A release is the tag push:

```sh
node scripts/set-version.js next
# update CHANGELOG.md
git commit -am "Release $(node scripts/next-version.js --current)"
git tag "v$(node scripts/next-version.js --current)"
git push origin master --tags
```

The tag run of `.github/workflows/release.yml` publishes one GitHub release titled `v<version>` with `XTagger-Setup-<version>.exe`, the portable Windows app and CLI, `XTagger-<version>-universal.dmg`, the macOS CLI zip, `XTagger-<version>-amd64.deb`, `XTagger-<version>-x86_64.rpm`, `XTagger-<version>-x86_64.AppImage`, `XTagger-<version>-x86_64.flatpak`, `XTagger-<version>-linux-x86_64.tar.gz`, `XTagger-<version>.apk`, `XTagger-<version>.aab`, `XTagger-<version>-unsigned.ipa` and `SHA256SUMS.txt`.

A manual run of `release.yml` (`workflow_dispatch`) builds all jobs and keeps them as run artifacts without publishing or creating a release.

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
