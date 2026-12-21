Glint 0.17.0 thins the winter frost on modals, turns the Settings reset button into an icon, and fixes jumping ice and the detail sheet.

Changed:

- The winter frost on modals, dialogs and Settings now reaches about half as far in from the edge, so it covers less of the content.
- The Reset button in the Settings header is now a plain icon without an outline or background. It shows up only when something on the current tab differs from its default.
- Snow style now defaults to "Mixed" for new installs and after a reset.
- Snow intensity is lighter: "Normal" now falls like the old "Light", "Heavy" like the old "Normal", and "Light" is sparser than before.
- Snow no longer piles up along the bottom edge of the window. It still gathers on buttons and menus.
- Updated the line icons to Kubai 0.30.0.
- On desktop, toasts sit in the corner when the playback bar is hidden.

Fixed:

- The ice pattern on buttons and menus no longer changes while they move or animate.
- The detail sheet can no longer be pulled above its place at the bottom of the screen.
- A toast you act on is removed at once, so it no longer overlaps the next one.
- On Android, the in-app update keeps the downloaded APK after you press Install update. If you cancel the system installer, pressing Install update again runs the installer without downloading the APK a second time.

Which file to download:

- **Android**: `Glint-0.17.0-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.17.0-windows-x64-setup.exe` or `Glint-0.17.0-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.17.0-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
