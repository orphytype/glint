# Agents

## No tests

This repository has no tests, on purpose. Do not write any.

- No `#[test]` functions, no `#[cfg(test)]` modules or helpers, no `tests/` or `benches/`
  directories, no `[dev-dependencies]` added for testing, no test steps in CI.
- Do not run `cargo test`; there is nothing to run.
- Check a change by reading the code it touches, `cargo fmt --all --check`,
  `cargo build --release`, and `cargo clippy --release --workspace --all-targets -- -D warnings`
  with no warnings. For anything
  on screen, look at it: run the app, or render a scene (`glint --scene <name> --frames 40 --snap out.png`).

## Architecture and file naming

Keep the module tree predictable so any file is easy to find by domain and platform.

- Use `lowercase_snake_case.rs` for all Rust source files and directories.
- Use `folder/mod.rs` for directory modules everywhere in the workspace. Never mix `foo.rs` +
  `foo/` sibling modules.
- Name files clearly for what they own. Avoid cryptic two-letter names (`ds.rs` -> `design.rs`)
  and prefixed sibling files (`np_icons.rs` -> `np/icons.rs`).
- Use `platform/` for OS integrations (Windows, macOS, Linux, Android), not `desktop/`.
- Split a file into a subfolder when it grows past roughly 600-800 lines or starts holding more
  than one distinct responsibility (for example `ui/dock/{mod.rs, seek.rs, mobile.rs}` and
  `ui/pages/library/{mod.rs, filters.rs, overview.rs, sections.rs}`).
- Keep caches bounded and clearable. Never add unbounded `static Mutex<HashMap<...>>` caches; cap
  every cache and clear it from `State::reset_session()`.
- Keep crate boundaries strict: `glint-core` owns all UI-free application logic (`api` for Yandex
  Music/LRCLIB/lrc.red/FckCensor, `audio` for DSP and decoding, `storage`, `network`, `playback`,
  `censor`, `palette`, `tags`, `fuzzy`, `calendar`, `diagnostics`) with zero UI or `rune`
  dependencies so it can back native frontends (such as Kotlin on Android), `glint-update` owns
  release checks and installers, and `glint` owns the Rune UI, shaders, and OS shell.

## Write like a person

This covers everything someone reads: strings in `i18n.rs`, `README.md`, `CONTRIBUTING.md`,
`packaging/release-notes.md`, commit messages, pull request descriptions and comments in code.
Write the way one person explains something to another, in plain words.

- Say what it does or what changed, and name the thing. "Колёсико прокручивает в полтора раза
  медленнее", not "Улучшена прокрутка".
- Only write what is true in the code. No promised speed, no feature that isn't there.
- One idea per sentence. Short sentences. Active voice.
- No bold lead-in that the rest of the line repeats ("**Быстрее поиск.** Поиск стал быстрее").
- No filler. In English: seamless, enhance, robust, powerful, elevate, leverage, unlock, "improve
  the experience". In Russian: обеспечивает, позволяет, является, осуществляет, данный, в рамках,
  "стало удобнее" or "плавнее" without saying how, "много мелких улучшений".
- No em dashes in English. In Russian use the dash only where the grammar needs it; a full stop or
  a colon usually reads better.
- Don't force things into groups of three. List as many as there are.
- Sentence case for headings and labels, not Title Case.
- In the interface, a label says what the control is. Helper text under a setting stays only when
  it adds something the label doesn't (what the choices differ in, what gets deleted, a limit).
  Never narrate what is plainly on screen.
- Errors and confirmations: what happened and what to do next, in one or two sentences. No
  "Oops", no exclamation marks.

## Git commits

Keep history readable and reviewable. Never dump an entire release into one commit like `glint 0.14.0`.

- Before committing or pushing, always format and verify locally:
  1. `cargo fmt --all`
  2. `cargo fmt --all --check`
  3. `cargo build --release`
  4. `cargo clippy --release --workspace --all-targets -- -D warnings`
  Never push unformatted code or leave formatting, build, or clippy checks for CI to catch.
- Split work into focused commits by topic or subsystem. Each commit should do one coherent thing
  (for example: dependency update, Android packaging, audio/playback fix, UI layout change,
  release notes).
- Use short Conventional Commits headers in imperative English: `type(scope): summary` (under 72
  characters, no trailing period).
  - Common types: `feat`, `fix`, `ui`, `perf`, `refactor`, `chore`, `build`, `docs`.
  - Examples: `feat(downloads): add dedicated downloads manager page`,
    `fix(ui): keep backdrop blur active during modal transitions`,
    `chore(deps): update RUNE to 23ebebb`.
- When a commit needs context (why something broke or why a trade-off was chosen), add a short
  plain-text body wrapped at 72 characters explaining the root cause and fix.
- Keep commits clean: no unrelated edits, no stray scratch files, no commented-out code, and no
  debug leftovers.
- Update comments when touching code. Remove outdated, vague, or promotional comments; keep only
  comments that explain non-obvious invariants, math, or platform constraints.

## Release notes

GitHub release notes (`packaging/release-notes.md`) and every other Markdown file are in English.
The interface is the one place with Russian text, in `i18n.rs` and the in-app What's New dialog
(`crates/glint/src/ui/settings/whats_new.rs`).

GitHub (`packaging/release-notes.md`):

- Open `packaging/release-notes.md` with one plain sentence naming the release and its main theme.
- Group user-visible changes under clear sections: `New:`, `Changed:`, and `Fixed:` (omit any
  section that has no items).
- Write one concise bullet per change a user would notice: name the screen or control, say what was
  missing or wrong, and say what it does now.
- Do not compress a large release into vague summaries; list each meaningful feature, redesign, and
  bug fix explicitly.
- Leave out internal refactors unless they visibly change performance, stability, or platform
  support.
- Keep the `Which file to download:` section at the end with updated version numbers and file
  names.

In-app What's New (`crates/glint/src/ui/settings/whats_new.rs` and
`android/app/src/main/java/io/github/orphytype/glint/ui/screens/settings/WhatsNewDialog.kt`):

- Update `RELEASE_SECTIONS` (RUNE) and `CURRENT_WHATS_NEW` (native Kotlin Android) on every release
  to match `Cargo.toml` and `packaging/release-notes.md`.
- Keep both `ru` and `en` arrays up to date: Russian is shown when the app language is Russian,
  English when it is English.
- Keep it short: include only the most important points under `WhatsNewNew` ("Добавили"),
  `WhatsNewChanged` ("Изменили"), and `WhatsNewFixed` ("Исправили"), and omit empty sections.
- Follow the same plain-language rules above: name the screen or feature, describe what changed,
  and avoid filler.
