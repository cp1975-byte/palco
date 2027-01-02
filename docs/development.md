# Building Palco, and how it is made

**English** · [Português (Portugal)](development.pt-PT.md) · [Español](development.es.md)

The app itself is explained in the [README](../README.md).

## Importing

Songs ▸ import (or Utilities ▸ import folder) takes files from other songbook apps and turns
each song into a new song: ChordPro (`.cho`, `.chordpro`, `.chopro`, `.pro`, several songs per
file), OnSong (`.onsong`), OpenSong songs, sets and `.osb` backups, SongbookPro backups
(`.sbp`, `.sbpbackup`, with their sets and folders), ZIPs of song files and Palco packages.
A PDF songbook is read song by song — title, artist, key, capo, tempo, sections, lyrics and the
chords placed over the right syllables — and each song is added in order. Scanned PDFs and
music notation stay as sheet music.

## Languages

The app opens in English. Utilities (gear button) ▸ Language switches between English,
Português (Portugal), Français and Español. All interface text lives in
`src/i18n/strings.tsv` — one line per text: Portuguese (as written in the code), English,
French, Spanish, separated by tabs. To add a language, add a column there and its name to
`LANGUAGES` in `src/i18n.rs`. In the code, `tr("…")` translates a text and `crate::tf!("…{n}…")`
translates a `format!` template.

## License

MIT — see `LICENSE`. Palco is an independent project, not affiliated with any other songbook app;
it reads common file formats (ChordPro, `.onsong` text, OpenSong songs) so libraries can be brought over.

## Desktop (used for checks)

    cargo build
    ./target/debug/palco                         # normal start
    ./target/debug/palco --screenshot out.png    # draw ~120 frames, save the window, exit
    PALCO_LANG=fr ./target/debug/palco           # start in another language (en, pt, fr, es)
    ./target/debug/palco --open songs            # start on a screen (songs, sets, style, playback, tuner, diagrams,
                                                 # tones, trash, history, flow, restore, web, drawing, folder, folderpick, bandset, ...)
                                                 # groups, artist, files, band, midi, cloud, projector,
                                                 # replace, usage, cavaquinho, solfege, profiles,
                                                 # lyricsonly, chordsonly, sectioncolors, tunerguitar, stage, stage2;
                                                 # with --screenshot also: page2, fitpage, sheet, sheethalf
                                                 # (sheet/sheethalf print the current song to PDF and show it as sheet music)

Songs are stored in the user data folder (`Palco/library.json`); exports ask where to save, starting in `Documents/Palco`.

## Android

The same crate builds as an Android library (`android_main` in `src/lib.rs`, eframe with
`android-native-activity`). A ready APK (Android 8+; 64-bit ARM, 32-bit ARM and x86_64 inside) is attached to each GitHub release,
signed with a test key: copy it to the phone and allow "install unknown apps".

Rebuild (tools installed on this machine in the user folder: SDK/NDK in `~/Android/Sdk`,
Java for signing in `~/.local/palco-tools/jre`):

    export ANDROID_HOME=~/Android/Sdk ANDROID_NDK_ROOT=~/Android/Sdk/ndk/27.3
    export PATH=~/.local/palco-tools/jre/bin:$PATH
    export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
    cargo apk build --lib --release        # -> target/release/apk/palco.apk

Android draws with wgpu (Vulkan / OpenGL ES). Tested on an Android 13 tablet emulator (1280×800):
opens, draws, keeps clear of the taskbar, taps work. A crash on start is logged to `adb logcat -s Palco`
and to `last-error.txt` in the app's private folder.

Typing: the system keyboard is routed through a tiny Java helper (`android/Ime.java`) so
letters like ç, ã and é work. `android/Web.java` opens pages that refuse apps (Cifra Club) in a
hidden browser with ads blocked. `android/Files.java` opens the system file picker, "save as",
share sheet and print dialog; `android/Midi.java` talks to USB and Bluetooth MIDI devices. Their compiled form `android/palco-ime.dex` is checked in; after
changing a Java file run `android/build-dex.sh` (needs Java and the Eclipse compiler jar in
`~/.local/palco-tools/ecj`).

The tuner needs the microphone permission (declared in the manifest; allow it in the
phone's app settings if it is not asked for).

`.github/workflows/android.yml` checks the app in an emulator and, for a version tag, builds the signed `.apk` and attaches it to
the release. For that the repository needs the secret `ANDROID_KEYSTORE`: the key file in base64 (`base64 -w0 ~/.android/debug.keystore`),
and `ANDROID_KEYSTORE_PASSWORD` when the password is not `android`. It must be the key of the earlier versions, or phones refuse the update.

Updates (`src/renew.rs`): the app reads the list of releases, downloads the file for its system and uses it only when its SHA-256 is
the one GitHub gives. `palco --update` does the same without the window; `packaging/*/check-update.*` test it on each system.

## Mac

    ./packaging/apple/make-mac.sh                # -> dist/Palco-<version>-mac.dmg

Runs on a Mac with Xcode, Rust and cmake, and makes one app for both kinds of processor. `cargo build
--no-default-features --features metal` builds just the program. There is no paid Apple account behind the
published one, so macOS asks for a confirmation the first time (System Settings ▸ Privacy & Security ▸
"Open Anyway"; the steps are in the `.dmg`).

## iPhone and iPad

    ./packaging/apple/make-ios.sh                # -> dist/Palco-<version>-iphone-ipad.ipa
    ./packaging/apple/make-ios.sh sim            # -> dist/sim/Palco.app, for the simulator
    ./packaging/apple/check-sync.sh <Mac program>   # a real sync between the Mac and the simulator

Apple only lets in apps signed by someone's Apple ID, and the `.ipa` carries no signature. Install it with
[AltStore](https://altstore.io) or [Sideloadly](https://sideloadly.io), from a Windows PC or a Mac, with your own Apple ID:
with a free one it has to be renewed every 7 days. Every step is in [iphone.md](iphone.md). TestFlight and the App Store need a paid Apple developer account.

Drawn with wgpu (Metal). What only the system can do is in `apple/PalcoApple.m` (shared with the Mac), called from
`src/apple.rs`. An app may not use broadcasts on an iPhone without a permission from Apple, so devices are found by
asking each address of the network (UDP 48733, `ask_around` in `src/app/connect.rs`).
`.github/workflows/apple.yml` builds both on GitHub's Macs, opens the app in the simulators and syncs a Mac with an iPhone.

## Web version

    ./packaging/web/make-web.sh                  # -> dist/web, to put on any https site
    python3 -m http.server -d dist/web 8000      # try it: http://localhost:8000

Needs Rust with the `wasm32-unknown-unknown` target, clang, python3 with Pillow and `wasm-bindgen-cli`. It is the same
program in a page (WebGL): `src/web.rs` and `web/palco.js` talk to the browser, `src/os.rs` stands in for files, and the
library is kept in the browser of that device (IndexedDB); nothing is sent anywhere. `.github/workflows/web.yml` builds it,
uses it in WebKit and Chrome, opens it in Safari on a simulated iPhone, and, for each version, puts it in the `gh-pages` branch.

## Computer: AI Studio and sync

The AI Studio runs only on the computer. On first use it downloads three models into
`~/.local/share/Palco/modelos` (about 650 MB): MDX-Net "Voc_FT" (voice separation, run with ONNX Runtime),
Whisper large-v3-turbo (words, run with whisper.cpp) and ChordMini's BTC chord model
([ChordMini](https://github.com/ptnghia-j/ChordMini), MIT, turned into ONNX and kept on this project's
releases; its input, a constant-Q spectrum like librosa's, is worked out in Rust). Everything then works offline.
Links are fetched with [yt-dlp](https://github.com/yt-dlp/yt-dlp) and, for YouTube, [Deno](https://deno.com) (both downloaded on first use). Spotify tracks are fetched with [spotDL](https://github.com/spotDL/spotify-downloader), which takes the audio of the matching track from YouTube Music, and [FFmpeg](https://ffmpeg.org) (about 170 MB on first use). Only use
recordings you have the right to use.

    ./target/release/palco --analyse song.mp3 [models folder] [language]   # chart without the window

Sync between devices: the computer listens on TCP port 48732 and announces itself on UDP 48730
(the same beacon port as the band link); it also answers on UDP 48733 whoever asks for computers. The tablet sends its library; the computer merges it with
what both had at the last sync (three-way) and both keep the result.

Graphics card: the normal build (`gpu` is on by default) runs Whisper on the graphics card through Vulkan and the voice
separation through ONNX Runtime's WebGPU provider (Dawn, BSD-3-Clause; `libwebgpu_dawn.so` /
`webgpu_dawn.dll` must sit next to the program). Both fall back to the processor; `PALCO_GPU=off`
forces it, `PALCO_TIMES=1` prints how long each stage takes. Building it needs the Vulkan SDK (`VULKAN_SDK`) and
libclang (`LIBCLANG_PATH`) for the whisper.cpp bindings; `cargo build --no-default-features`
builds without it. Recent SDKs' `glslc` refuse one of whisper.cpp's shaders when optimising; compile
that shader without `-O`, drop the repeated `OpExecutionMode … RoundingModeRTE` and run `spirv-opt -O`.

Linux package: `packaging/linux/make-package.sh` → `dist/palco-<version>-linux-x86_64.tar.gz`
(program, graphics-card library, icon, menu entry, `install.sh` for the user's own folder). The script builds
whisper.cpp for any PC with AVX2 (`GGML_NATIVE=OFF`) in its own target folder.
`packaging/linux/make-packages.sh` makes all the Linux packages (.deb, .rpm, .AppImage, Arch, .tar.gz).
Windows: `.github/workflows/build.yml` builds `palco.exe` on GitHub's Windows machines and the installer
with Inno Setup (`packaging/windows/palco.iss`); it also runs the tests on every push.

## Linux sound

The desktop build needs the ALSA development package (`sudo apt install libasound2-dev pkg-config`
on Debian/Ubuntu).

Live check of the internet import (needs network): `cargo test --lib live_ -- --ignored --nocapture`.

## Credits

- AI Studio, downloaded when first used (not part of this repository): [whisper.cpp](https://github.com/ggerganov/whisper.cpp) (MIT) with OpenAI Whisper weights (MIT); [ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT) with [Dawn](https://dawn.googlesource.com/dawn) for the graphics card (BSD-3-Clause, shipped with the computer version); the MDX-Net vocal model from [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) (MIT); [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense); [Deno](https://github.com/denoland/deno) (MIT); [spotDL](https://github.com/spotDL/spotify-downloader) (MIT); [FFmpeg](https://ffmpeg.org) (GPL/LGPL, run as a separate program).
- Backups from other apps are read with [SQLite](https://sqlite.org) (public domain) through [rusqlite](https://github.com/rusqlite/rusqlite) (MIT).
- [Inter](https://github.com/rsms/inter) typeface by The Inter Project Authors, under the SIL Open Font License 1.1 (`assets/fonts/Inter-LICENSE.txt`).
