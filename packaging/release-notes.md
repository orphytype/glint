Glint 0.14.4 moves RUNE back to upstream, fixes the Settings update row on phones, and puts the offline pill under the source pill.

Changed:

- Updated RUNE to upstream `2227673` and dropped the temporary fork pin. Android Adreno GPUs now get upstream's short entry-point workaround for SPIR-V shaders.
- On Android, the update button now opens the GitHub release page instead of downloading the APK and then opening it.

Fixed:

- Settings on Android: the update row no longer runs off the screen. The text and buttons stack, and the buttons wrap when they do not fit in one line.
- The "no network" pill sits under the source pill instead of pushing it off center.

Which file to download:

- **Android**: `Glint-0.14.4-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.14.4-windows-x64-setup.exe` or `Glint-0.14.4-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.14.4-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
