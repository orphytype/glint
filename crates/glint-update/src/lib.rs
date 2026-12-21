#![forbid(unsafe_code)]

#[cfg(target_os = "android")]
mod android;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod desktop;
mod notes;

use std::path::PathBuf;

pub use rune_update;
use rune_update::policy::{StartInputs, decide};

#[cfg(target_os = "android")]
pub use android::{Asset, Error, Release, Result, check, download, download_path};
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub use desktop::Service;
pub(crate) use notes::clean_notes;

pub fn is_allowed(headless: bool) -> bool {
    let rooted = std::env::var_os("RUNE_DIRS_ROOT").is_some_and(|v| !v.is_empty());
    let harness_writes = std::env::args_os().any(|a| a == "--harness-writes");
    let opt_in = std::env::var_os("GLINT_ALLOW_UPDATE").is_some_and(|v| !v.is_empty());
    decide(StartInputs { headless, rooted, harness_writes, opt_in }).allowed()
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    WindowsInstaller,
    WindowsPortable,
    AppImage,
    MacApp,
    AndroidApk,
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

    pub fn can_install(self) -> bool {
        self != Method::Manual
    }
}

#[cfg(windows)]
pub(crate) fn is_windows_portable() -> bool {
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("glint.portable").is_file())).unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub page_url: String,
    pub notes: String,
}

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
