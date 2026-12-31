Glint 0.21.1 switches frosted glass to RUNE's native backdrop blur, caches compiled GPU pipelines between launches, and brings the Android queue, icons, and download sync closer to the desktop app.

New:

- Added a pipeline cache that reloads compiled GPU pipelines on startup so the first frame needs less shader compilation.

Changed:

- Replaced custom liquid-glass, ambient field, player stage, butterfly, edge veil, and press ripple shaders with RUNE's native BackdropBlur across dialogs, menus, cards, and the dock.
- Updated RUNE to ac9d103 and raised the release build optimization level to 3.
- Removed the butterfly layer from Home and Garden and deferred loading winter_snow.wgsl until the snow effect is active.
- Rebuilt the Android queue screen like the updated RUNE queue: the current track stays pinned at the top, Up next shows only upcoming tracks with drag reorder and swipe actions, and track menus offer Play next and Remove from queue.
- Updated Android UI icons to Kubai Two-Tone v0.39.0 to match the RUNE glyph set.

Fixed:

- Fixed duplicate sibling keys on Home shelves so cards keep the right track, album, or playlist when rows change.
- Fixed frosted blur dropping out while dialogs, the What's New modal, and menus animate, keeping the backdrop blur active through the transition.
- Fixed an empty update notes box in desktop Settings when release notes contain no bullet sections.
- Fixed Android downloads skipping newly added library tracks after the library had already been downloaded once. The library now refreshes on entry and reconnect, and download checks use canonical track ids.
- Removed the redundant track count and duration line under Android single releases.
- Skipped the GPU draw pass when the window size is zero so a collapsed window cannot submit an empty frame.

Which file to download:

- **Android (RUNE)**: `Glint-0.21.1-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.21.1-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.21.1-windows-x64-setup.exe` or `Glint-0.21.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.21.1-macos-arm64.dmg` (Apple Silicon) or `Glint-0.21.1-macos-x86_64.dmg` (Intel). macOS builds run in a separate workflow and attach automatically when each architecture finishes.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
