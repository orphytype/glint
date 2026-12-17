Glint 0.14.0 adds Android support, a dedicated Downloads Manager page, a unified dark-glass interface across desktop and mobile, and fixes crashes, blur glitches, and alignment issues across the app.

New:

- Android app build with adaptive launcher icons, MediaSession lock-screen and notification controls, Bluetooth and headset media buttons, in-app APK updater, and multi-level haptic feedback.
- Cross-device playback sync via Yandex Ynison: opening Glint or the official Yandex Music app on another device picks up the same track, queue, and position.
- Dedicated Downloads Manager page with tabs for active Queue, Albums, Singles, Artists, and Tracks, plus search, sorting, genre and mood filters, and per-group play or delete actions.
- Dynamic Island status capsule at the top of the window for toasts and active downloads, with a live progress bar and one-click jump to the Downloads Manager.
- Live download progress rings on Liked, Album, and Playlist pages with one-click cancellation that keeps already finished tracks.
- Automatic offline recovery: My Wave by Collection falls back to downloaded tracks without network, connection error screens link straight to Downloads, and pages reload automatically when the connection returns.
- Automatic crash panic logging to `glint.log` on desktop for diagnosing unexpected exits.

Changed:

- Unified dark-glass styling across top navigation buttons, player controls, menus, popovers, sheets, and dialogs on both desktop and mobile.
- Replaced the "Plus" badge next to the account avatar with a gradient ring around the avatar.
- Aligned the desktop Home idle My Wave start screen with the mobile Play orb layout.
- Redesigned the track, album, and artist Details sheet with a cleaner header (cover, title with explicit E badge, and artists) and moved release date, genre, and duration into the Details section below.
- Tightened outer corner radii across the player dock, mini-player, menus, cards, sheets, and dialogs so inner covers and rows follow concentric corner geometry.
- Simplified the Collection overview by removing My Wave and redundant Play/Shuffle buttons from the Liked header, switching category pills to clean text-only tabs, and filling the Favorite Artists strip with liked artists after the monthly top five.
- Simplified the Artist "All tracks" page on desktop by removing the duplicated back button, title, and artist name already shown in the window header, leaving controls on the left and track count on the right.
- Redesigned network error screens to replace the status dot with a compact inline icon next to the status label, paired with clear retry and Downloads actions.
- Simplified empty-state vector illustrations to cleaner, minimal line shapes.
- Matched the height of segmented tab switchers (such as "Created by you / You liked") to adjacent search fields and toolbar buttons.
- Removed card padding and fixed list bleed margins so covers, dividers, track rows, headers, and action buttons align flush along both left and right page edges.
- Replaced the full-width top window bar on desktop with an adaptive top-left chrome tab sized to the back/forward buttons and page title, with smooth concave corners and a matching dark bottom-left curve along the sidebar.
- Removed duplicated desktop headings on Downloads, Collection Downloads, and Favorite Artists so the page content aligns straight below the window header.
- Redesigned the sign-in screen into a compact, minimal dark matte layout with the Glint emblem, a single instruction line, a Yandex OAuth launcher, live token detection, and local-storage note.
- Redesigned the mobile Now Playing screen with higher control placement, balanced spacing above and below the transport buttons, a 52px Play/Pause circle with a larger icon, three translucent quick-action pills (Quality, Sleep Timer, Download) matching the More button surface without blur, a centered "My Wave by track" banner, a matching bottom arch for Queue (with track count) and Lyrics, a top-right Share button, and Like and More beside the title.
- Redesigned confirmation dialogs, action modals, details panels, bottom sheets, and Settings to use dense matte continuous-corner surfaces instead of backdrop blur, with synchronized open and close animations.
- Reduced GPU and CPU overhead on desktop and mobile by sharing blur pyramids between glass and edge veils, skipping redundant backdrop snapshots on mobile Now Playing and desktop Home, lowering dynamic blur refresh to 15 Hz, and stopping idle shaders from redrawing static pages while music plays.
- Allowed desktop Home My Wave wheel titles to wrap up to two lines instead of cutting off on a single line.
- Updated RUNE to commit `ff1cd22` with Android build and thread fixes, nested growth and virtual-list layout fixes, rounded-clip border fixes, leaner Apple Metal packaging, and faster text layout.

Fixed:

- Fixed Android crashes with `fatal runtime error: out of TLS keys, aborting` by replacing all 27 `thread_local!` slots in Glint with shared static atomics and mutexes.
- Fixed streaming playback crashes on Android by storing progressive stream buffers and update APKs in the app cache directory instead of `/data/local/tmp`, and capped consecutive auto-skips after repeated playback failures.
- Android now keeps the current track and queue when Bluetooth headphones reconnect. Unplugging headphones pauses playback.
- Fixed Artist, Album, and Playlist pages hanging or crashing on mobile by adding a 1.5s timeout and retry cooldown to `fkcensor` fetches, unmounting outgoing mobile scroll pages cleanly during navigation, separating loading/ready hero keys, and adding the missing top-left back button.
- Fixed editorial, generated, and other users' playlists showing the "Upload track" button or accepting drag-and-drop uploads and reordering.
- Fixed crashes when navigating between playlists, artists, and virtualized lists by updating RUNE's nested growth handling and restoring growth specs on all vertical virtual lists.
- Fixed freezes on the Downloads page with large offline libraries by caching album/single/artist grouping and virtualizing the active download queue.
- Fixed an empty blurred box flashing before modal content appeared or after it faded out by removing modal backdrop blur and tying surface and content opacity to the same animation.
- Fixed frosted glass controls on mobile Home flickering or losing blur while opening and closing Now Playing.
- Fixed missing left padding on highlighted active track covers in mobile lists.
- Fixed the Downloaded Tracks section missing at the bottom of the mobile Collection overview when no tracks are downloaded yet.
- Fixed a purple background flash when reopening the main window from the floating mini-player or tray by resetting GPU state cleanly and showing the launch screen while shaders warm up.
- Fixed frame rate dropping to 30 fps during active animations by raising the unfocused and ambient frame cap to 90 fps.
- Fixed "Add to playlist" truncating in track menus by accounting for trailing chevron icons when measuring menu width.
- Fixed horizontal tab switchers overflowing off-screen on narrow mobile viewports by adding scrollable tab strips with edge fades.
- Fixed the mobile Sleep Timer failing to scroll and removed nested container boxes inside mobile sheets and quality pickers.
- Fixed the Dynamic Island download badge overlapping the title on the mobile Downloads page.
- Fixed neighbor track controls on the mobile Home carousel losing their glass styling while scrolling.
- Fixed downloaded track status icons keeping a heavy green border ring after completion.

Which file to download:

- **Android**: `Glint-0.14.0-android-arm64-v8a.apk` for 64-bit ARM devices or `Glint-0.14.0-android-armeabi-v7a.apk` for 32-bit ARM devices (Android 8.0 / API 26+).
- **Windows**: `Glint-0.14.0-windows-x64-setup.exe` or `Glint-0.14.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.14.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
