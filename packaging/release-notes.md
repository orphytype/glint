Glint 0.18.1 is a quick maintenance release fixing navigation, queue scrolling, and Discord Rich Presence sync issues found right after 0.18.0.

Fixed:

- Fixed Discord Rich Presence getting stuck on a previous track after switching songs by skipping transient buffering clears, coalescing rapid track changes within Discord's rate limit, and recovering on IPC errors.
- Fixed opening the Queue panel in Now Playing (including Focus layout) starting at the top of the list instead of scrolling to the currently playing track.
- Fixed mouse Back and Forward side buttons not navigating between pages on desktop.
- Fixed the Android system Back button and back gesture closing the app instead of dismissing overlays, closing Now Playing, or returning to the previous screen.
- Fixed the collapse and share buttons in the mobile Now Playing header sitting lower than the centered source pill and the lyrics/queue header.

Which file to download:

- **Android**: `Glint-0.18.1-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.18.1-windows-x64-setup.exe` or `Glint-0.18.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.18.1-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
