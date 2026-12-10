Glint 0.13.3 replaces the interface icons with Kubai line icons, fixes the track menu staying open, and holds the launch screen until the glass blur is ready on a cold start.

New:

- The interface icons are now the Kubai line set. The player's own glyphs stay as they were, except the lyrics button: it now shows a T with text lines instead of a speech bubble.

Fixed:

- The track menu closes on a click outside it again. Moving the pointer away hides the "Add to playlist" submenu as before, and clicking the menu's empty ground does not close the menu.
- On a cold start, the launch screen now stays up until the glass blur is ready, for up to 10 seconds. Before, it could lift early and leave flat panels with a bright rim while the shaders were still compiling. Panels drawn before the glass is ready now use a softer fill and edge.
- The Shaders switch in Settings -> General is removed. Turn animations off there instead: the effects then stop stepping, which is what costs frame time on weak machines.
- Updated RUNE to commit `1bfe71fc`.

Which file to download:

- Windows: `Glint-0.13.3-windows-x64-setup.exe` or `Glint-0.13.3-windows-arm64-setup.exe` for the installer (installs for the current user, no administrator rights needed), and the matching `-portable.zip` in each architecture (data stays next to the program while a `glint.portable` file sits next to `glint.exe`).
- macOS 11 and newer: `Glint-0.13.3-macos.dmg`. Open the image and drag Glint to Applications. The app is not signed with an Apple certificate, so on first launch right-click Glint, choose Open and confirm. If there is no Open button, allow it in System Settings -> Privacy & Security.
- Linux: pick the file for your architecture, `x86_64` or `aarch64`: `.AppImage` (run `chmod +x`, then the file), `.deb`, `.rpm` or `.tar.gz` with `install.sh`. You need a Vulkan driver and glibc 2.31 or newer.

The Windows installer and the AppImage update from inside the app: Settings -> About.

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex. How to build it from source is in the README.
