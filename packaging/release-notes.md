Glint 0.14.5 fixes the update check, which stopped finding new versions.

Fixed:

- The update check reads only the latest release on stable builds instead of the whole release list, which had grown past the updater's manifest size limit and made every check fail.

Which file to download:

- **Android**: `Glint-0.14.5-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.14.5-windows-x64-setup.exe` or `Glint-0.14.5-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.14.5-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
