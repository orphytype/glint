Glint 0.19.0 redesigns the mobile Now Playing screen, makes Focus the default desktop player layout, adds seasonal app icons and editorial collections, and extracts all UI-free app logic into a standalone `glint-core` crate.

New:

- Added four seasonal app icons (winter, spring, summer, and autumn) that switch automatically by season on Android, Windows, macOS, and Linux, with a toggle in Settings -> Appearance -> Seasonal app icon.
- Added a "Less AI" switch in Settings -> Playback that asks Yandex Music to recommend fewer AI-generated tracks and applies it to My Wave and catalog feeds.
- Added editorial music collections to Search (with Popular and History tabs) so playlists and curated picks from Yandex Music can be browsed directly in the app.
- Added interactive marquee scrubbing: touch or drag scrolling track titles and artist names to pause them or scrub manually to the artist you want to tap.
- Added lyricist credits and source attribution at the bottom of the Lyrics view, matching Yandex Music.
- Added native mobile bottom sheets for Quality and My Wave menus instead of desktop popovers, with swipe-to-dismiss and native hardware haptics on Android.
- Added a subtle support card with a CloudTips link and QR code at the bottom of Settings -> About.
- Consolidated all UI-free application logic (Yandex Music API, audio engine, storage, downloads, network, playback/queue helpers, FckCensor, palette, audio tags, fuzzy search, calendar, and diagnostics) into the standalone `glint-core` crate with zero UI dependencies.

Changed:

- Redesigned the mobile Now Playing screen with peeking adjacent queue covers, swipe-down dismiss from anywhere on the player, a clean action bar with Queue, Shuffle, centered Wave/Quality capsule, Repeat, and Lyrics, and unified collapse/share header geometry across cover, queue, and lyrics views.
- Made the Focus player layout the default ("Standard" / "Стандарт") and renamed the previous layout to "Classic" ("Классика"), with the setting label renamed to "Player type" ("Тип плеера").
- Styled the profile avatar, Focus player dock bar, Focus header buttons, and mobile Home settings button in the frosted glass look so controls match across screens.
- Replaced the Voronoi-veined frost rim shader on glass surfaces with the softer FBM frost texture from the holiday modal and halved how far frost creeps inward from control edges.
- Updated the My Wave icon across the app, replaced the Play/Pause snap with a smooth vector morph, toned down cover shrink on pause, and added bidirectional background color morphing while dragging covers sideways.
- Increased mobile hero artwork and artist photo sizes on detail pages so primary controls sit lower and easier to reach with one hand.
- Improved mobile queue management: swipe left on a queue row to remove it (with an Undo toast), drag to reorder upcoming tracks, and automatically deduplicate tracks when adding to Play Next or the end of the queue.
- Expanded haptic feedback across buttons, toggles, swipes, queue actions, and scrubbing, using native Android vibration effects.

Fixed:

- Fixed presaved albums staying labeled as presaves after midnight on their release date; released albums now switch automatically to New release.
- Fixed the dark gradient scrim on mobile detail headers blocking taps on the lower part of the cover photo when trying to open the image viewer.
- Fixed abrupt layout jumps when switching to a track without lyrics while Lyrics is open, and stopped Lyrics from unexpectedly reopening on the next track after it auto-closed.
- Fixed the 5-second delay before Lyrics jumped to the active line when opening or switching back to the Lyrics view; sync now snaps immediately unless you actively scrolled the text yourself.
- Fixed bright white covers washing out white lyrics text by softening stage highlight luminance on high-brightness covers.
- Fixed the cover jumping and the Focus bar thumbnail snapping when toggling Lyrics, Queue, or switching between Standard and Classic player types.
- Fixed the seek time tooltip getting clipped by the top edge of the Focus player dock bar.
- Fixed frost textures and snow caps on glass buttons jumping to different patterns during screen transitions and button animations by binding each glass element to a stable tag instead of frame draw order.
- Fixed mobile swipe-down dismiss on Now Playing ignoring initial drag movement and snapping downward on release.

Which file to download:

- **Android**: `Glint-0.19.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.19.0-windows-x64-setup.exe` or `Glint-0.19.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.19.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
