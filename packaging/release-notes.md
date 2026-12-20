Glint 0.16.0 adds audio normalization, crossfade, Discord Rich Presence, offline playback, in-app Android updates, redesigned notifications and loading skeletons, and a touch of New Year atmosphere.

New:

- Added optional EBU R128 loudness normalization (`-14 LUFS`, `-1 dBFS` true-peak ceiling) in Settings -> Playback so tracks play at a consistent volume without clipping.
- Added equal-power track crossfade (`Off`, `2s`, `4s`, `6s`, `8s`, `12s`) in Settings -> Playback with extended prefetching.
- Added a desktop audio output device selector in Settings -> Playback so you can pick a specific output or follow the system default without restarting playback.
- Added native Discord Rich Presence on desktop (Settings -> General -> Integrations) showing the current track, artists, album, cover art, progress timestamps and a Yandex Music link.
- Added Offline mode in Settings -> General -> Integrations for downloaded-only playback without network requests or remote play reports.
- Added a custom cache and downloads folder picker on desktop in Settings -> Storage, with an option to reset back to the default location.
- Added lyrics quote copying: right-click a line on desktop or long-press on mobile to copy it formatted with artist and track title.
- Added keyboard shortcuts for lyrics (`T`), queue (`Q`), shuffle (`S`), repeat (`R`), dislike (`D`), mini player (`Ctrl+M` / `⌘M`), open track album (`A`), Home (`H`) and Settings (`Ctrl+,` / `⌘,`).
- Added in-app APK installation on Android via the system `PackageInstaller` dialog, with automatic cleanup of older downloaded APKs and direct navigation to the "Install unknown apps" permission screen when needed.
- Added Android deep links so opening `music.yandex.ru` or `music.yandex.com` links launches Glint directly to the target track, album, artist or playlist.
- Added horizontal swipe gestures on mobile track rows without interfering with vertical scrolling: swipe right to play next or left to like or unlike, revealing a bouncing action icon with haptic feedback.
- Added Android's native system photo picker when choosing a custom Now Playing background.
- Added a touch of New Year atmosphere, including toggleable winter frost and snowfall shaders in Settings -> General -> Graphics.

Changed:

- Updated the RUNE UI engine to revision `238e875`.
- Redesigned notifications into stacked, Dynamic Island-style toasts with spring enter/exit morphing, duplicate shake feedback and multi-line expansion (downward on phones, upward on desktop). Desktop toasts now sit aligned to the right edge above the player bar without the bottom progress strip.
- Rebuilt loading skeletons with soft gradient bones, full-height hero fades and smooth crossfade transitions into loaded content.
- Removed the static offline status badge from the top bar. When the network drops, playback finishes the current queue and switches to shuffled downloaded tracks with a notification.
- Raised the synced-lyrics focus line on phones by about 15% of the visible lyrics area for easier reading.
- Expanded the collapsed desktop player bar to match the main content width.
- Swapped Like and Dislike controls on desktop Home so Like sits next to volume and Dislike sits next to the menu. Disliking the current track now skips ahead without deleting it from the queue and shows a toast with an Undo button.
- Artist names on mobile album/release headers and in track rows can now be tapped to open the artist page.
- Switched overflowing marquee text to constant-speed linear motion without periodic pauses.

Fixed:

- Background shaders now fade in gently over the app background color on startup instead of flashing a raw blob before shader compilation finishes.
- Fixed the mobile equalizer in Settings -> Playback overflowing the viewport without horizontal scrolling.
- Fixed the empty Downloads card at the bottom of the mobile Library screen showing contradictory text.
- Aligned the mobile Home playback-source status pill vertically with the avatar and right header button.
- Fixed the mobile album and playlist download circle jumping from 50px to 58px while downloading or completed.
- Fixed the Home cover micro-jump after collapsing Now Playing and kept the main window GPU surface warm while using the floating mini player so restoring the main window is instant.
- Derived Android `versionCode` and `versionName` automatically from the root `Cargo.toml` version so Android system settings no longer show a stale version.

Which file to download:

- **Android**: `Glint-0.16.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.16.0-windows-x64-setup.exe` or `Glint-0.16.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.16.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
