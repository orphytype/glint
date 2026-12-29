<div align="center">

<img src="assets/glint.png" width="108" alt="Glint">

# Glint

An unofficial Yandex Music client for Windows, macOS, Linux and Android.

<img src="assets/readme/header-flourish.svg" width="760" alt="">

<p>
  <a href="https://github.com/orphytype/glint/releases/latest"><img src="https://img.shields.io/github/v/release/orphytype/glint?style=for-the-badge&label=release&color=1f232b&labelColor=14171d" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-1f232b?style=for-the-badge&labelColor=14171d" alt="GPL-3.0 license"></a>
  <a href="https://discord.gg/HGjrXNT9F2"><img src="https://img.shields.io/badge/Discord-Join-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=14171d" alt="Discord community"></a>
  <a href="https://pay.cloudtips.ru/p/4516ec71"><img src="https://img.shields.io/badge/Support-CloudTips-2B7FFF?style=for-the-badge&logo=githubsponsors&logoColor=white&labelColor=14171d" alt="Support on CloudTips"></a>
</p>

<p>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows-Download%20.exe-0078D4?style=for-the-badge&logo=windows11&logoColor=white&labelColor=14171d" alt="Download for Windows"></a>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-macos-arm64.dmg"><img src="https://img.shields.io/badge/macOS%20(ARM64)-Download%20.dmg-333945?style=for-the-badge&logo=apple&logoColor=white&labelColor=14171d" alt="Download for macOS Apple Silicon"></a>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-macos-x86_64.dmg"><img src="https://img.shields.io/badge/macOS%20(Intel)-Download%20.dmg-333945?style=for-the-badge&logo=apple&logoColor=white&labelColor=14171d" alt="Download for macOS Intel"></a>
  <a href="https://github.com/orphytype/glint/releases/latest"><img src="https://img.shields.io/badge/Linux-AppImage%20%2F%20deb%20%2F%20rpm-D99B00?style=for-the-badge&logo=linux&logoColor=white&labelColor=14171d" alt="Download for Linux"></a>
</p>

<p>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-android-arm64-v8a.apk"><img src="https://img.shields.io/badge/Android%20(RUNE)-Download%20.apk-2E9E5B?style=for-the-badge&logo=android&logoColor=white&labelColor=14171d" alt="Download Android RUNE APK"></a>
  <a href="https://github.com/orphytype/glint/releases/latest/download/Glint-0.20.3-android-native.apk"><img src="https://img.shields.io/badge/Android%20Native%20(Exp)-3.7%20MB%20.apk-7F52FF?style=for-the-badge&logo=kotlin&logoColor=white&labelColor=14171d" alt="Download Experimental Native Android APK"></a>
</p>

<br>

<img src="assets/readme/home.webp" width="880" alt="Glint home screen with the fluted-glass My Wave stage">

<p><sub>Home stage with the fluted-glass wave shader, quick station wheel and frosted transport controls.</sub></p>

</div>

<p align="center"><img src="assets/readme/divider-wave.svg" width="820" alt=""></p>

## Focus player and synced lyrics

<div align="center">

<img src="assets/readme/player.webp" width="880" alt="Focus player with word-synced lyrics and floating glass dock">

<p><sub>Word-by-word and line-synced lyrics over a cover-tinted stage with a floating glass dock and waveform seek bar.</sub></p>

</div>

<p align="center"><img src="assets/readme/divider-fluted.svg" width="820" alt=""></p>

## What it does

- **Playback and My Wave**: plays tracks, albums, playlists, editorial charts, and My Wave stations by track, artist, release, mood, or collection.
- **Synced lyrics**: shows line-synced and word-synced lyrics from Yandex Music, LRCLIB, and optional lrc.red, with intro count-in dots and lyricist credits.
- **Offline downloads**: saves tracks in Saver, Balanced, or Lossless (FLAC) quality with embedded ID3 or Vorbis/FLAC tags and cover art. Includes a dedicated downloads manager with search, sort, genre chips, album and artist grouping, and queue retry controls.
- **Audio engine**: runs a custom Rust audio pipeline (`glint-core`) on desktop and RUNE Android with AES-128-CTR stream decryption, a 10-band equaliser, gapless preloading, and a real-time waveform seek bar.
- **Interface and visual modes**: switches between Focus (default) and Classic player layouts, dark and light themes, frosted glass surfaces, fluted-glass wave backgrounds, optional seasonal icons, and responsive phone or tablet layouts.
- **Content controls**: lets you like or dislike tracks and artists, filter out AI-generated tracks, and optionally swap censored tracks via FckCensor.
- **System integration**: connects to Windows SMTC, macOS Now Playing, Linux MPRIS, Android media sessions, desktop tray controls, system share sheets, rebindable keyboard shortcuts, and built-in release updates.

<p align="center"><img src="assets/readme/divider-loop.svg" width="820" alt=""></p>

## Platforms and downloads

Get the latest builds from the [releases page](https://github.com/orphytype/glint/releases/latest) or use the badges at the top of this page.

| Platform | Files | Notes |
|---|---|---|
| **Windows 10 / 11** | `setup.exe` or `portable.zip` (x64, ARM64) | Per-user installer, no admin rights required. |
| **macOS 11+** | `macos-arm64.dmg` (Apple Silicon) or `macos-x86_64.dmg` (Intel) | App is unsigned. On first launch, right-click Glint and choose Open. |
| **Linux** | `.AppImage`, `.deb`, `.rpm`, `.tar.gz` (x86_64, ARM64) | Requires a Vulkan driver and glibc 2.31 or newer. |
| **Android (RUNE)** | `android-arm64-v8a.apk` | Android 8.0+ (ARM64). Full Rust + RUNE client. |
| **Android (Native Exp)** | `android-native.apk` (~3.7 MB) | Experimental Kotlin + Jetpack Compose + Media3 build (`Glint Exp`). Installs alongside the RUNE build. See [android/README.md](android/README.md). |

<p align="center"><img src="assets/readme/divider-wave.svg" width="820" alt=""></p>

## Sign in

Glint never asks for your Yandex password. It authenticates with an OAuth token from your browser.

1. Click **Open Yandex sign-in** and sign in on Yandex.
2. Copy the redirect URL or just the `access_token` value.
3. Paste it into Glint and click **Sign in**.

On Windows, the token is stored with DPAPI in your user data folder. On macOS, Linux, and Android, it is written to a private app-only file (`0600`).

<p align="center"><img src="assets/readme/divider-fluted.svg" width="820" alt=""></p>

## Architecture and building from source

The repository is split into three Rust crates plus an experimental pure-Kotlin Android client:

- `crates/glint-core`: UI-free Yandex Music API client, lyrics providers, FckCensor, AES-128-CTR decryption, audio decoder and 10-band EQ, caching, tags, fuzzy search, and palette extraction.
- `crates/glint-update`: GitHub release checks and platform installers.
- `crates/glint`: RUNE UI, shaders, desktop shell, and Android RUNE shell.
- `android/`: standalone Kotlin + Jetpack Compose + Media3 experimental Android client (`Glint Exp`).

### Desktop (Rust)

Install [rustup](https://rustup.rs); it picks the exact toolchain from `rust-toolchain.toml` (Rust 1.101.0).

- **Windows**: install Visual Studio Build Tools with the "Desktop development with C++" workload.
- **macOS**: install Xcode Command Line Tools (`xcode-select --install`).
- **Debian and Ubuntu**:
  ```bash
  sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev
  ```

Build a release binary:

```bash
git clone https://github.com/orphytype/glint.git
cd glint
cargo build --release --no-default-features
```

The binary lands at `target/release/glint` (`target\release\glint.exe` on Windows). For Android builds, workspace conventions, and contributing guidelines, read [CONTRIBUTING.md](CONTRIBUTING.md) and [android/README.md](android/README.md).

<p align="center"><img src="assets/readme/footer-signoff.svg" width="760" alt=""></p>

<div align="center">

Licensed under [GPL-3.0-only](LICENSE). Third-party notices and bundled font licences are in [NOTICE.md](NOTICE.md).  
Glint is an independent project and is not affiliated with Yandex.

</div>
