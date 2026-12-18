Glint 0.14.2 updates RUNE to the latest build, fixes rendering on Android phones with Adreno 610 GPUs, adds a smooth shared-element artwork lightbox across desktop and mobile, removes the desktop My Wave button outline, and fixes shader frame pacing so animations stay fluid while the window is open.

Changed:

- Updated RUNE to commit `b05128a` with DX12/Metal encoder scratch pooling, lower Win32 mouse-move overhead, GPU pose-only scrolling over backdrop filters, `El::cache` reuse for offset animations, smoother drag release velocity, Android system-bar and IME fixes, macOS hide/minimize stability improvements, and one Vulkan SPIR-V module per shader stage.
- Added an interactive artwork lightbox with shared-element morph transitions from the clicked cover or photo, spring physics, elastic pull-to-dismiss, horizontal swipe and keyboard navigation (`Escape`, `Left`/`Right`), and progressive 1000×1000 decoding. Works on artist profile photos, artist photo galleries in the details modal, album and playlist covers, and Now Playing track covers on desktop and mobile.
- Removed the outline border from the desktop My Wave button (including the inner ribbon shader edge highlight) and slightly tightened its corner radius.

Fixed:

- Fixed the black screen on Android phones with Adreno 610 GPUs (issue #9) where the app opened but no content rendered after 0.14.1. RUNE's Vulkan backend now gives each shader stage its own single-entry-point SPIR-V module instead of binding one module containing both entry points to both stages.
- Fixed the My Wave ribbon shader running at 20 FPS even while the window was focused by removing time quantization in the ribbon stage.
- Raised dynamic blur pyramid refresh pacing to 60 FPS while focused and 30 FPS while unfocused so open-window shaders never drop below 30 FPS.

Which file to download:

- **Android**: `Glint-0.14.2-android-arm64-v8a.apk` (Android 8.0 / API 26+, 64-bit ARM).
- **Windows**: `Glint-0.14.2-windows-x64-setup.exe` or `Glint-0.14.2-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture.
- **macOS 11+**: `Glint-0.14.2-macos.dmg`. Open the image and drag Glint to Applications. On first launch right-click Glint, choose Open and confirm.
- **Linux**: pick `x86_64` or `aarch64`: `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` (requires Vulkan and glibc 2.31+).

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex.
