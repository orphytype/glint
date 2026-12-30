Glint 0.21.0 unifies the desktop and RUNE mobile interface around a new liquid-glass design system, cuts UI frame drops during scrolling and page switches, and redesigns the standalone mini-player and notifications.

New:

- Added a standalone mini-player redesign across all three styles (Strip, Card, and Cover) with cover-tinted lighting, frosted surface glass, waveform seeking, like/dislike controls, and quick mode switching.
- Added in-place morphing toast notifications with motion blur so related status updates (such as checking for updates, downloads, likes, and playlist edits) update one pill instead of stacking duplicates.
- Added proactive artwork preloading for home waves, library shelves, artist avatars, and playlist/album covers so images appear immediately instead of flashing grey placeholders.

Changed:

- Redesigned buttons, toggles, segmented controls, search inputs, dropdowns, dialogs, and icon glyphs across the RUNE app with squircle geometry, top-and-bottom glass specular highlights, and unified dark control styling.
- Rebuilt the Classic and Focus Now Playing views on desktop with balanced spacing, cleaner transport bars, smoother play/pause icon morphing, and a capped source pill aligned to the cover width.
- Unified page layouts, search bars, filter chip strips, and track row alignment across Library, Liked tracks, Favorite albums, Downloads, Search, and playlist dialogs, removing dark backing boxes behind lists.
- Shifted the Home My Wave arc further right on wide and ultrawide monitors and sized each wave row hover highlight to its text width instead of stretching across the full column.
- Updated loading skeletons on both RUNE and native Android (Glint Exp) to match actual card, hero, and row proportions with a diagonal shimmer sweep.
- Upgraded RUNE to the latest `dev` revision and overhauled rendering performance: moved non-frosted glass buttons to native uber-quads, removed full-window offscreen page transition passes, scoped backdrop blur snapshots to active blur regions, throttled blur pyramid updates during scroll, and cached track counts, grid metrics, and text measurements.
- Added working tray and dock profile actions including explicit manual update checks that report progress and results via the morphing toast pill.

Fixed:

- Fixed the queue panel in Now Playing placing the current track in the middle of the list and jumping while tracks scrolled.
- Fixed frosted backdrop blur randomly flickering or dropping out during tab switches, modal transitions, and button animations.
- Fixed disabled buttons occasionally disappearing when clicking neighboring controls.
- Fixed clipped cover artwork on wide cards and uneven left cover margins in track lists.
- Fixed vertical text alignment in buttons sitting slightly above center and over-bright active icons in the sidebar.

Which file to download:

- **Android (RUNE)**: `Glint-0.21.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.21.0-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.21.0-windows-x64-setup.exe` or `Glint-0.21.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.21.0-macos-arm64.dmg` (Apple Silicon) or `Glint-0.21.0-macos-x86_64.dmg` (Intel). macOS builds run in a separate workflow and attach automatically when each architecture finishes.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
