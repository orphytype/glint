Glint 0.19.2 adds an experimental native Android client built with Kotlin and Jetpack Compose alongside the RUNE build, adds artist dislike support, and shrinks release downloads across all platforms.

New:

- Experimental native Android client (`Glint-0.19.2-android-native.apk`, ~4.5 MB) built with Kotlin, Jetpack Compose, and Media3 ExoPlayer. It runs side by side with the RUNE build (`Glint Exp`) for early testing on low- and mid-range phones.
- Dislike artists from the artist page or the More menu in both the desktop/RUNE app and the native Android client, and remove artists from the Disliked list in Collection.
- Download quality picker in the native Android client with Saver, Balanced, and Lossless options and estimated file sizes before downloading.

Changed:

- Updated RUNE to the latest `dev` revision (`e3a2ea8`) and upgraded the Rust toolchain to 1.101.0.
- Enabled size-focused release builds (`opt-level = "z"`, full LTO, `trim-paths = "all"`, stripped binaries) with `#[optimize(speed)]` kept on the audio equalizer, spectrum analyzer, and AES-CTR decryption loops.
- Compressed packaged releases across platforms: LZMA (`ULMO`) macOS disk images, DEFLATE-compressed native libraries inside the Android RUNE APK, XZ AppImages, and maximum gzip/ZIP compression for Linux and Windows archives.
- Removed the seasonal Letter to Santa dialog from both clients.
- Replaced the manual offline mode toggle in the native Android client with automatic connectivity detection.

Fixed:

- Fixed the native Android equalizer crashing when enabled or reopened due to an integer format specifier bug.
- Prevented adding the same track to a playlist more than once in the native Android client.
- Fixed lyrics jumping when the intro count-in dots finish and matched RUNE lyrics font sizing, weight, and smooth spring scroll in the native Android client.
- Fixed live backdrop blur under the mini-player and floating buttons and removed Home shader phase jumps when switching tabs or opening the player.

Which file to download:

- **Android (RUNE)**: `Glint-0.19.2-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Android (Experimental Native)**: `Glint-0.19.2-android-native.apk` (Android 8.0 / API 26+, ~4.5 MB, installs alongside the RUNE build as Glint Exp).
- **Windows**: `Glint-0.19.2-windows-x64-setup.exe` or `Glint-0.19.2-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.19.2-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
