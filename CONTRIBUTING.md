# Contributing

Glint talks to Yandex Music's private API and to outside services (LRCLIB, lrc.red, FkCensorData). Before changing code that touches those services, read [NOTICE.md](NOTICE.md).

## Set up

1. Install [rustup](https://rustup.rs). It picks the compiler version and components (`clippy`, `rustfmt`) from `rust-toolchain.toml`.
2. Install platform build tools:
   - Windows: Visual Studio Build Tools (Desktop development with C++).
   - macOS: Xcode Command Line Tools (`xcode-select --install`).
   - Debian and Ubuntu:
     ```bash
     sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev libwayland-dev libxkbcommon-dev
     ```
   - Android: Android SDK, NDK, Kotlin compiler (`kotlinc`), and the `rune` CLI (`rune android build`).
3. Clone the repository and build the workspace:
   ```bash
   git clone https://github.com/orphytype/glint.git
   cd glint
   cargo build --workspace
   ```

## Run locally

```bash
cargo run --release
```

To keep your real account, token and settings separate while developing, point `GLINT_DATA_DIR` at a temporary folder.

On Linux and macOS:

```bash
GLINT_DATA_DIR=/tmp/glint-dev cargo run --release
```

On Windows PowerShell:

```powershell
$env:GLINT_DATA_DIR = "$env:TEMP\glint-dev"
cargo run --release
```

### Environment variables

| Variable | Effect |
|---|---|
| `GLINT_DATA_DIR=<dir>` | Stores token, settings, cache and downloads in `<dir>` and skips the single-instance lock |
| `GLINT_LANG=ru` or `en` | Overrides the system interface language |
| `GLINT_STARTUP=1` | Prints startup phase timings on the first frame; `=exit` quits after printing |
| `GLINT_AUTOPLAY=1` | Starts playing Liked on launch; `=np` also opens the player screen |
| `GLINT_DEBUG=1` | Prints platform integration diagnostics (SMTC, MPRIS, tray) to stderr |
| `GLINT_FXOFF=<list>` | Disables individual GPU passes (`glass,veil,snap,field,morph,bars,shapes,stage`) or logs GPU frame time (`fps`) |
| `GLINT_PIPE_TIMES=1` | Prints shader pipeline compilation times to stderr |
| `GLINT_DIAG_SCENE=<name>` | Opens a real window populated with a fixture scene (requires `--features diag`) |

## Scenes and screenshots

The default `tooling` feature enables RUNE's headless snapshot runner. It renders any screen off-screen using fictional data from `crates/glint/src/fixtures.rs`. Release builds turn this feature off (`--no-default-features`).

```bash
cargo run --release -- --list-scenes
cargo run --release -- --scene nowplaying --frames 40 --snap out.png
```

When you change anything on screen, inspect the relevant scene snapshots and attach before/after images to your pull request.

## Repository layout

| Path | Responsibility |
|---|---|
| `crates/glint/src/main.rs`, `lib.rs` | Desktop binary entry point, Android library entry point, window setup, event loop and keyboard dispatch |
| `crates/glint/src/app/` | Application state, navigation, session boot/reset, search, cover loading, motion and overlays |
| `crates/glint/src/player/` | Playback queue, shuffle/repeat, gapless preload, My Wave, Ynison sync and offline downloads |
| `crates/glint/src/store/` | Token storage, settings, snapshots and download index on disk |
| `crates/glint/src/net/` | Async runtime (`mod.rs`), stream codecs (`stream.rs`), catalog API (`catalog.rs`) and audio streaming (`playback.rs`) |
| `crates/glint/src/art.rs` | Cover art cache, decode throttling and multi-size texture uploads |
| `crates/glint/src/fx/`, `shaders/` | Custom wgpu compositor passes, blur pyramids, audio-reactive visuals and WGSL shaders |
| `crates/glint/src/platform/` | OS integrations: Windows SMTC, Linux MPRIS, macOS Now Playing, Android hooks, tray and window placement |
| `crates/glint/src/ui/pages/` | Main screens: Home (`garden/`), Search, Library (`library/`), Album/Artist/Playlist (`detail/`) and Downloads |
| `crates/glint/src/ui/np/` | Now Playing overlay: orchestrator (`mod.rs`), geometry (`layout.rs`), classic/card stages (`classic.rs`, `card.rs`), icons, lyrics, countdown and queue |
| `crates/glint/src/ui/dock/` | Bottom player bar (`mod.rs`), seek scrubbers (`seek.rs`) and mobile mini-player/tab bar (`mobile.rs`) |
| `crates/glint/src/ui/details/` | Details modal, metadata sections and artist social link matching |
| `crates/glint/src/ui/menu/` | Context menus, popovers (`popovers/`), stage look panel and confirmation dialogs |
| `crates/glint/src/ui/settings/` | Settings tabs: account, look, playback, lyrics, shortcuts, desktop, EQ, storage, updates, about |
| `crates/glint/src/ui/kit/` | Shared widgets, typography helpers, buttons, covers, track rows and marquee |
| `crates/glint/src/ui/design.rs`, `shell/` | Design system layout tokens, responsive breakpoints, left navigation rail, titlebar (`chrome.rs`) and status island (`island.rs`) |
| `crates/glint/src/i18n.rs`, `theme.rs`, `keys.rs` | Russian/English strings, colour/typography tokens and keyboard shortcuts |
| `crates/glint/src/fixtures.rs`, `scenes.rs` | Fictional catalog and named states for headless scene snapshots |
| `crates/ym-api/` | UI-free async client for Yandex Music, LRCLIB, lrc.red and FkCensorData |
| `crates/ym-audio/` | Audio engine (`engine/mod.rs`): gapless decoding, 10-band equaliser, FFT analyser and disk cache |
| `crates/glint-update/` | GitHub release checker, SHA-256 verification and platform installer |

## File naming and module structure

- Use `lowercase_snake_case.rs` for every Rust source file and directory.
- Use `folder/mod.rs` for directory modules across all crates. Do not mix `foo.rs` + `foo/` styles.
- Name files after what they own. Avoid cryptic two-letter abbreviations (`design.rs`, not `ds.rs`) and prefixed sibling files (`ui/np/icons.rs`, not `ui/np_icons.rs`).
- Put OS-specific code under `platform/` rather than `desktop/` so mobile and desktop integrations share one home.
- Split a module into a subfolder before a single file grows past roughly 600-800 lines or starts holding unrelated responsibilities.
- Bound every UI cache and clear it in `State::reset_session()` so switching accounts or long sessions cannot leak memory.

## Code conventions

- Format with `cargo fmt --all`. Line width is 180 (`rustfmt.toml`) so UI builder chains stay compact.
- Follow the workspace lints configured in root `Cargo.toml`: no `.unwrap()` in production code, no wildcard imports, no `dbg!`, and a `// SAFETY:` comment above every `unsafe` block.
- Put every user-facing string in `crates/glint/src/i18n.rs` in both English and Russian. Missing translations fail to compile.
- Reuse colours, typography and spacing from `theme.rs`, `ui/design.rs` and `ui/kit/` instead of hardcoding new values.
- Keep comments focused on why the code works a certain way, not what each line does.
- Follow the plain-language writing rules in [AGENTS.md](AGENTS.md) for UI strings, docs and release notes.

## Checks before a pull request

This repository has no automated test suite on purpose (see [AGENTS.md](AGENTS.md)); do not add tests or test steps. Before opening a pull request, run:

```bash
cargo fmt --all -- --check
cargo clippy --release --workspace --all-targets -- -D warnings
cargo clippy --release -p glint --no-default-features -- -D warnings
cargo build --release
```

For interface changes, verify them in the running app or with `--scene <name> --frames 40 --snap out.png`.

## Pull requests

- Keep one pull request to one clear change.
- Describe what changed and how you verified it. Attach screenshots for visual changes.
- Update `README.md`, `NOTICE.md` or `packaging/release-notes.md` when a change affects users, third-party services or licences.
- Leave crate versions and release tags untouched in ordinary pull requests.

## Do not commit or share

- OAuth tokens, `token.bin`, `settings.json` or logs that might expose them.
- Build artifacts (`target/`, `dist/`).
- Audio files or cover art downloaded from Yandex Music.

## Reporting problems

Open an [issue](https://github.com/orphytype/glint/issues) with your Glint version (Settings -> About), operating system and steps to reproduce. Report security issues directly to the repository owner instead of opening a public issue.

For setup questions and quick support, join the [Discord community](https://discord.gg/HGjrXNT9F2).
