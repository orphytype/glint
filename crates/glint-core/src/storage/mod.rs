mod downloads;
mod io;
mod settings;
mod snapshots;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock, RwLock};

use serde::{Deserialize, Serialize};

pub use downloads::{DownloadStore, DownloadedTrack};
pub use io::{protect, unprotect};
pub use settings::{
    ACCENT_COUNT, FpsCap, HomePlayerLook, LyricLook, MiniStyle, PinnedSetting, PlayerLayout, QualityPref, Repeat, SEARCH_HISTORY, Settings, ShaderFps, ShaderQuality, SnowDensity,
    SnowStyle, StageLook, ThemeMode, UiScale, UiSoundLevel, UiSoundTheme, VolumeStyle, WaveLook, WaveTune,
};
pub use snapshots::{HomeSnapshot, LibrarySnapshot, PlaybackSnapshot};

/// Pluggable OS secret storage (Keychain / Credential Manager / Secret Service / Android Keystore).
///
/// Desktop hosts register their keychain adapter once at startup; mobile hosts (e.g. Kotlin on
/// Android) can plug in EncryptedSharedPreferences/Keystore or fall back to private file storage.
pub trait CredentialStore: Send + Sync + 'static {
    fn read(&self, service: &str) -> Option<Vec<u8>>;
    fn write(&self, service: &str, account: &str, secret: &[u8]) -> bool;
    fn delete(&self, service: &str) -> bool;
}

static CRED_STORE: OnceLock<Arc<dyn CredentialStore>> = OnceLock::new();

pub fn set_credential_store(store: Arc<dyn CredentialStore>) {
    let _ = CRED_STORE.set(store);
}

fn credential_store() -> Option<&'static Arc<dyn CredentialStore>> {
    CRED_STORE.get()
}

struct AndroidDirs {
    files: Option<PathBuf>,
    cache: Option<PathBuf>,
}

static ANDROID_DIRS: RwLock<AndroidDirs> = RwLock::new(AndroidDirs { files: None, cache: None });

/// Registers Android's `Context.getFilesDir()` and `Context.getCacheDir()` for `Store::open()`.
pub fn set_android_dirs(files_dir: impl Into<PathBuf>, cache_dir: impl Into<PathBuf>) {
    let files = files_dir.into();
    let cache = cache_dir.into();
    if files.is_absolute() && cache.is_absolute() {
        let mut guard = ANDROID_DIRS.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.files = Some(files);
        guard.cache = Some(cache);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalPlaylistData {
    pub local_tracks: Vec<crate::api::Track>,
    pub order: Vec<String>,
}

fn default_scale() -> f64 {
    1.0
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedWindow {
    pub position: (i32, i32),
    pub size: (u32, u32),
    #[serde(default = "default_scale")]
    pub scale: f64,
    pub maximized: bool,
}

const CRED_SERVICE: &str = "io.github.orphytype.glint";
const CRED_ACCOUNT: &str = "yandex-music";

fn resolve_dirs() -> (Option<(PathBuf, PathBuf)>, bool) {
    let rooted = |root: PathBuf| (root.join("config").join(io::APP_ID), root.join("cache").join(io::APP_ID));
    if let Some(root) = std::env::var_os("GLINT_DATA_DIR").filter(|v| !v.is_empty()) {
        return (Some(rooted(PathBuf::from(root))), true);
    }
    if let Some(root) = io::portable_root() {
        return (Some(rooted(root)), true);
    }
    if let Some(root) = std::env::var_os("RUNE_DIRS_ROOT").filter(|v| !v.is_empty()) {
        return (Some(rooted(PathBuf::from(root))), false);
    }
    (platform_dirs(), false)
}

#[cfg(target_os = "windows")]
fn platform_dirs() -> Option<(PathBuf, PathBuf)> {
    let env_dir = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = env_dir("USERPROFILE").or_else(|| {
        let mut drive = std::env::var_os("HOMEDRIVE").filter(|v| !v.is_empty())?;
        drive.push(std::env::var_os("HOMEPATH").filter(|v| !v.is_empty())?);
        Some(PathBuf::from(drive))
    });
    let roaming = env_dir("APPDATA").or_else(|| home.as_ref().map(|h| h.join("AppData").join("Roaming")))?;
    let local = env_dir("LOCALAPPDATA").or_else(|| home.as_ref().map(|h| h.join("AppData").join("Local")))?;
    Some((roaming.join(io::APP_ID), local.join(io::APP_ID).join("Cache")))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn platform_dirs() -> Option<(PathBuf, PathBuf)> {
    let home = std::env::var_os("HOME").filter(|v| !v.is_empty()).map(PathBuf::from)?;
    let library = home.join("Library");
    Some((library.join("Application Support").join(io::APP_ID), library.join("Caches").join(io::APP_ID)))
}

#[cfg(target_os = "android")]
fn platform_dirs() -> Option<(PathBuf, PathBuf)> {
    let guard = ANDROID_DIRS.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let files = guard.files.as_ref()?;
    let cache = guard.cache.as_ref()?;
    Some((files.join("config").join(io::APP_ID), cache.join(io::APP_ID)))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios", target_os = "android")))]
fn platform_dirs() -> Option<(PathBuf, PathBuf)> {
    let home = std::env::var_os("HOME").filter(|v| !v.is_empty()).map(PathBuf::from);
    let xdg =
        |k: &str, fallback: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home.as_ref().map(|h| h.join(fallback)));
    let config = xdg("XDG_CONFIG_HOME", ".config")?.join(io::APP_ID);
    let cache = xdg("XDG_CACHE_HOME", ".cache")?.join(io::APP_ID);
    Some((config, cache))
}

#[derive(Clone, Debug)]
pub struct Store {
    pub(super) config: Option<PathBuf>,
    pub(super) cache: Option<PathBuf>,
    default_cache: Option<PathBuf>,
    portable: bool,
}

impl Store {
    pub fn open() -> Store {
        let (dirs, portable) = resolve_dirs();
        match dirs {
            Some((cfg, cache)) => Store::open_at(cfg, cache, portable),
            None => Store { config: None, default_cache: None, cache: None, portable },
        }
    }

    /// Opens a store rooted at explicit `config` and `cache` directories (useful on Android/Kotlin).
    pub fn open_at(config: impl Into<PathBuf>, cache: impl Into<PathBuf>, portable: bool) -> Store {
        let cfg = config.into();
        let cache = cache.into();
        let _ = std::fs::create_dir_all(&cfg);
        let _ = std::fs::create_dir_all(&cache);
        Store { config: Some(cfg), default_cache: Some(cache.clone()), cache: Some(cache), portable }
    }

    pub fn none() -> Store {
        Store { config: None, cache: None, default_cache: None, portable: true }
    }

    pub fn cache_dir(&self) -> Option<PathBuf> {
        self.cache.as_ref().map(|c| c.join("metadata"))
    }

    pub fn downloads_dir(&self) -> Option<PathBuf> {
        self.cache.as_ref().map(|c| c.join("downloads"))
    }

    pub fn updates_dir(&self) -> Option<PathBuf> {
        #[cfg(target_os = "android")]
        let base = self.config.as_ref().or(self.cache.as_ref());
        #[cfg(not(target_os = "android"))]
        let base = self.cache.as_ref();
        base.map(|c| c.join("updates"))
    }

    pub fn cache_root(&self) -> Option<&std::path::Path> {
        self.cache.as_deref()
    }

    pub fn apply_cache_override(&mut self, custom: Option<&str>) {
        if let Some(raw) = custom.map(str::trim).filter(|p| !p.is_empty()) {
            let dir = PathBuf::from(raw);
            if std::fs::create_dir_all(&dir).is_ok() {
                self.cache = Some(dir);
                return;
            }
        }
        self.cache = self.default_cache.clone();
    }

    pub fn logs_dir(&self) -> Option<PathBuf> {
        self.config.as_ref().map(|d| d.join("logs"))
    }

    pub fn legacy_downloads_dir(&self) -> Option<PathBuf> {
        let cache = self.cache.as_ref()?;
        if cache.file_name().and_then(|n| n.to_str()) != Some("Cache") {
            return None;
        }
        let old = cache.parent()?.join("downloads");
        (old.is_dir() && Some(&old) != self.downloads_dir().as_ref()).then_some(old)
    }

    fn read_file(&self, name: &str) -> Option<PathBuf> {
        self.config.as_ref().map(|d| d.join(name))
    }

    fn write_file(&self, name: &str) -> Option<PathBuf> {
        let dir = self.config.as_ref()?;
        if !dir.is_dir() {
            std::fs::create_dir_all(dir).ok()?;
        }
        Some(dir.join(name))
    }

    pub fn load(&self) -> Settings {
        self.read_file("settings.json").and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<Settings>(&b).ok()).unwrap_or_default().sanitized()
    }

    pub fn save(&self, settings: &Settings) {
        let Some(path) = self.write_file("settings.json") else { return };
        if let Ok(json) = serde_json::to_vec_pretty(settings) {
            io::write_atomic(&path, &json);
        }
    }

    pub fn save_settings_async(&self, settings: Settings) {
        let Some(path) = self.config.as_ref().map(|d| d.join("settings.json")) else { return };
        io::enqueue_json_pretty(path, settings);
    }

    pub fn load_window(&self) -> Option<SavedWindow> {
        let bytes = std::fs::read(self.read_file("window.json")?).ok()?;
        serde_json::from_slice::<SavedWindow>(&bytes).ok().filter(|w| (200..=20000).contains(&w.size.0) && (200..=20000).contains(&w.size.1))
    }

    pub fn save_window(&self, window: &SavedWindow) {
        let Some(path) = self.write_file("window.json") else { return };
        if let Ok(json) = serde_json::to_vec_pretty(window) {
            io::write_atomic(&path, &json);
        }
    }

    pub fn load_local_playlists(&self) -> std::collections::BTreeMap<String, LocalPlaylistData> {
        self.read_file("playlists.json").and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save_local_playlists(&self, map: &std::collections::BTreeMap<String, LocalPlaylistData>) {
        let Some(path) = self.write_file("playlists.json") else { return };
        if let Ok(json) = serde_json::to_vec_pretty(map) {
            io::write_atomic(&path, &json);
        }
    }

    pub fn ynison_device_id(&self) -> String {
        if let Some(path) = self.read_file("ynison-device")
            && let Ok(id) = std::fs::read_to_string(&path)
        {
            let trimmed = id.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0u128, |d| d.as_nanos());
        let id = format!("{:032x}", nanos ^ (u128::from(std::process::id()) << 64));
        if let Some(path) = self.write_file("ynison-device") {
            io::write_atomic(&path, id.as_bytes());
        }
        id
    }

    fn system_creds(&self) -> Option<&'static Arc<dyn CredentialStore>> {
        if !self.portable && self.config.is_some() { credential_store() } else { None }
    }

    pub fn has_token(&self) -> bool {
        self.config.as_ref().is_some_and(|d| d.join("token.bin").is_file() || d.join(".token_stored").is_file())
    }

    pub fn load_token(&self) -> Option<String> {
        if let Some(creds) = self.system_creds() {
            if let Some(secret) = creds.read(CRED_SERVICE)
                && let Ok(token) = String::from_utf8(secret)
                && !token.trim().is_empty()
            {
                return Some(token);
            }
            if let Some(path) = self.read_file("token.bin")
                && let Ok(sealed) = std::fs::read(&path)
                && let Some(plain) = unprotect(&sealed)
                && let Ok(token) = String::from_utf8(plain)
                && !token.trim().is_empty()
            {
                if creds.write(CRED_SERVICE, CRED_ACCOUNT, token.as_bytes()) {
                    let _ = std::fs::remove_file(&path);
                    if let Some(marker) = self.write_file(".token_stored") {
                        io::write_atomic(&marker, b"1");
                    }
                }
                return Some(token);
            }
            return None;
        }
        let path = self.read_file("token.bin")?;
        let sealed = std::fs::read(path).ok()?;
        let plain = unprotect(&sealed)?;
        String::from_utf8(plain).ok().filter(|t| !t.trim().is_empty())
    }

    pub fn save_token(&self, token: Option<&str>) {
        if let Some(creds) = self.system_creds() {
            match token {
                Some(t) => {
                    if creds.write(CRED_SERVICE, CRED_ACCOUNT, t.as_bytes()) {
                        if let Some(marker) = self.write_file(".token_stored") {
                            io::write_atomic(&marker, b"1");
                        }
                        if let Some(legacy) = self.read_file("token.bin") {
                            let _ = std::fs::remove_file(legacy);
                        }
                        return;
                    }
                }
                None => {
                    let _ = creds.delete(CRED_SERVICE);
                    if let Some(marker) = self.write_file(".token_stored") {
                        let _ = std::fs::remove_file(marker);
                    }
                    if let Some(legacy) = self.write_file("token.bin") {
                        let _ = std::fs::remove_file(legacy);
                    }
                    return;
                }
            }
        }
        let Some(path) = self.write_file("token.bin") else { return };
        match token {
            Some(t) => {
                if let Some(sealed) = protect(t.as_bytes()) {
                    io::write_private(&path, &sealed);
                }
            }
            None => {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}
