//! Desktop `rune-update` integration: wires `UpdaterService`, `UreqTransport`, `FileUpdateStore`,
//! and OS platform backends (Windows standard & portable, Linux, macOS).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rune_update::config::UpdaterConfig;
use rune_update::hooks::{DefaultHooks, UpdateHooks};
use rune_update::machine::Attempt;
use rune_update::model::BuildChannel;
use rune_update::platform::Platform;
use rune_update::service::{Answer, Snapshot, Ticket, UpdaterService};
use rune_update::store::{FileUpdateStore, MemoryUpdateStore, UpdateStore};
use rune_update::transport::{Transport, UreqTransport};
use rune_update::trust::{MacTeamPolicy, SignatureMode, TrustPolicy, WindowsPublisherPolicy};

use crate::ReleaseInfo;
use crate::feed::{GlintFeed, ReleaseStore};

/// Desktop updater service backed by `rune_update::service::UpdaterService`.
pub struct Service {
    inner: UpdaterService,
    releases: ReleaseStore,
}

impl Service {
    /// Starts the background updater service. `waker` wakes the UI thread whenever state changes.
    pub fn start(current_version: &str, updates_dir: Option<PathBuf>, auto_check: bool, waker: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        let mut config = UpdaterConfig::new("Glint", current_version);
        config.bundle_id = "io.github.orphytype.glint".to_owned();
        config.build_channel = if current_version.contains('-') { BuildChannel::Beta } else { BuildChannel::Stable };
        config.feed_channel = config.build_channel.default_feed_channel().to_owned();
        config.prewarm = true;
        config.auto_check = auto_check;
        config.install_on_quit = true;
        config.initial_delay = Duration::from_secs(3);
        config.check_interval = Duration::from_secs(3600);
        config.user_agent = Some(format!("Glint/{current_version}"));
        config.trust = TrustPolicy {
            ed25519_public_keys: Vec::new(),
            signature_mode: SignatureMode::Disabled,
            enforce_monotonic_sequence: false,
            mac_team: MacTeamPolicy::Disabled,
            windows_publisher: WindowsPublisherPolicy::Disabled,
        };
        if let Some(dir) = &updates_dir {
            config.updates_dir = Some(dir.clone());
        }

        let store: Arc<dyn UpdateStore> = match &updates_dir {
            Some(dir) => {
                let _ = std::fs::create_dir_all(dir);
                Arc::new(FileUpdateStore::new(dir.join("updater-store.json")))
            }
            None => Arc::new(MemoryUpdateStore::default()),
        };

        let releases = ReleaseStore::default();
        let feed_releases = releases.clone();
        let cfg_clone = config.clone();
        let store_clone = store.clone();
        let hooks: Arc<dyn UpdateHooks> = Arc::new(DefaultHooks);
        let hooks_clone = hooks.clone();

        let make = Box::new(move || build_platform(cfg_clone, feed_releases, store_clone, hooks_clone));

        let inner = UpdaterService::start(&config, make, Some(store), Some(hooks), None, waker);
        Self { inner, releases }
    }

    pub fn poll(&mut self) -> bool {
        self.inner.poll()
    }

    pub fn snapshot(&self) -> &Snapshot {
        self.inner.snapshot()
    }

    pub fn progress_revision(&self) -> u64 {
        self.inner.progress_revision()
    }

    pub fn release_info(&self) -> Option<ReleaseInfo> {
        self.releases.get()
    }

    pub fn check(&mut self) -> Ticket {
        self.inner.check()
    }

    pub fn install(&mut self) -> Ticket {
        self.inner.install()
    }

    pub fn take_answer(&mut self, t: Ticket) -> Option<Answer> {
        self.inner.take_answer(t)
    }

    pub fn set_auto_check_enabled(&mut self, enabled: bool) {
        self.inner.set_auto_check_enabled(enabled);
    }

    pub fn set_app_focused(&mut self, focused: bool) {
        self.inner.set_app_focused(focused);
    }

    pub fn pending_quit_consent(&self) -> Option<Attempt> {
        self.inner.pending_quit_consent()
    }

    pub fn approve_quit(&mut self, attempt: Attempt) {
        self.inner.approve_quit(attempt);
    }

    pub fn take_handoff_quit(&mut self) -> bool {
        self.inner.take_handoff_quit()
    }

    pub fn take_apply_error(&mut self) -> Option<String> {
        self.inner.take_apply_error()
    }

    pub fn quitting(&mut self) -> bool {
        self.inner.quitting()
    }

    pub fn finish_quit(&mut self) {
        self.inner.finish_quit();
    }
}

fn build_platform(config: UpdaterConfig, releases: ReleaseStore, store: Arc<dyn UpdateStore>, hooks: Arc<dyn UpdateHooks>) -> Option<Arc<dyn Platform>> {
    let exe = std::env::current_exe().ok()?;
    let feed = Arc::new(GlintFeed::new(releases));
    let transport: Arc<dyn Transport> = Arc::new(UreqTransport::new());

    #[cfg(windows)]
    {
        if crate::is_windows_portable() {
            return win_portable::PortableWindowsPlatform::build(&exe, config, feed, transport, store).map(|p| p as Arc<dyn Platform>);
        }
        let opts = rune_update::windows::WindowsOptions { force_owned: true, ..Default::default() };
        let inner = rune_update::windows::WindowsPlatform::build(&exe, config, feed, transport, Some(store), Some(hooks), opts)?;
        Some(Arc::new(win_installed::GlintWindowsPlatform { inner }))
    }

    #[cfg(target_os = "linux")]
    {
        let mut lcfg = rune_update::linux::LinuxUpdateConfig::from_updater(&config);
        lcfg.allow_local_channel = true;
        let plat = rune_update::linux::Linux::new(&exe, lcfg, feed, transport, store, hooks)?;
        Some(Arc::new(plat))
    }

    #[cfg(target_os = "macos")]
    {
        let engine = Arc::new(rune_update::engine::UpdateEngine::new(config.clone(), feed, transport, store));
        let mcfg = rune_update::macos::MacUpdateConfig { skip_gatekeeper: true, allow_any_bundle_id: true, ..Default::default() };
        let plat = rune_update::macos::MacPlatform::with_engine(&exe, config, mcfg, engine, hooks)?;
        Some(Arc::new(plat))
    }

    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = (exe, config, feed, transport, store, hooks);
        None
    }
}

#[cfg(windows)]
mod win_installed {
    use std::sync::Arc;

    use rune_update::machine::Target;
    use rune_update::platform::{LastApplyFailure, Platform, Report};
    use rune_update::windows::WindowsPlatform;

    /// Wraps `WindowsPlatform` for standard Inno Setup installs: strips `glint.portable` if the
    /// staged archive came from the portable zip, and preserves `unins000.*` across directory swap.
    pub(super) struct GlintWindowsPlatform {
        pub(super) inner: Arc<WindowsPlatform>,
    }

    impl Platform for GlintWindowsPlatform {
        fn version(&self) -> &str {
            self.inner.version()
        }

        fn check(&self) -> Result<Option<Target>, String> {
            self.inner.check()
        }

        fn stage(&self, report: Report<'_>) -> Result<(), String> {
            self.inner.stage(report)?;
            if let Some(staged_dir) = self.inner.staged_dir() {
                // Never let a portable zip marker turn an installed copy into a portable one.
                let _ = std::fs::remove_file(staged_dir.join("glint.portable"));
                // Keep Inno Setup's uninstaller files inside the install folder across swaps.
                for name in ["unins000.exe", "unins000.dat"] {
                    let src = self.inner.root().join(name);
                    let dst = staged_dir.join(name);
                    if src.is_file() && !dst.exists() {
                        let _ = std::fs::copy(&src, &dst);
                    }
                }
            }
            Ok(())
        }

        fn install(&self) -> Result<(), String> {
            self.inner.install()
        }

        fn relaunches(&self) -> bool {
            self.inner.relaunches()
        }

        fn supports_install_on_quit(&self) -> bool {
            self.inner.supports_install_on_quit()
        }

        fn installs_on_quit(&self) -> bool {
            self.inner.installs_on_quit()
        }

        fn install_on_quit(&self) {
            self.inner.install_on_quit();
        }

        fn auto_install(&self) -> bool {
            self.inner.auto_install()
        }

        fn external(&self) -> bool {
            self.inner.external()
        }

        fn external_install(&self, url: &str) -> Result<(), String> {
            self.inner.external_install(url)
        }

        fn external_install_system(&self, url: &str) -> Result<(), String> {
            self.inner.external_install_system(url)
        }

        fn fallback_download_url(&self) -> Option<String> {
            self.inner.fallback_download_url()
        }

        fn has_staged(&self) -> bool {
            self.inner.has_staged()
        }

        fn take_last_error(&self) -> Option<String> {
            self.inner.take_last_error()
        }

        fn peek_last_apply_failure(&self) -> Option<LastApplyFailure> {
            self.inner.peek_last_apply_failure()
        }

        fn clear_last_apply_failure(&self) {
            self.inner.clear_last_apply_failure();
        }

        fn take_last_apply_failure(&self) -> Option<LastApplyFailure> {
            self.inner.take_last_apply_failure()
        }

        fn pending_version_digest(&self) -> Option<(String, Option<String>)> {
            self.inner.pending_version_digest()
        }

        fn staged_digest(&self) -> Option<String> {
            self.inner.staged_digest()
        }

        fn is_install_intact(&self) -> bool {
            self.inner.is_install_intact()
        }

        fn stage_allows_external_fallback(&self) -> bool {
            self.inner.stage_allows_external_fallback()
        }
    }
}

#[cfg(windows)]
mod win_portable {
    use std::ffi::OsString;
    use std::os::windows::process::CommandExt as _;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::{Arc, Mutex};

    use rune_update::config::UpdaterConfig;
    use rune_update::engine::UpdateEngine;
    use rune_update::feed::{Feed, FeedCandidate, FeedOutcome};
    use rune_update::machine::Target;
    use rune_update::model::{DeliveryMode, InstallKind, PayloadFormat, TargetArch, TargetOs, TargetPlatform, UpdateError};
    use rune_update::platform::{Platform, Report, StageStep};
    use rune_update::store::UpdateStore;
    use rune_update::transport::Transport;

    const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;

    #[derive(Clone)]
    struct StagedPortable {
        version: String,
        sha256: String,
        exe_path: PathBuf,
        dir: PathBuf,
    }

    /// Windows portable backend powered by `rune-update`'s `UpdateEngine`: stages and prewarms
    /// `glint.exe` in the background and swaps only the executable on restart, keeping `data/` and
    /// `glint.portable` untouched.
    pub(super) struct PortableWindowsPlatform {
        config: UpdaterConfig,
        engine: UpdateEngine,
        exe_path: PathBuf,
        exe_name: String,
        updates_dir: PathBuf,
        found: Mutex<Option<FeedCandidate>>,
        staged: Mutex<Option<StagedPortable>>,
    }

    impl PortableWindowsPlatform {
        pub(super) fn build(exe: &Path, config: UpdaterConfig, feed: Arc<dyn Feed>, transport: Arc<dyn Transport>, store: Arc<dyn UpdateStore>) -> Option<Arc<Self>> {
            let exe_name = exe.file_name()?.to_string_lossy().into_owned();
            let updates_dir = config.updates_dir.clone().unwrap_or_else(|| std::env::temp_dir().join("glint-update-portable"));
            let _ = std::fs::create_dir_all(&updates_dir);
            let engine = UpdateEngine::new(config.clone(), feed, transport, store);
            Some(Arc::new(Self { config, engine, exe_path: exe.to_path_buf(), exe_name, updates_dir, found: Mutex::new(None), staged: Mutex::new(None) }))
        }

        fn swap_exe(&self, relaunch: bool) -> Result<(), String> {
            let staged = self.staged.lock().ok().and_then(|g| g.clone()).ok_or_else(|| "No staged update ready to install.".to_owned())?;
            if !staged.exe_path.is_file() {
                return Err("Staged update executable is missing.".to_owned());
            }
            let new_tmp = with_suffix(&self.exe_path, ".new");
            let old_tmp = with_suffix(&self.exe_path, ".old");
            let _ = std::fs::remove_file(&new_tmp);
            let _ = std::fs::remove_file(&old_tmp);
            // Place staged exe onto the target volume first so the final swap is a rename.
            if std::fs::rename(&staged.exe_path, &new_tmp).is_err() {
                std::fs::copy(&staged.exe_path, &new_tmp).map_err(|e| format!("could not copy staged executable: {e}"))?;
            }
            if let Err(e) = std::fs::rename(&self.exe_path, &old_tmp) {
                let _ = std::fs::remove_file(&new_tmp);
                return Err(format!("could not move running executable aside: {e}"));
            }
            if let Err(e) = std::fs::rename(&new_tmp, &self.exe_path) {
                let _ = std::fs::rename(&old_tmp, &self.exe_path);
                let _ = std::fs::remove_file(&new_tmp);
                return Err(format!("could not place updated executable: {e}"));
            }
            let _ = std::fs::remove_dir_all(&staged.dir);
            if relaunch {
                let args: Vec<OsString> = std::env::args_os().skip(1).collect();
                Command::new(&self.exe_path).args(args).creation_flags(DETACHED).spawn().map_err(|e| format!("could not start updated executable: {e}"))?;
            }
            Ok(())
        }
    }

    impl Platform for PortableWindowsPlatform {
        fn version(&self) -> &str {
            &self.config.current_version
        }

        fn check(&self) -> Result<Option<Target>, String> {
            let plat = TargetPlatform { os: TargetOs::Windows, arch: TargetArch::current().unwrap_or(TargetArch::X86_64), install: InstallKind::WindowsBundle };
            match self.engine.check_feed(plat, &[]).map_err(|e| e.to_string())? {
                FeedOutcome::UpToDate | FeedOutcome::NotModified | FeedOutcome::NoTarget | FeedOutcome::RolloutDeferred { .. } => Ok(None),
                FeedOutcome::Available(cand) => {
                    let target = match &cand.offer.delivery {
                        DeliveryMode::InAppRestart => Target::Restart(cand.offer.version.clone()),
                        DeliveryMode::ExternalDownload { url } => Target::External { version: cand.offer.version.clone(), url: url.clone() },
                        DeliveryMode::AlreadyInstalled => Target::Installed(cand.offer.version.clone()),
                    };
                    if let Ok(mut g) = self.found.lock() {
                        *g = Some(*cand);
                    }
                    Ok(Some(target))
                }
            }
        }

        fn stage(&self, report: Report<'_>) -> Result<(), String> {
            let cand = self.found.lock().ok().and_then(|g| g.clone()).ok_or_else(|| "No update candidate available to stage.".to_owned())?;
            let payload = cand.offer.payload.as_ref().ok_or_else(|| "Update release has no downloadable archive.".to_owned())?;
            let target_sha = payload.checksum.to_hex();
            if let Ok(g) = self.staged.lock()
                && let Some(st) = g.as_ref()
                && st.version == cand.offer.version
                && st.sha256.eq_ignore_ascii_case(&target_sha)
                && st.exe_path.is_file()
            {
                return Ok(());
            }

            let stage_dir = self.updates_dir.join(format!("portable-{}", &target_sha[..target_sha.len().min(12)]));
            let _ = std::fs::remove_dir_all(&stage_dir);
            std::fs::create_dir_all(&stage_dir).map_err(|e| format!("could not create staging folder: {e}"))?;

            let unpacked = match payload.format {
                PayloadFormat::TarZst | PayloadFormat::Zip => self.engine.stream_or_unpack_archive(
                    payload,
                    &stage_dir,
                    rune_update::tar_zst::Policy::default(),
                    |zip, into| unpack_zip_system(zip, into).map_err(UpdateError::io),
                    report,
                ),
                other => Err(UpdateError::unsupported(format!("unsupported portable payload: {other:?}"))),
            };
            if let Err(e) = unpacked {
                let _ = std::fs::remove_dir_all(&stage_dir);
                return Err(e.to_string());
            }

            report(StageStep::Verifying, 0, 0);
            let Some(exe_path) = find_exe(&stage_dir, &self.exe_name) else {
                let _ = std::fs::remove_dir_all(&stage_dir);
                return Err(format!("update archive has no {}", self.exe_name));
            };
            if self.config.prewarm {
                rune_update::windows::first_start(&exe_path);
            }
            if let Ok(mut g) = self.staged.lock()
                && let Some(prev) = g.replace(StagedPortable { version: cand.offer.version, sha256: target_sha, exe_path, dir: stage_dir })
            {
                let _ = std::fs::remove_dir_all(prev.dir);
            }
            Ok(())
        }

        fn install(&self) -> Result<(), String> {
            self.swap_exe(true)
        }

        fn relaunches(&self) -> bool {
            true
        }

        fn supports_install_on_quit(&self) -> bool {
            true
        }

        fn install_on_quit(&self) {
            let _ = self.swap_exe(false);
        }

        fn has_staged(&self) -> bool {
            self.staged.lock().ok().is_some_and(|g| g.as_ref().is_some_and(|s| s.exe_path.is_file()))
        }

        fn staged_digest(&self) -> Option<String> {
            self.staged.lock().ok().and_then(|g| g.as_ref().map(|s| s.sha256.clone()))
        }
    }

    fn unpack_zip_system(zip: &Path, into: &Path) -> Result<(), String> {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let tar = std::env::var_os("SystemRoot").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows")).join("System32").join("tar.exe");
        let status = Command::new(tar).arg("-xf").arg(zip).arg("-C").arg(into).creation_flags(CREATE_NO_WINDOW).status().map_err(|e| format!("could not run tar.exe: {e}"))?;
        if status.success() { Ok(()) } else { Err(format!("tar.exe exited with {status}")) }
    }

    fn find_exe(dir: &Path, name: &str) -> Option<PathBuf> {
        let direct = dir.join(name);
        if direct.is_file() {
            return Some(direct);
        }
        for entry in std::fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let nested = path.join(name);
                if nested.is_file() {
                    return Some(nested);
                }
            }
        }
        None
    }

    fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
        let mut s = path.as_os_str().to_owned();
        s.push(suffix);
        PathBuf::from(s)
    }
}
