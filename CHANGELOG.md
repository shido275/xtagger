# 1.9.5
**(29.12.2026)**

### Mobile:
- Smoother touch scrolling: inner scroll areas (track list, dialogs, drawers, menus, mood and genre bars, tag editor panes) now stop a pan at their edges instead of moving the page behind, and the page container stays at the visible screen height
- Pages now open at the top of the screen in the touch layout
- Quick Tag: the track list scrolls to the selected tile, and returns to the top when the search text or sort order changes
- Quick Tag: touch tiles now set their own height instead of a fixed 116px wrapper, so tall tiles no longer overlap; the browser skips drawing tiles far off screen
- Quick Tag: fixed the touch tile layout where the rating stars overlapped the genre and year text
- Auto Tagger: the step panel grows with its content and the page scrolls as one page
- Dialogs now fit inside the visible screen height


# 1.9.4
**(24.12.2026)**

### Mobile:
- Reworked the layout for phones and tablets: two-row header with a swipeable tab bar, drawers that open over the screen, safe-area padding for edge-to-edge screens
- Quick Tag: full tile cards, a one-row scrolling sort bar, Files and Custom tags buttons, a folder picker on the empty screen, and a two-column tile grid on tablets
- Quick Tag: the player bar is split into a play and title row and a waveform row on phones
- Edit Tags: one pane at a time with a "Files" back bar; fields stack with the label above the value
- Renamer, Audio Features, Auto Tagger, Home, Settings and all dialogs fit phone screens; inputs use 16px text and buttons have larger touch targets
- Fixed the app using an insecure WebSocket address on HTTPS pages
- Narrow browser windows now use the mobile layout instead of the "window too small" warning


# 1.9.3
**(24.12.2026)**

### Mobile:
- Fixed the Android app not starting in 1.9.2: the built-in engine library needs the C++ runtime (`libc++_shared.so`), which the APK now ships; the engine also links it directly
- Fixed the built-in engine not using the music folder when file access is granted after the first start
- Fixed the app trying an old engine address when the engine fails to start; it now shows the error screen
- Android: the file access screen and link buttons now open on the UI thread


# 1.9.2
**(24.12.2026)**

### Edit Tags:
- Added "Submit to MusicBrainz": send the ISRC, genre tags and the release barcode from the edited file to MusicBrainz
- Uses a MusicBrainz account with an application token (HTTP Digest login); tags are added as upvotes, ISRCs and barcodes go to the edit queue

### Mobile:
- Added standalone mode: the Android and iOS apps can run the XTagger engine on the device, without a computer
- Added a first-start choice between "Use on this device" and "Connect to a server"; the connection button switches modes later
- Android: the app asks for file access so it can tag music in the Music folder
- iOS: the app folder is shown in the Files app; put music there to tag it on the device
- Links open in the system browser and audio plays in the app on phones

### Engine:
- Added `crates/onetagger-mobile` (engine core) with `crates/onetagger-mobile-android` (JNI library) and `crates/onetagger-mobile-ios` (C library) wrappers
- Added `onetagger_ui::start_in_background` to start the server on 127.0.0.1 on a chosen port
- On phones the folder browser starts in the app's music folder, and the folder tree stops at folders the app cannot read
- The audio player no longer crashes when there is no audio output


# 1.9.1
**(23.12.2026)**

### Release and packaging:
- Added the Release workflow (`.github/workflows/release.yml`): a `v*` tag builds the Windows installer, macOS DMG, Linux packages (deb, rpm, AppImage, flatpak, tar.gz), Android APK and AAB, an unsigned iOS IPA and `SHA256SUMS.txt`, and attaches them to one GitHub release
- Added Flowstate-style version numbering (`scripts/next-version.js`, `scripts/set-version.js`): releases move 1.9.0 -> v1.9.1, v1.9.2 ... and carry at ten (1.9.9 -> 2.0.0)
- Added the `giv it` codephrase release flow (see README and AGENTS.md)

### Mobile:
- Added Android and iOS apps with Capacitor
- The mobile app connects to an XTagger server on the local network (`xtagger --expose` or `xtagger-cli server --expose`)
- Added a server button and a first-start connect screen to the mobile app


# 1.9.0
**(22.12.2026)**

### XTagger:
- Rebranded the app as XTagger, a fork of OneTagger
- New logo and app icons: the black circle back is now shaped like an X
- New XTAGGER wordmark on the home screen and in the header
- New app name, window title, installer, app bundles and file names
- Desktop app is now `xtagger`, command line tool is now `xtagger-cli`
- New app data folder and log file (`xtagger.log`)
- Update check now uses the GitHub releases of shido275/xtagger
- Home screen and README now state that XTagger is a fork of OneTagger
- OneTagger credits and license are kept

### Compatibility:
- The `1T_TAGGEDDATE` tag and the custom platform format stay compatible with OneTagger
- XTagger uses a new data folder. Copy `settings.json` and the `platforms` folder from OneTagger to keep your settings and custom platforms


# 1.8.0
**(22.12.2026)**

### Auto Tag:
- Added LRCLIB platform for synced and unsynced lyrics
- LRCLIB works in Auto Tag, Manual Tag and Quick Tag

### Edit Tags:
- New Picard metadata panel with Picard tag names for ID3, Vorbis and MP4
- MusicBrainz lookup in Edit Tags
- Search MusicBrainz recordings and pick a release
- Load title, artist, album, dates, genres, label, catalog number, barcode, ISRC and MusicBrainz IDs
- Load front cover art from the Cover Art Archive
- New fields: ASIN, script, media, release status, release type, release country, AcoustID, original date, lyrics, composer, lyricist, conductor, key and BPM

### Other:
- Various bug fixes and improvements


# 1.7.0
**(03.08.2023)**

### Auto Tag:
- Updated Beatport to support the new site
- Improved match rates
- Selectable overwrite
- Internal refactor to how tags work
- Explicit tag
- BPMSupreme > Latino

### Quick Tag:
- **Multiple files mode**
- Thin view mode
- External player support

### Renamer:
- Fixed input updating
- BPM in MP4

### Other:
- Various bug fixes and improvements in all sections


# 1.6.0
**(14.04.2023)**

### OneTagger:
- Support for WAV (ID3) and OGG files

### Auto Tag:
- **Android version**
- Added Bandcamp
- Added Musixmatch
- Added Deezer
- Lyrics support
- Logging in custom platforms
- Stop button
- Better platform info (supported tags, whether auth is required)
- Profiles (multiple configurations)

### Other
- Many bug fixes in all sections
- Dropped dependency on libsndfile, so compilling 1T should be less painful and more portable


# 1.5.1
**(31.10.2022)**

### OneTagger:
- Older MacOS warning and server version restart

### Auto Tag:
- HOTFIX: Make sure the Move files feature is more safe


# 1.5.0
**(14.10.2022)**

### OneTagger:
- **Rewrite entire frontend to Vue3 + Typescript**

### Auto Tag:
- Only write year
- Track/disc number/total tags
- BPMSupreme, iTunes improvements
- Tag each track using multiple platforms
- Merging styles and genres fixes
- Regex title cleanup
- Move failed/successful files

### Audio Features:
- Spofiy rate limits
- Bug fixes

### Quick Tag:
- List of failed files with reasons


# 1.4.0
**(20.04.2022)**

### OneTagger:
- Added Auto Rename tab (rename your files by to your tags)
- CLI version

### Auto Tag:
- Internal platform system redesign
- Custom platforms support (https://github.com/Marekkon5/onetagger-platform-template/)
- Update Spotify implementation
- Improved match rates, less skipped files
- Various minor platform fixes
- Added reason of failure into status list

### Quick Tag:
- Redesign
- Sorting
- Multiple genres
- File browser
- Subgenres


### Other:
- Windows install to registry
- New logging system
- Split to bunch of different crates
- Minor improvements and bug fixes


# 1.3.0:
**(18.11.2021)**

### Auto Tag:
 - Match by exact ID for Discogs, Beatport
 - Filename template fixes
 - Duration tag
 - `VINYLTRACK` Tag for Discogs
 - Discogs now faster for smaller batches
 - Album artist tag
 - iTunes, Musicbrainz, Beatsource and Spotify support
 - Beatport subgenres, more tags
 - Meta tag
 - Remixer tag
 - Track number tag
 - ISRC tag
 - Shazam to find songs without tag and filename parsing
 - Filter in status page

### Audio Features:
 - Added popularity tag
 - Renamed danceability value to `dance-high, dance-med, dance-low`

### Quick Tag:
 - Internal rewrite, cleaner code, more stable
 - Search and filter

### Tag Editor:
 - CTRL + S
 - Filtering
 - Refactored some code

### Other:
 - General UI improvements
 - Windows: Replace CEF with webview2 - smaller install sizes, more portable.
 - `--expose` command line option to make the server listen on 0.0.0.0
 - Updated dependencies
 - Bug fixes
 - .mp4 Extension support


# 1.2.1:
**(03.07.2021)**

### Auto Tagger
- Fixed bug in 1.2.0 causing Beatport and Traxsource having low match rate

### Other
- Added more info to logs for debugging
- Fixed path pickers not opening with bad path


# 1.2.0
**(02.07.2021)**

### Shared:
- Added M3U playlist support with drag and drop

### Auto Tag:
- Added catalog number, track ID, release ID, version, URL tags
- Added duration matching (WARNING: strict, should be used only in specific situations)
- Tag files without metadata (using filename with custom templates)
- Single page design changes
- Improved matching rates, bug fixes

### Quick Tag:
- Option to load recursively

### Tag Editor:
- Minor design changes

### Other
- Benchmark mode (for testing / debugging purproses, can be ran with `--benchmark` command line argument)
- If you specify path as command line argument, it will be automatically prefilled.



# 1.1.0
**(31.05.2021)**

### Shared:
- Added MP4/M4A support

### Auto Tag:
- Redesign
- Better status page
- Single page setup (enable in settings)
- Camelot key notation
- Juno Download is single thread now
- Bug fixes and improvements related to matching

### Audio Features:
- Fix searching in some edge cases
- Cache Spotify token

### Quick Tag:
- Player UI improvements
- Autosave, Autoplay (can be enabled in settings)
- Bug fixes

## **WARNING: Due to many breaking changes, SETTINGS WILL BE RESET TO DEFAULT. This will hopefully not happen in future again. Sorry for the inconvenience.**



# 1.0.0
**(13.05.2021)**

First public release
