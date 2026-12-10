Glint 0.13.2 fixes the track menu submenu and the mini player size, removes the CPU rendering mode, and adds downloads for ARM64 Windows and Linux.

New:

- Downloads for Windows on ARM64 and Linux on ARM64 (aarch64) are published next to the x64 and x86_64 ones.

Fixed:

- The "Add to playlist" submenu in the track menu no longer flickers and closes while the pointer moves across to it. The gap between the menu and the submenu is covered, and a short delay keeps it open on the way.
- Switching the mini player layout no longer leaves the window bigger than the layout, with empty space under the controls.
- On a cold start, the launch screen now stays until the GPU effects are ready, for up to 5 seconds. Before, it could lift early and show white outlines and flat surfaces without blur.
- The CPU rendering mode is removed. Glint always draws on the GPU now.
- Updated RUNE to commit `f9a9ae85`, with its rendering and memory improvements.

Which file to download:

- Windows: `Glint-0.13.2-windows-x64-setup.exe` or `Glint-0.13.2-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture (data stays next to the program while a `glint.portable` file sits next to `glint.exe`).
- macOS 11 and newer: `Glint-0.13.2-macos.dmg`. Open the image and drag Glint to Applications. The app is not signed with an Apple certificate, so on first launch right-click Glint, choose Open and confirm. If there is no Open button, allow it in System Settings -> Privacy & Security.
- Linux: pick the file for your architecture, `x86_64` or `aarch64`: `.AppImage` (run `chmod +x`, then the file), `.deb`, `.rpm` or `.tar.gz` with `install.sh`. You need a Vulkan driver and glibc 2.31 or newer.

The Windows installer and the AppImage update from inside the app: Settings -> About.

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex. How to build it from source is in the README.