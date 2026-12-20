Glint 0.16.2 fixes Discord Rich Presence on Windows, download progress ring alignment inside notifications, and overlapping diagnostic log buttons in Settings.

Fixed:

- Fixed Discord Rich Presence failing to connect on Windows due to a missing backslash in the named pipe path (`\\.\pipe\discord-ipc-*`).
- Fixed Discord Rich Presence not reconnecting until the next track change when Discord starts after playback has already begun; the background worker now retries every 15 seconds with the current elapsed playback position.
- Fixed the download progress ring appearing offset to the top-left corner inside the mobile and desktop notification pill by placing it in a sized layout container.
- Fixed the diagnostic log action buttons overlapping the "Log files" title and size in Settings -> About -> Diagnostics on desktop by placing the button row below the label.
- Fixed `diag_log::read_tail` returning an empty preview when `glint.log` exists but has no text yet by falling back to `system.txt`.
- Cleared the log viewer open state and cached log preview when signing out.

Which file to download:

- **Android**: `Glint-0.16.2-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.16.2-windows-x64-setup.exe` or `Glint-0.16.2-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.16.2-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
