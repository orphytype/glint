Glint 0.19.3 introduces a new fluted cut-crystal app icon across all platforms and seasons, redesigns the downloads manager on desktop and Android, adds top Dynamic Island notifications to the native Android client, and updates RUNE.

New:

- Redesigned app icon built around a faceted 4-point fluted crystal star on obsidian across Windows, macOS, Linux, Android (adaptive, round, and Material You monochrome), splash screens, login, and About, with matching winter, spring, summer, and autumn optical variants.
- Top Dynamic Island notification capsule in the native Android client (`Glint Exp`) with spring enter/exit transitions, status icons, swipe-up/sideways dismiss, duplicate toast nudge deduplication, Undo pills, and live download progress.
- Play All and Shuffle buttons, active download banner, per-track queue cancel and retry buttons, and Retry Failed action in the downloads manager on both desktop/RUNE and native Android.

Changed:

- Reworked the downloads manager tabs on desktop, RUNE Android, and native Android so `Tracks` opens first by default, albums and singles merge into `Albums` without duplicates, and `Queue` appears only while downloads are active or failed.
- Queue rows in the native Android downloads manager now show real cover art, track title, and artist names instead of numeric track IDs.
- Anchored desktop notifications above the top-right edge of the Focus player dock instead of dropping to the bottom-right corner of the window.
- Added 8x8 Bayer ordered dithering to the native Android My Wave collection button shader and enlarged the play/pause glyph inside the My Wave banner across both clients.
- Converted Android launcher mipmaps to WebP, reducing the native Android release APK to ~3.7 MB.
- Updated RUNE to `64f2b7c`.

Fixed:

- Fixed cover art falling out of sync with the playing track when swiping or jumping tracks in the native Android player and Home pager.
- Fixed vertical jump and stutter during lyrics scrolling and when the 3-dot intro count-in finishes in the native Android client.
- Fixed the seek time tooltip overlapping the waveform bars and shifting the seek bar and timestamps vertically when pressed in the native Android client.
- Deduplicated tracks, albums, artists, and queue entries in the downloads manager on both desktop and Android.

Which file to download:

- **Android (RUNE)**: `Glint-0.19.3-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.19.3-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.19.3-windows-x64-setup.exe` or `Glint-0.19.3-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.19.3-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
