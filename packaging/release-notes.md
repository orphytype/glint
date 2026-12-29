Glint 0.20.2 fixes the Windows startup issue from 0.20.1, adds Windows taskbar hover playback controls, updates RUNE, and refines release notes, album dates, and home cover sizing.

New:

- Added Windows taskbar thumbnail toolbar controls (shuffle, dislike, previous, play/pause, next, like, repeat) shown when hovering the Glint icon on the taskbar.
- Added a Home cover size setting (Small, Medium, Large) in native Android Settings under Appearance.

Changed:

- Updated RUNE to `2b514e3`.
- What's New dialogs and in-app update cards across RUNE and native Android now parse `packaging/release-notes.md` and GitHub release notes directly into structured sections with bullets, without separate hardcoded Russian text.
- Reduced the default Home cover size slightly on native Android to better match the RUNE mobile layout.

Fixed:

- Fixed Windows builds in 0.20.1 failing to create a main window and staying only in the system tray by enabling Rune's `dx12-backend` feature.
- Fixed album and upcoming release dates in native Android displaying raw ISO strings like `2026-12-25` instead of localized dates like `25 декабря 2026` or `25 December 2026`.

Which file to download:

- **Android (RUNE)**: `Glint-0.20.2-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.20.2-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.20.2-windows-x64-setup.exe` or `Glint-0.20.2-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.20.2-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
