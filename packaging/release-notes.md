Glint 0.20.0 fixes Android RUNE APK installation, brings smooth lyrics and morphing play loaders across desktop and Android, reworks native Android player gestures, and clarifies in-app updates.

Changed:

- Added a 280 ms grace delay before showing the loading spinner on play/pause buttons across desktop, RUNE Android, and native Android, and replaced the hard swap with a smooth morph between Play/Pause and the spinner.
- Smoothed synced lyrics animations across desktop and RUNE Android to match the native Android client: finer 48-step word karaoke fill, critically damped line and section-header opacity springs across six lines in either direction, smoother 16-segment count-in dots, and instant initial centering on open.
- Reworked the native Android mini-player (`Glint Exp`) to match RUNE: side-by-side previous and next track cards slide in when swiping horizontally without a cramped drag cap, and dragging the mini-player upward opens the full player interactively all the way to the top.
- Lifted the cover art, metadata, seek bar, and controls slightly higher in the native Android Now Playing screen to balance vertical spacing.
- Redesigned the in-app update section in Settings on desktop, RUNE Android, and native Android with clear step-by-step status text, live download progress bars in MB and percent, release notes previews, explicit Android install-permission guidance with automatic resume when returning from Settings, and retry or GitHub fallback buttons on failure.

Fixed:

- Fixed RUNE Android release APKs failing to install on Android 11+ because CI repacking compressed `resources.arsc`. CI now keeps `resources.arsc` and media files uncompressed (`STORED`), 4-byte aligned, and verified with `zipalign` and `apksigner`.
- Fixed album covers freezing halfway between two tracks in the native Android Now Playing and Home pagers when switching tracks externally or returning from another screen.
- Fixed the native Android Now Playing screen briefly bouncing upward when released after swiping down to dismiss.
- Fixed infinite horizontal jitter when dragging the mini-player sideways in the native Android client.

Which file to download:

- **Android (RUNE)**: `Glint-0.20.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.20.0-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.20.0-windows-x64-setup.exe` or `Glint-0.20.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.20.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
