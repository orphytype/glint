use glint_update::{Method, ReleaseInfo};

use crate::i18n::S;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Ui {
    #[default]
    Idle,
    Checking,
    Latest,
    Available(ReleaseInfo),
    Downloading {
        release: ReleaseInfo,
        done: u64,
        total: u64,
        verifying: bool,
    },
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Ready(ReleaseInfo),
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    NeedsPermission(ReleaseInfo),
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Installing,
    Failed(S),
}

impl Ui {
    pub fn busy(&self) -> bool {
        matches!(self, Ui::Checking | Ui::Downloading { .. } | Ui::Installing)
    }
}

#[cfg(not(target_os = "android"))]
impl crate::app::State {
    pub fn open_update_permission_settings(&mut self) {}

    pub fn retry_update(&mut self) {
        self.check_updates(true);
    }

    pub fn last_update_page_url(&self) -> Option<String> {
        self.updater.as_ref().and_then(Updater::last_page_url)
    }
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use std::sync::Arc;

    use glint_update::rune_update::machine::View;
    use glint_update::rune_update::platform::StageStep;
    use glint_update::rune_update::service::{Answer, Ticket};
    use glint_update::{ReleaseInfo, Service};
    use rune::Tx;

    use super::Ui;
    use crate::app::State;
    use crate::i18n::S;

    const FALLBACK_RELEASES_URL: &str = "https://github.com/orphytype/glint/releases";

    pub struct Updater {
        service: Service,
        manual_ticket: Option<Ticket>,
        manual_toast: bool,
        last_progress_rev: u64,
        toasted_version: Option<String>,
        saw_ready_once: bool,
    }

    impl Updater {
        pub fn start(state: &State) -> Option<Self> {
            if !glint_update::is_allowed(state.headless) {
                return None;
            }
            let app = state.app.clone()?;
            let waker: Arc<dyn Fn() + Send + Sync> = Arc::new(move || app.wake());
            let service = Service::start(env!("CARGO_PKG_VERSION"), state.store.updates_dir(), state.settings.auto_update, Some(waker));
            Some(Self { service, manual_ticket: None, manual_toast: false, last_progress_rev: 0, toasted_version: None, saw_ready_once: false })
        }

        pub fn last_page_url(&self) -> Option<String> {
            self.service.release_info().map(|r| r.page_url)
        }
    }

    fn release_for(service: &Service, version: &str) -> ReleaseInfo {
        if let Some(info) = service.release_info()
            && info.version.trim_start_matches(['v', 'V']) == version.trim_start_matches(['v', 'V'])
        {
            return info;
        }
        let clean = version.trim_start_matches(['v', 'V']);
        ReleaseInfo {
            version: clean.to_owned(),
            page_url: if clean.is_empty() { FALLBACK_RELEASES_URL.to_owned() } else { format!("{FALLBACK_RELEASES_URL}/tag/v{clean}") },
            notes: String::new(),
        }
    }

    fn classify_error(msg: &str) -> S {
        let lower = msg.to_ascii_lowercase();
        if lower.contains("dns") || lower.contains("connect") || lower.contains("timeout") || lower.contains("network") || lower.contains("unreachable") || lower.contains("tls") {
            S::Offline
        } else {
            S::UpdateFailed
        }
    }

    impl State {
        pub fn auto_check_updates(&mut self) {
            if self.updater.is_none() {
                self.updater = Updater::start(self);
            }
        }

        pub fn set_auto_update(&mut self, enabled: bool) {
            self.settings.auto_update = enabled;
            if let Some(u) = self.updater.as_mut() {
                u.service.set_auto_check_enabled(enabled);
            }
            self.mark_settings_dirty();
        }

        pub fn on_update_focus(&mut self, focused: bool) {
            if let Some(u) = self.updater.as_mut() {
                u.service.set_app_focused(focused);
            }
        }

        pub fn quitting_updater(&mut self) {
            if let Some(u) = self.updater.as_mut() {
                u.service.quitting();
                u.service.finish_quit();
            }
        }

        pub fn poll_updater(&mut self, tx: &mut Tx) -> bool {
            let Some(u) = self.updater.as_mut() else {
                return false;
            };
            let state_changed = u.service.poll();
            let prog_rev = u.service.progress_revision();
            let prog_changed = prog_rev != u.last_progress_rev;
            u.last_progress_rev = prog_rev;

            if let Some(attempt) = u.service.pending_quit_consent() {
                u.service.approve_quit(attempt);
            }
            if u.service.take_handoff_quit() {
                self.update = Ui::Installing;
                tx.quit();
                return true;
            }
            if let Some(err) = u.service.take_apply_error() {
                crate::diag_log::event("update", &format!("apply failed: {err}"));
            }

            let manual = u.manual_ticket.is_some();
            let mut finished_manual = false;
            if let Some(ticket) = u.manual_ticket
                && let Some(answer) = u.service.take_answer(ticket)
            {
                u.manual_ticket = None;
                finished_manual = true;
                match answer {
                    Answer::Checked(View::Error(e)) => {
                        crate::diag_log::event("update", &format!("check failed: {e}"));
                        let err = classify_error(&e);
                        let want_toast = u.manual_toast;
                        u.manual_toast = false;
                        self.update = Ui::Failed(err);
                        if want_toast {
                            let text = self.tr(err);
                            self.toast_error_in(crate::app::ToastGroup::Update, text);
                        }
                        return true;
                    }
                    Answer::Installed(Err(e)) => {
                        crate::diag_log::event("update", &format!("install failed: {e}"));
                        let err = classify_error(&e);
                        let want_toast = u.manual_toast;
                        u.manual_toast = false;
                        self.update = Ui::Failed(err);
                        if want_toast {
                            let text = self.tr(err);
                            self.toast_error_in(crate::app::ToastGroup::Update, text);
                        }
                        return true;
                    }
                    _ => {}
                }
            }

            if !state_changed && !prog_changed && !finished_manual {
                return false;
            }

            let snap = u.service.snapshot().clone();
            let next_ui = match &snap.state {
                View::Starting | View::Disabled | View::Idle => Ui::Idle,
                View::Checking => Ui::Checking,
                View::UpToDate => Ui::Latest,
                View::Downloading(ver) => {
                    let release = release_for(&u.service, ver);
                    let (done, total, verifying) = match snap.progress {
                        Some(p) => (p.downloaded, p.total, !matches!(p.step, StageStep::Downloading { .. })),
                        None => (0, 0, false),
                    };
                    Ui::Downloading { release, done, total, verifying }
                }
                View::Ready(ver) | View::Installed(ver) => Ui::Ready(release_for(&u.service, ver)),
                View::DownloadRequired(ver) => Ui::Available(release_for(&u.service, ver)),
                View::Installing(_) => Ui::Installing,
                View::Error(e) => {
                    crate::diag_log::event("update", &format!("error: {e}"));
                    if manual || finished_manual { Ui::Failed(classify_error(e)) } else { Ui::Idle }
                }
            };

            let mut toast_action: Option<(S, Option<String>)> = None;
            let mut toast_latest = false;
            let mut toast_err: Option<S> = None;
            let want_manual_toast = u.manual_toast && !matches!(next_ui, Ui::Checking | Ui::Idle);
            if want_manual_toast {
                u.manual_toast = false;
            }
            match &next_ui {
                Ui::Latest if want_manual_toast => {
                    toast_latest = true;
                }
                Ui::Failed(err) if want_manual_toast => {
                    toast_err = Some(*err);
                }
                Ui::Ready(info) => {
                    if want_manual_toast || (u.toasted_version.as_deref() != Some(info.version.as_str()) && !u.saw_ready_once) {
                        u.toasted_version = Some(info.version.clone());
                        crate::diag_log::event("update", &format!("ready version={}", info.version));
                        toast_action = Some((S::UpdateReadyToast, Some(info.version.clone())));
                    }
                    u.saw_ready_once = true;
                }
                Ui::Available(info) if want_manual_toast || u.toasted_version.as_deref() != Some(info.version.as_str()) => {
                    u.toasted_version = Some(info.version.clone());
                    crate::diag_log::event("update", &format!("available version={}", info.version));
                    toast_action = Some((S::UpdateToast, Some(info.version.clone())));
                }
                _ => {}
            }

            let changed = self.update != next_ui;
            self.update = next_ui;
            if toast_latest {
                let text = self.tr(S::UpToDate);
                self.toast_success_in(crate::app::ToastGroup::Update, text);
            } else if let Some(err) = toast_err {
                let text = self.tr(err);
                self.toast_error_in(crate::app::ToastGroup::Update, text);
            } else if let Some((msg, ver)) = toast_action {
                let text = match (msg, ver) {
                    (S::UpdateToast, Some(v)) if !v.is_empty() => format!("{} v{}", self.tr(S::UpdateAvailable), v.trim_start_matches(['v', 'V'])),
                    _ => self.tr(msg).to_owned(),
                };
                self.toast_with_action_in(crate::app::ToastGroup::Update, text, crate::app::ToastKind::Info, crate::app::ToastAction::OpenUpdates);
            }
            changed
        }

        pub fn check_updates(&mut self, by_hand: bool) {
            if self.update.busy() {
                if by_hand {
                    let text = self.tr(S::UpdateChecking);
                    self.toast_loading_in(crate::app::ToastGroup::Update, text);
                }
                return;
            }
            if self.updater.is_none() {
                self.updater = Updater::start(self);
            }
            let Some(u) = self.updater.as_mut() else {
                if by_hand {
                    let text = self.tr(S::UpdateUnavailable);
                    self.toast_in(crate::app::ToastGroup::Update, text);
                }
                return;
            };
            let ticket = u.service.check();
            if by_hand {
                u.manual_ticket = Some(ticket);
                u.manual_toast = true;
            }
            self.update = Ui::Checking;
            if by_hand {
                let text = self.tr(S::UpdateChecking);
                self.toast_loading_in(crate::app::ToastGroup::Update, text);
            }
        }

        pub fn install_update(&mut self) {
            let Some(u) = self.updater.as_mut() else {
                return;
            };
            let ticket = u.service.install();
            u.manual_ticket = Some(ticket);
            self.update = Ui::Installing;
        }
    }
}

#[cfg(not(target_os = "android"))]
pub use desktop::Updater;

#[cfg(target_os = "android")]
mod mobile {
    use std::time::{Duration, Instant};

    use glint_update::{Asset, Release, ReleaseInfo};
    use rune::Tx;

    use super::Ui;
    use crate::app::State;
    use crate::i18n::S;

    pub struct Updater {
        pending_asset: Option<Asset>,
        last_release: Option<ReleaseInfo>,
    }

    fn failure(e: &glint_update::Error) -> S {
        match e {
            glint_update::Error::Network(_) => S::Offline,
            _ => S::UpdateFailed,
        }
    }

    fn to_info(r: &Release) -> ReleaseInfo {
        ReleaseInfo { version: r.version.clone(), page_url: r.page_url.clone(), notes: r.notes.clone() }
    }

    impl State {
        pub fn auto_check_updates(&mut self) {
            if !glint_update::is_allowed(self.headless) || !self.settings.auto_update {
                return;
            }
            self.check_updates(false);
        }

        pub fn set_auto_update(&mut self, enabled: bool) {
            self.settings.auto_update = enabled;
            self.mark_settings_dirty();
        }

        pub fn on_update_focus(&mut self, _focused: bool) {}

        pub fn quitting_updater(&mut self) {}

        pub fn open_update_permission_settings(&mut self) {
            crate::platform::android::open_install_permission_settings();
        }

        pub fn retry_update(&mut self) {
            if self.updater.as_ref().and_then(|u| u.pending_asset.as_ref()).is_some() {
                self.install_update();
            } else {
                self.check_updates(true);
            }
        }

        pub fn last_update_page_url(&self) -> Option<String> {
            self.updater.as_ref().and_then(|u| u.last_release.as_ref()).map(|r| r.page_url.clone())
        }

        pub fn poll_updater(&mut self, _tx: &mut Tx) -> bool {
            let Some(ev) = crate::platform::android::take_install_event() else {
                return false;
            };
            let rel = self.updater.as_ref().and_then(|u| u.last_release.clone());
            match ev {
                crate::platform::android::ApkInstallEvent::Succeeded => {
                    self.update = Ui::Latest;
                }
                crate::platform::android::ApkInstallEvent::Resumed => {
                    self.update = Ui::Installing;
                }
                crate::platform::android::ApkInstallEvent::Aborted => {
                    if let Some(info) = rel {
                        self.update = Ui::Ready(info);
                    } else {
                        self.update = Ui::Idle;
                    }
                    let msg = self.tr(S::UpdateCancelled);
                    self.toast_in(crate::app::ToastGroup::Update, msg);
                }
                crate::platform::android::ApkInstallEvent::Failed => {
                    self.update = Ui::Failed(S::UpdateFailed);
                    let msg = self.tr(S::UpdateFailed);
                    self.toast_error_in(crate::app::ToastGroup::Update, msg);
                }
            }
            true
        }

        pub fn check_updates(&mut self, by_hand: bool) {
            if self.update.busy() || self.app.is_none() {
                return;
            }
            self.update = Ui::Checking;
            let method = self.update_method;
            let updates_dir = self.store.updates_dir();
            self.job(
                async move {
                    let release = glint_update::check(env!("CARGO_PKG_VERSION"), method).await?;
                    let ready = match release.as_ref().and_then(|r| r.asset.as_ref()) {
                        Some(asset) => glint_update::download_path(updates_dir.as_deref(), asset).map(|path| glint_update::is_verified(&path, asset)).unwrap_or(false),
                        None => false,
                    };
                    Ok::<_, glint_update::Error>((release, ready))
                },
                move |s, _, res| {
                    s.update = match res {
                        Ok((Some(release), ready)) => {
                            crate::diag_log::event("update", &format!("available version={}", release.version));
                            let info = to_info(&release);
                            s.updater = Some(Updater { pending_asset: release.asset, last_release: Some(info.clone()) });
                            if !by_hand {
                                let text = s.tr(S::UpdateToast);
                                s.toast_with_action_in(crate::app::ToastGroup::Update, text, crate::app::ToastKind::Info, crate::app::ToastAction::OpenUpdates);
                            }
                            if ready { Ui::Ready(info) } else { Ui::Available(info) }
                        }
                        Ok((None, _)) => Ui::Latest,
                        Err(e) if by_hand => {
                            crate::diag_log::event("update", &format!("check failed: {e}"));
                            Ui::Failed(failure(&e))
                        }
                        Err(_) => Ui::Idle,
                    };
                },
            );
        }

        pub fn install_update(&mut self) {
            if self.update.busy() {
                return;
            }
            let info = match self.update.clone() {
                Ui::Available(info) | Ui::Ready(info) | Ui::NeedsPermission(info) => info,
                Ui::Failed(_) => match self.updater.as_ref().and_then(|u| u.last_release.clone()) {
                    Some(info) => info,
                    None => {
                        self.check_updates(true);
                        return;
                    }
                },
                _ => return,
            };
            let asset = self.updater.as_ref().and_then(|u| u.pending_asset.clone());
            let (Some(asset), Some(app)) = (asset, self.app.clone()) else { return };
            let ready = matches!(self.update, Ui::Ready(_) | Ui::NeedsPermission(_));
            self.update = if ready { Ui::Installing } else { Ui::Downloading { release: info.clone(), done: 0, total: asset.size, verifying: false } };
            let progress_app = app.clone();
            let updates_dir = self.store.updates_dir();
            self.job(
                async move {
                    let dest = glint_update::download_path(updates_dir.as_deref(), &asset)?;
                    if !glint_update::is_verified(&dest, &asset) {
                        if let Some(dir) = dest.parent()
                            && let Ok(entries) = std::fs::read_dir(dir)
                        {
                            for entry in entries.flatten() {
                                let p = entry.path();
                                if p != dest && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("apk")) {
                                    let _ = std::fs::remove_file(p);
                                }
                            }
                        }
                        let mut last = Instant::now() - Duration::from_secs(1);
                        let info_for_progress = info.clone();
                        glint_update::download(&asset, &dest, move |done, total| {
                            if last.elapsed() >= Duration::from_millis(150) {
                                last = Instant::now();
                                let release = info_for_progress.clone();
                                progress_app.update(move |s, _| {
                                    if matches!(s.update, Ui::Downloading { .. } | Ui::Installing) {
                                        s.update = Ui::Downloading { release, done, total, verifying: false };
                                    }
                                });
                            }
                        })
                        .await?;
                        let verify_info = info.clone();
                        let total_sz = asset.size;
                        app.update(move |s, _| {
                            if matches!(s.update, Ui::Downloading { .. }) {
                                s.update = Ui::Downloading { release: verify_info, done: total_sz, total: total_sz, verifying: true };
                            }
                        });
                    }
                    let install_path = dest.clone();
                    let start = tokio::task::spawn_blocking(move || crate::platform::android::install_apk(&install_path))
                        .await
                        .unwrap_or(crate::platform::android::ApkInstallStart::Failed);
                    Ok::<(crate::platform::android::ApkInstallStart, ReleaseInfo), glint_update::Error>((start, info))
                },
                move |s, _tx, res| match res {
                    Ok((crate::platform::android::ApkInstallStart::Launched, _rel)) => {
                        s.update = Ui::Installing;
                    }
                    Ok((crate::platform::android::ApkInstallStart::NeedsPermission, rel)) => {
                        s.update = Ui::NeedsPermission(rel);
                        let msg = s.tr(S::UpdateNeedsPermSub);
                        s.toast_in(crate::app::ToastGroup::Update, msg);
                    }
                    Ok((crate::platform::android::ApkInstallStart::Failed, _rel)) => {
                        s.update = Ui::Failed(S::UpdateFailed);
                    }
                    Err(e) => s.update = Ui::Failed(failure(&e)),
                },
            );
        }
    }
}

#[cfg(target_os = "android")]
pub use mobile::Updater;

pub fn method() -> Method {
    Method::detect()
}
