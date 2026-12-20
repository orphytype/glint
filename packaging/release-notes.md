Glint 0.16.1 updates RUNE to the latest build, fixes a DirectX 12 shader compilation error on Windows, polishes Discord Rich Presence and mobile navigation, and adds FPS monitoring with built-in log viewing and export.

New:

- Added a Reset button to the header of every Settings page (General, Playback, Player, Shortcuts, Storage and About) so you can restore defaults for a section in one click.
- Added an FPS and 1% low performance counter toggle in Settings -> About -> Diagnostics with an unobtrusive overlay and periodic frame-rate entries in diagnostic logs.
- Added in-app log viewing, one-click clipboard copy and file export to Settings -> About -> Diagnostics.
- Added a Share button to the right side of the mobile Now Playing Lyrics and Queue header matching the collapse button on the left.

Changed:

- Updated RUNE to the latest dev build with layout, text, paint, GPU and Windows DX12 improvements.
- Moved the mobile Downloads button out of the Library filter pills into the top-right header next to Settings on the Collection page only.
- Lowered the mobile synced-lyrics focus line slightly so active lyrics sit more naturally on screen.
- Updated Discord Rich Presence to hide the album line on singles so only the track title, artist, cover art and progress bar appear.
- Matched the inactive Downloads icon color in the desktop sidebar to the Settings icon below it.
- Snapped the desktop player bar straight to the window edges as soon as it meets the sidebar and lifts the bottom rail buttons.
- Tightened wording across Settings and notifications so labels and hints read plainly.

Fixed:

- Fixed DirectX 12 shader compilation error (X3017) in the Home mood shader on Windows by removing local vector arrays from polygon evaluation.
- Fixed vertical alignment of count numbers inside Library filter pills so digits sit level with the label text.
- Fixed Discord Rich Presence out of the box with Glint's registered Application ID, immediate status updates when toggling the setting on during playback, no 3-second IPC spam during normal playback, and clean shutdown without blocking on Windows.
- Fixed inverted mouse wheel volume scrolling on hover across the player bar, volume popover, Home, Now Playing and mini player.
- Fixed mobile equalizer faders in Settings -> Playback fighting vertical page scrolling.
- Cleared active row swipe state, toasts and seasonal effect timers when signing out.

Which file to download:

- **Android**: `Glint-0.16.1-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.16.1-windows-x64-setup.exe` or `Glint-0.16.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.16.1-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
