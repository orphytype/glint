Glint 0.22.0 brings a major Liquid Glass UI refresh across dark and light themes, progressive edge blur, native ~1.1x component sizing, deep CPU/GPU performance optimizations with SIMD kernels, and full mobile RUNE parity with the native Android player.

New:

- Added a built-in procedural UI sound synthesizer (ruido-inspired, zero external dependencies) with the Paper soundpack by default plus Glass and Soft themes, intensity levels (Subtle / Normal / Strong), and optional typing sounds in Settings.
- Added cascaded GPU progressive blur with subtle adaptive color tinting on the bottom navigation bar and a scroll-triggered top progressive blur that stays at zero GPU cost when at the top of a page.
- Added SIMD audio DSP and artwork blur kernels (SSE2 on x86_64, NEON on aarch64), GPU instancing, real-packed FFT, precomputed noise LUT, and zero-allocation fuzzy search.

Changed:

- Unified all header, hero, modal, and navigation buttons, switches, search fields, segmented controls, and breadcrumbs in theme-aware Liquid Glass with proper light-mode optical rim inversion.
- Redesigned Settings with grouped Liquid Glass cards and hairline dividers, streamlined the Playlists and Downloads screens, and rebuilt the Add-to-Playlist bottom sheet with live green checkmarks for playlists that already contain the track.
- Aligned mobile RUNE Now Playing visually with the native Kotlin player: centered the playing-from source pill in the top bar, enlarged Play/Pause, added the light frosted My Wave | Quality bottom capsule, and matched header buttons and toast notifications to one consistent vertical axis.
- Increased native desktop UI typography and component sizing (~1.1x) while keeping UiScale factors exact (80%-125%) and preventing the Home desktop player from shrinking prematurely on narrower windows.
- Lifted the mobile bottom navigation bar and matched queue drag-and-drop (0.52-row hysteresis, lift elevation, sibling dimming, spring placement, and cancel rollback) with the Kotlin Android player.
- Updated RUNE to 09d65b0d22 with Vulkan/DX12 improvements, mobile renderer fixes, and popup window fixes.

Fixed:

- Fixed temporary internet drops infinitely showing errors and skipping tracks: playback now stays loading on the current track, shows a single network error toast, retries quietly every 3 seconds, and resumes automatically when connectivity returns.
- Fixed black top-gap artifacts during downward overscroll pull on mobile pages and eliminated the snap/jerk at the end of bottom sheet close animations.
- Fixed backdrop blur popping in late and ghost-blur artifacts during modal, menu, and player transitions.
- Fixed the fluted glass wave shader twitching during window resize by anchoring glass ribs to window coordinates and skipping offscreen target reallocation mid-resize.
- Fixed switching genre filters on Liked Tracks scrolling the page back to the top automatically.

Which file to download:

- **Android (RUNE)**: `Glint-0.22.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.22.0-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.22.0-windows-x64-setup.exe` or `Glint-0.22.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.22.0-macos-arm64.dmg` (Apple Silicon) or `Glint-0.22.0-macos-x86_64.dmg` (Intel). macOS builds run in a separate workflow and attach automatically when each architecture finishes.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
