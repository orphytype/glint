Glint 0.19.1 fixes an immediate startup crash on Android introduced in 0.19.0.

Fixed:

- Fixed Android crashing immediately on launch after updating to 0.19.0 because the seasonal launcher aliases were missing the `dev.rune.lib_name` metadata entry required to load `libglint.so`.

Which file to download:

- **Android**: `Glint-0.19.1-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.19.1-windows-x64-setup.exe` or `Glint-0.19.1-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.19.1-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
