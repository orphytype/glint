Glint 0.15.0 updates the RUNE engine, adds native sharing, stabilizes animations and session resets, and refines phone and tablet layouts.

New:

- Share buttons across Now Playing, track menus, album/artist/playlist headers and the Details sheet now open the operating system's native share sheet (Android, macOS and Windows), with automatic clipboard fallback on Linux or when the system share sheet is unavailable.

Changed:

- Updated the RUNE UI engine to revision `23ebebb` and replaced custom spring physics and wave-wheel smoothing with RUNE's native spring solver (`rune_motion::Spring`).
- Tightened phone and tablet spacing across Home, Library, Search, Detail headers, Now Playing and bottom sheets so more tracks and cards fit on smaller screens without crowding controls.
- Smoothed modal, sheet, popover, lightbox and Now Playing transitions with consistent spring curves and reduced jitter during swipe gestures.
- Updated font configuration and platform copy so the app uses `Onest` consistently across desktop, mini-player and mobile builds.

Fixed:

- Rays shader in Now Playing now stays locked to the cover art position instead of lagging behind during open, close and swipe animations.
- On phones, switching Now Playing to the Lyrics or Queue tab no longer leaves the rays shader rendering behind the compact bottom mini-player.
- Signing out now clears open overlays, active sleep timers, lyrics state and bounded UI scroll/marquee caches so stale screens and memory do not carry over between sessions.
- Fixed several animation and layout glitches, including clipped bottom sheets on short mobile viewports, mismatched lightbox dismiss targets and stale scroll positions after switching tabs.

Which file to download:

- **Android**: `Glint-0.15.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.15.0-windows-x64-setup.exe` or `Glint-0.15.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.15.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
