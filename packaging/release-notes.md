Glint 0.14.1 updates RUNE, fixes mobile glass blur and scrolling, and refines the mobile player. Thanks to @ViktorSon for the notification player fix (#8), Bluetooth playback recovery (#5), Home carousel flick fix (#6), and Android 16 KB alignment and overdraw improvements (#7).

Changed:

- Updated RUNE to commit `9a03295` with a rebuilt blur pipeline, bounded image decoding and scaling, scroll and anchor fixes, and RUNE's own D-Bus client for Linux MPRIS media controls.
- Redesigned mobile Now Playing with a larger cover and transport buttons, adjusted spacing, and the track color on the seek bar.
- Removed the three quick-action pills from mobile Now Playing. Sleep Timer is in the three-dot menu.
- Moved the My Wave banner above the bottom bar on mobile and made it taller and borderless.
- Replaced the mobile bottom bar icons with text tabs for Queue, showing the full queue count, and Lyrics. Open Queue and Lyrics panels now have a compact header with back and tab switcher.
- Hid the stage rays and halo on mobile while the Queue or Lyrics panel is open.
- Matched the mobile Library track search box to the dark glass fill and border of the top bar buttons, and moved the Dynamic Island below the top bar while search is open.
- Removed the progress strip from the Dynamic Island pill.
- Split the blur pyramid down pass into separate shaders for the backdrop copy and lower levels, and skipped the placeholder fill behind ready covers on Android to reduce overdraw.
- Reduced memory use for covers, backdrops, and track lists with smaller cover and backdrop caches and RUNE image scaling. The now-playing cover is decoded at 400 px.
- Track counts and file sizes now use the grouping and decimal separators of the selected language.
- Android builds now align native library ELF segments to 16 KB pages for newer devices.

Fixed:

- Fixed the notification player showing the previous track or a reset progress bar while the screen was locked or the app was in the background. Track changes, seeks, and pause or resume from the notification now update the media session immediately. (#8)
- Fixed silent playback after Bluetooth route changes. Glint now reopens the output with retries, moves the decoder to the new mixer without losing the track, position, or queue, handles audio focus and noisy-output events, and pauses when headphones are unplugged. (#5)
- Fixed mobile glass blur flickering or dropping layers when opening and closing Now Playing by giving the blur pyramid shaders their own bindings and live mip count.
- Fixed the mobile Home wave carousel jumping extra cards on short flicks. Short flicks now nudge at most one card, and longer swipes follow finger travel. (#6)
- Fixed the Dynamic Island overlapping the mobile Library search field.
- Fixed the desktop titlebar back and forward tab animating out of sync when Now Playing opens.
- Fixed the Windows floating mini-player resizing with empty space under its content.
- Fixed the mobile Queue and Lyrics panels not leaving room for the top controls and bottom bar, and restyled the mobile queue Clear button as a rounded chip.
- Fixed artwork placeholders appearing over ready covers on Android during list scrolling.
- Fixed English and Russian decimal and thousands formatting in track counts, listener counts, and file sizes.

Which file to download:

- **Android**: `Glint-0.14.1-android-arm64-v8a.apk` for 64-bit ARM devices or `Glint-0.14.1-android-armeabi-v7a.apk` for 32-bit ARM devices (Android 8.0 / API 26+).
- **Windows**: `Glint-0.14.1-windows-x64-setup.exe` or `Glint-0.14.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.14.1-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
