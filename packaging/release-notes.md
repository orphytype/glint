Glint 0.20.1 adds an in-app What's New dialog, a native Android FPS overlay, playlist management, and fixes for downloads, queue gestures, artist links, lyrics timing, and update notifications.

New:

- Added an in-app What's New dialog in Settings (About) for desktop, RUNE Android, and native Android (`Glint Exp`) with concise Russian and English summaries linked to the release page.
- Added a compact FPS and 1% low counter overlay in the native Android client, toggled in Settings.
- Added a desktop Settings toggle to keep the collapsed bottom bar seek line visible at all times (enabled by default).
- Added rename, private/public visibility toggle, delete playlist, and a redesigned empty state to the native Android playlist screen, plus a Create playlist action directly inside the add-to-playlist sheet.

Changed:

- Clicking an update notification on desktop, RUNE Android, or native Android opens Settings directly on the About and update block and highlights it.
- Stretched the desktop collapsed bottom bar seek line smoothly into the rounded corners of the bar.
- Anchored the Now Playing track heading in the queue around the upper third of the viewport and kept the "Now playing" and "Next" headings visible during transitions on both RUNE and native Android.
- Replaced the heart button on the four Liked preview tracks in the native Android Library overview with a menu button, and kept unliked tracks visible there until leaving the view.
- Removed the white border, background fill, and drop shadow on the dragged row in the native Android queue; the held track now scales up slightly while sibling rows dim.
- Renamed "Не рекомендовать" to "Не нравится" in the native Android track menu, and changed the About subtitle to "Unofficial Yandex Music client".
- Track menus in native Android now check playlist membership, show which playlists already contain the track, and toggle add/remove without closing the sheet.

Fixed:

- Fixed My Wave source links not opening their target page and keeping the previous language after switching the app language on both RUNE and native Android.
- Fixed clicking the second or third artist opening the first artist in the list across RUNE and native Android, and aligned artist IDs, names, and covers in the native Android parser.
- Fixed track titles (opening the album) and artist names not being clickable across native Android screens including Now Playing and the queue.
- Fixed native Android offline downloads getting stuck at 99% with no response when tapping the button, fixed a download worker exit race leaving tracks stuck in queue, preserved cancellation instead of marking tracks failed, and checked `DONE` status before showing downloaded badges.
- Fixed broken swipe-to-remove and drag-to-reorder gestures in the native Android queue.
- Fixed occasional synced lyrics jitter in native Android and softened line opacity and track entry transitions in RUNE.
- Fixed the native Android Dynamic Island toast freezing semi-transparent near the top edge when dragged slowly upward.
- Fixed double haptic vibration when collapsing the native Android player or navigating back with the system Back gesture.

Which file to download:

- **Android (RUNE)**: `Glint-0.20.1-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.20.1-android-native.apk` (Android 8.0 / API 26+, ~3.7 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.20.1-windows-x64-setup.exe` or `Glint-0.20.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.20.1-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
