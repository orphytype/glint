Glint 0.18.0 brings a redesigned player and settings interface, a new Fluted glass My Wave shader, faster startup, lower GPU and CPU load, and playback resume fixes on desktop and Android.

New:

- Added the Fluted glass style for My Wave on Home. Vertical glass ribs react to bass, mids, highs and track tempo using the current cover's colors. Switch between Glass and Classic in Settings -> General -> Appearance.
- Added the Focus layout for Now Playing on desktop, placing lyrics, queue or artwork above a compact floating dock.
- Added a quick player settings popover on the top-left button in Now Playing so you can switch layout and display options without leaving the player.
- Split shader settings into separate Shader FPS (30 or 60) and Shader quality controls in Settings -> General.
- Added an Interface scale setting (80% to 125%) in Settings -> General -> Appearance, plus Ctrl+ / Ctrl- / Ctrl+0 shortcuts on desktop.
- Added conifer pine boughs around the splash screen and the winter greeting card in place of the old cartoon trees and fireworks.

Changed:

- Updated RUNE to 6069225.
- Redesigned buttons, header controls, popovers and menus without outlines, using layered surface elevation so nested menus and dialogs stay legible against the panel behind them.
- Redesigned Settings with cleaner spacing, modern toggle switches and fewer redundant options. Removed live background, custom background images, backdrop dither and effects, the Card player layout, the word-by-word lyrics toggle (always on), the waveform seek bar toggle (always on) and the dislike-removal toggle.
- Trimmed bundled UI fonts to Onest and Cormorant.
- Redesigned the Standard desktop player with aligned controls, a four-button utility bar below the volume slider and slightly lower active-line focus in lyrics.
- Redesigned the mobile Now Playing screen to match the Standard desktop player, with the four-button utility bar (audio quality, My Wave, lyrics and queue) pinned slightly above the bottom edge.
- Redesigned the sign-in screen for desktop, tablets and phones, and simplified the empty My Wave view on Home.
- Track lists hide row numbers when covers are shown and align covers flush with the left edge. Album tracklists without per-row covers keep track numbers.
- Playlist pages no longer duplicate the header title and move track count and duration out of the hero area.
- Replaced the square equalizer animation on active tracks with a soft waveform indicator.
- Hover volume control in the dock is now on by default and can still be turned off in Settings.
- Reworked the winter frost texture on the greeting card to look more natural and rebuilt the blizzard effect with sharper, multi-depth snow.
- Cut startup time by deferring download indexing, temporary stream cleanup and secondary shader compilation off the first frame.
- Lowered GPU and CPU load across Home and Now Playing with lighter My Wave and snow shaders, lower-rate ambient blur updates and a rewritten lyrics animation that runs at 60 Hz independently of Shader FPS.

Fixed:

- Fixed playback failing to resume after pausing on desktop or after minimizing and reopening the app on Android.
- Fixed the app FPS limit setting so it caps rendering frame rate as configured.
- Fixed frame drops and backdrop glass disappearing or flickering while expanding and collapsing Now Playing.
- Fixed disliking a track so it stays in the current list with a red icon instead of disappearing on a misclick.
- Fixed the FPS performance pill cutting off the 1% low figure and lagging behind real frame-time changes.

Which file to download:

- **Android**: `Glint-0.18.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.18.0-windows-x64-setup.exe` or `Glint-0.18.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.18.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
