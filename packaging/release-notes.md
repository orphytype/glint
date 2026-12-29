Glint 0.20.3 adds full playlist editing including server cover upload and descriptions, fixes empty playlist management on desktop and mobile, and optimizes shaders and rendering.

New:

- Added playlist cover upload and removal using Yandex Music's `/cover/upload` and `/cover/clear` endpoints in both RUNE (desktop and mobile) and native Android.
- Added playlist description editing in the Edit playlist modal and a clickable "Add description..." link on own playlists without one.
- Added an "Add cover" button directly on empty playlist covers and a dedicated empty state with Upload track and Edit playlist actions.
- Added Edit playlist and Delete playlist items to the context menu of own playlist cards in Home, Library, and Search on RUNE.

Changed:

- Replaced the procedural hash noise in frosted glass and blizzard shaders with a shared 128x128 tileable noise texture lookup, and replaced high-power `pow()` calls with multiplications.
- Moved frame-constant wave shader trigonometry into the vertex shader (`vs_wave`) instead of evaluating it per pixel.
- Kept the blur pyramid at quarter resolution when edge veils are present on High quality, switched edge veils to single-tap bilinear sampling, and disabled bezel chromatic aberration on Medium quality and Android.
- Added a tight bounding box around active snow puffs so pixels outside puffs skip the 48-iteration loop.
- Removed the CPU busy-wait spin loop from the FPS cap pacer, stopped eagerly compiling unused shader pipelines, scoped blur pyramid rebuild checks to moving UI shaders, and throttled redraws for unfocused snow (15 Hz) and playing-indicator-only motion (30 Hz).
- Precomputed logarithmic audio spectrum band ranges when sample rate changes instead of calling `powf` every tick.

Fixed:

- Fixed empty own playlists on desktop hiding the entire action bar (including the `...` menu and Upload track button).
- Fixed own playlists on RUNE mobile missing Edit and Delete actions on empty playlist heroes.
- Fixed the playlist delete confirmation dialog in RUNE ignoring the playlist name and shared delete warning text.

Which file to download:

- **Android (RUNE)**: `Glint-0.20.3-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.20.3-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.20.3-windows-x64-setup.exe` or `Glint-0.20.3-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.20.3-macos-arm64.dmg` (Apple Silicon) or `Glint-0.20.3-macos-x86_64.dmg` (Intel). macOS builds run in a separate workflow and attach automatically when each architecture finishes.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
