//! Self-updater for Glint built on `rune-update`.
//!
//! Desktop builds run `rune_update::service::UpdaterService` off the UI thread: checks, verified
//! streaming downloads, prewarming, atomic swaps, rollback, and install-on-quit are all handled by
//! `rune-update`. Android keeps a verified APK downloader handed off to the system installer.

#[cfg(target_os = "android")]
mod android;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod desktop;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod feed;

use std::path::PathBuf;

pub use rune_update;
use rune_update::policy::{StartInputs, decide};

#[cfg(target_os = "android")]
pub use android::{Asset, Error, Release, Result, check, download, download_path};
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub use desktop::Service;

/// Evaluates RUNE's updater start policy (`headless`, `RUNE_DIRS_ROOT`, `--harness-writes`).
pub fn is_allowed(headless: bool) -> bool {
    let rooted = std::env::var_os("RUNE_DIRS_ROOT").is_some_and(|v| !v.is_empty());
    let harness_writes = std::env::args_os().any(|a| a == "--harness-writes");
    let opt_in = std::env::var_os("GLINT_ALLOW_UPDATE").is_some_and(|v| !v.is_empty());
    decide(StartInputs { headless, rooted, harness_writes, opt_in }).allowed()
}

/// Handles `--apply-update` (and Linux `--install-linux` / `--uninstall-linux`) early in startup
/// before single-instance locking or GUI initialization.
pub fn handle_apply_cli(data_dir: impl FnOnce() -> Option<PathBuf>) {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        let cfg = rune_update::apply::ApplyHostConfig::new(data_dir);
        rune_update::apply::run_if_asked_with(cfg);
    }
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    {
        let _ = data_dir;
    }
}

/// How this copy of Glint was installed, which decides whether updates swap in place or open a
/// manual download link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Windows installed copy: staged and swapped atomically by `rune-update`.
    WindowsInstaller,
    /// Windows portable copy (`glint.portable` beside `glint.exe`): swaps `glint.exe` in place,
    /// keeping `data/` untouched.
    WindowsPortable,
    /// Linux writable AppImage or unpacked user install: swapped atomically by `rune-update`.
    AppImage,
    /// macOS `.app` bundle: staged and swapped atomically when an archive asset exists.
    MacApp,
    /// Android APK: verified download handed off to the system PackageInstaller / release page.
    AndroidApk,
    /// System package or build from source: opens the release page for manual updates.
    Manual,
}

impl Method {
    pub fn detect() -> Method {
        #[cfg(windows)]
        {
            if is_windows_portable() { Method::WindowsPortable } else { Method::WindowsInstaller }
        }
        #[cfg(target_os = "linux")]
        {
            if std::env::var_os("APPIMAGE").map(PathBuf::from).is_some_and(|p| p.is_file()) { Method::AppImage } else { Method::Manual }
        }
        #[cfg(target_os = "macos")]
        {
            let in_bundle = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).is_some_and(|p| rune_update::macos::bundle_root_from_exe(&p).is_some());
            if in_bundle { Method::MacApp } else { Method::Manual }
        }
        #[cfg(target_os = "android")]
        {
            Method::AndroidApk
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos", target_os = "android")))]
        {
            Method::Manual
        }
    }

    /// Whether Glint can apply an update itself on this install.
    pub fn can_install(self) -> bool {
        self != Method::Manual
    }
}

#[cfg(windows)]
pub(crate) fn is_windows_portable() -> bool {
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("glint.portable").is_file())).unwrap_or(false)
}

/// Release metadata shown in the update popover and Settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// `0.15.0`, without the `v` of the tag.
    pub version: String,
    /// The release page on GitHub.
    pub page_url: String,
    /// Plain-text release notes from the GitHub release body.
    pub notes: String,
}

/// Removes leftover files from previous portable swaps or Android downloads.
pub fn cleanup() {
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        let mut old = exe.as_os_str().to_owned();
        old.push(".old");
        let _ = std::fs::remove_file(PathBuf::from(old));
        let mut new = exe.as_os_str().to_owned();
        new.push(".new");
        let _ = std::fs::remove_file(PathBuf::from(new));
    }
    #[cfg(target_os = "android")]
    {
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join("glint-update"));
    }
}

/// Turns a GitHub Markdown release body into concise plain text for the update popover, stopping
/// before the download-file table section.
pub(crate) fn clean_notes(body: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in body.lines() {
        let trimmed = raw.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("## which file") || lower.starts_with("### which file") || lower.starts_with("which file to download") {
            break;
        }
        if trimmed.is_empty() || trimmed.starts_with("---") || trimmed.starts_with('|') {
            continue;
        }
        let stripped = trimmed.trim_start_matches('#').trim();
        let plain = if let Some(rest) = stripped.strip_prefix("- ").or_else(|| stripped.strip_prefix("* ")) { format!("• {}", strip_md(rest)) } else { strip_md(stripped) };
        if !plain.is_empty() {
            lines.push(plain);
        }
        if lines.len() >= 12 {
            break;
        }
    }
    lines.join("\n")
}

fn strip_md(s: &str) -> String {
    s.replace("**", "").replace('`', "").trim().to_owned()
}
