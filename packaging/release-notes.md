Glint 0.13.1 stops duplicate tracks in playlists, keeps any queue topped up ahead, and adds media key and Now Playing support on macOS.

New:

- On macOS, the media keys, AirPods and headset buttons, and the Now Playing card in Control Center and the menu bar now control Glint ([#3](https://github.com/orphytype/glint/pull/3)). Thanks @kRawler for the contribution.
- In the track menu, the "Add to playlist" submenu now opens beside the menu on hover. Clicking the row pins it open, and the chevron sits at the right edge of the row.
- Clicking the wave that is already playing on Home starts it again with a new queue instead of pausing.

Fixed:

- The same track can no longer be added to one of your playlists twice ([#1](https://github.com/orphytype/glint/issues/1)). The app checks the playlist first and shows "Already in" instead.
- Disliking the playing track now skips it, also at the end of the queue. Before, the last track in a queue kept playing to the end.
- Every queue now keeps at least ten tracks ready ahead. Waves fetch the next batch early. Other queues continue with a wave by the playing track when they run low. Clearing the upcoming queue still stops the refill.
- Switching the mini player layout no longer stretches its contents with huge empty padding.
- The source plate above the cover in the open player is now narrower than the cover, and the player column stays centered with or without it.
- Updated RUNE to commit `4ea92d0`.

Which file to download:

- Windows: `Glint-0.13.1-windows-x64-setup.exe` (installs for the current user, no administrator rights needed) or `Glint-0.13.1-windows-x64-portable.zip` (data stays next to the program while a `glint.portable` file sits next to `glint.exe`).
- macOS 11 and newer: `Glint-0.13.1-macos.dmg`. Open the image and drag Glint to Applications. The app is not signed with an Apple certificate, so on first launch right-click Glint, choose Open and confirm. If there is no Open button, allow it in System Settings -> Privacy & Security.
- Linux: `.AppImage` (run `chmod +x`, then the file), `.deb`, `.rpm` or `.tar.gz` with `install.sh`. You need a Vulkan driver and glibc 2.31 or newer.

The Windows installer and the AppImage update from inside the app: Settings -> About.

Signing in uses your Yandex account's token. The app never gets your password. Glint is not affiliated with Yandex. How to build it from source is in the README.