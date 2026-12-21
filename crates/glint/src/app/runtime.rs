//! Core runtime helpers, settings persistence, toasts, and the per-frame `tick`.

use std::future::Future;

use rune::Tx;
use ym_api::Track;

use super::{APP_URL, DownloadState, Load, Page, PinnedItem, Session, Source, State, Toast, ToastAction, ToastKind};
use crate::i18n::{Lang, S};
use crate::net::{self, Backend};
use crate::store::ThemeMode;
use crate::theme::{self, Pal};

impl State {
    pub fn resize_settles_in(&self) -> f64 {
        self.resized_at.get() + 0.12 - self.now
    }

    /// Updates cached OS network reachability (Wi-Fi, cellular, offline) from RUNE.
    pub fn on_network_change(&mut self, status: rune::NetworkStatus) {
        let was_online = self.network.online;
        self.network = status;
        if !was_online && status.online {
            self.retry_current_page();
            self.backfill_offline_art();
            let msg = match self.lang {
                Lang::Ru => "Сеть восстановлена",
                Lang::En => "Back online",
            };
            self.toast(msg);
        }
    }

    /// Releases off-screen decoded art and backdrop caches when the OS signals memory pressure
    /// (for example Android `onTrimMemory`).
    pub fn trim_memory_pressure(&mut self, tx: &mut Tx) {
        let mut keep = Vec::with_capacity(2);
        if let Some(tpl) = self.current().and_then(|t| t.cover_template()) {
            if let Some(md) = State::cover_key(Some(tpl)) {
                keep.push(md);
            }
            if let Some(lg) = State::cover_key_px(Some(tpl), crate::art::COVER_LG) {
                keep.push(lg);
            }
        }
        let refs: Vec<&str> = keep.iter().map(String::as_str).collect();
        let _ = self.art.trim_offscreen(&refs);
        crate::ui::blobs::clear_cache();
        tx.request_cold_trim();
        self.log_mem("memory-warning");
    }

    pub fn is_resizing(&self) -> bool {
        self.resize_settles_in() > 0.0
    }

    /// Runs `fut` on the background runtime and applies its result on the UI thread.
    pub fn job<T: Send + 'static>(&self, fut: impl Future<Output = T> + Send + 'static, apply: impl FnOnce(&mut State, &mut Tx, T) + Send + 'static) {
        let Some(app) = self.app.clone() else { return };
        net::spawn(async move {
            let out = fut.await;
            app.update(move |s, tx| {
                let was = s.track_mark();
                apply(s, tx, out);
                s.animate_if_moved(tx, &was);
            });
        });
    }

    /// Which track plays: its place in the queue and its id.
    pub fn track_mark(&self) -> (Option<usize>, Option<String>) {
        (self.player.index, self.current().map(|t| t.id.clone()))
    }

    /// When the playing track changed since `was`, asks for motion. A commit no press caused
    /// (a load finishing, the audio reaching the end, a media key) lands at once otherwise, and
    /// the queue and the backdrop would jump to the new track.
    pub fn animate_if_moved(&self, tx: &mut Tx, was: &(Option<usize>, Option<String>)) {
        if &self.track_mark() != was && !self.settings.reduce_motion {
            tx.animated();
        }
    }

    pub fn tr(&self, s: S) -> &'static str {
        s.get(self.lang)
    }

    pub fn pal(&self) -> Pal {
        Pal::new(theme::accent_srgb(self.settings.accent, self.palette.accent))
    }

    /// Whether the light theme is active (either explicitly or via the system theme).
    pub fn is_light(&self) -> bool {
        match self.settings.theme {
            ThemeMode::Dark => false,
            ThemeMode::Light => true,
            ThemeMode::System => self.sys_light.get(),
        }
    }

    /// Opens or closes the Now Playing page and records the transition in navigation history.
    ///
    /// The open player is one step on top of the page under it. Closing it steps back off it, so
    /// forward opens it again. It never leaves an "open player" entry in the back history:
    /// otherwise back would reopen the player after every close and the pages behind it could
    /// not be reached.
    pub fn set_np(&mut self, open: bool) {
        let open = open && self.current().is_some();
        self.menu_open = false;
        self.tmenu_open = false;
        self.close_volume();
        self.blur_edits();
        let was_open = self.np_open;
        if was_open != open {
            if open {
                self.save_current_scroll();
            }
            let under = (self.page.clone(), false);
            let over = (self.page.clone(), true);
            if open {
                if self.forward.last() == Some(&over) {
                    self.forward.pop();
                } else {
                    self.forward.clear();
                }
                self.history.push(under);
                if self.history.len() > 40 {
                    self.history.remove(0);
                }
            } else if self.history.last() == Some(&under) {
                self.history.pop();
                self.forward.push(over);
            }
            crate::diag_log::event("ui", if open { "np open" } else { "np close" });
            self.log_mem(if open { "np:open" } else { "np:close" });
        }
        self.np_open = open;
        if was_open && !open {
            self.restore_current_scroll();
        }
        if !open {
            // Drop Now Playing's 600x600 hero texture shortly after the collapse spring finishes.
            self.art_trim_at = Some(self.now + 0.25);
        }
        if self.settings.reduce_motion {
            self.np = super::Pop { t: if open { 1.0 } else { 0.0 }, v: 0.0 };
        }
    }

    pub fn set_sleep_minutes(&mut self, mins: u32) {
        self.sleep_end_of_track = false;
        self.sleep_until = Some(self.now + f64::from(mins) * 60.0);
        crate::haptic::light();
        let text = format!("{}: {} {}", self.tr(S::SleepSet), mins, self.tr(S::SleepMinShort));
        self.toast(text);
    }

    pub fn set_sleep_end_of_track(&mut self) {
        self.sleep_until = None;
        self.sleep_end_of_track = true;
        crate::haptic::light();
        let text = format!("{}: {}", self.tr(S::SleepSet), self.tr(S::SleepEndOfTrack));
        self.toast(text);
    }

    pub fn clear_sleep_timer(&mut self) {
        self.sleep_until = None;
        self.sleep_end_of_track = false;
        crate::haptic::light();
        let text = self.tr(S::SleepCleared);
        self.toast(text);
    }

    pub fn sleep_timer_active(&self) -> bool {
        self.sleep_end_of_track || self.sleep_until.is_some()
    }

    pub fn sleep_remaining_mins(&self) -> Option<u32> {
        let until = self.sleep_until?;
        let left = (until - self.now).max(0.0);
        Some(((left / 60.0).ceil() as u32).max(1))
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Info, None, 2.7);
    }

    pub fn toast_success(&mut self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Success, None, 2.4);
    }

    #[cfg(feature = "dev-tools")]
    pub fn toast_error(&mut self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Error, None, 3.8);
    }

    pub fn toast_with_action(&mut self, text: impl Into<String>, kind: ToastKind, action: ToastAction) {
        self.push_toast(text, kind, Some(action), 4.8);
    }

    fn push_toast(&mut self, text: impl Into<String>, kind: ToastKind, action: Option<ToastAction>, duration: f64) {
        let text = text.into();
        if let Some(existing) = self.toasts.iter_mut().rev().find(|t| !t.closing && t.kind == kind && t.text == text) {
            existing.born = self.now;
            existing.duration = existing.duration.max(duration);
            existing.shake_at = self.now;
            if action.is_some() {
                existing.action = action;
            }
            self.island_last = Some(existing.clone());
            self.toast_drag_y = super::Pop::default();
            self.toast_dragging = false;
            return;
        }
        self.toast_seq += 1;
        let error = kind == ToastKind::Error;
        let instant = self.settings.reduce_motion || self.headless;
        let t =
            Toast { id: self.toast_seq, text, kind, action, born: self.now, duration, error, shake_at: -10.0, closing: false, pop_t: if instant { 1.0 } else { 0.0 }, pop_v: 0.0 };
        self.island_last = Some(t.clone());
        self.toast_drag_y = super::Pop::default();
        self.toast_dragging = false;
        self.toasts.push(t);
        let mut active = self.toasts.iter().filter(|x| !x.closing).count();
        for x in &mut self.toasts {
            if active <= 4 {
                break;
            }
            if !x.closing {
                x.closing = true;
                active -= 1;
            }
        }
    }

    pub fn dismiss_toast(&mut self) {
        if self.settings.reduce_motion || self.headless {
            self.toasts.clear();
        } else {
            for t in &mut self.toasts {
                t.closing = true;
            }
        }
        if let Some(last) = &mut self.island_last {
            last.action = None;
        }
        self.toast_hover = false;
        self.toast_dragging = false;
    }

    pub fn dismiss_toast_by_id(&mut self, id: u64) {
        if self.settings.reduce_motion || self.headless {
            self.toasts.retain(|t| t.id != id);
        } else if let Some(t) = self.toasts.iter_mut().find(|t| t.id == id) {
            t.closing = true;
        }
        if let Some(last) = &mut self.island_last
            && last.id == id
        {
            last.action = None;
        }
        if !self.toasts.iter().any(|t| !t.closing) {
            self.toast_hover = false;
        }
    }

    pub fn run_toast_action(&mut self) {
        let id = self.toasts.iter().rev().find(|t| !t.closing).map(|t| t.id);
        if let Some(id) = id {
            self.run_toast_action_by_id(id);
            return;
        }
        let action = self.island_last.as_mut().and_then(|t| t.action.take());
        self.dismiss_toast();
        self.apply_toast_action(action);
    }

    pub fn run_toast_action_by_id(&mut self, id: u64) {
        let action = self.toasts.iter_mut().find(|t| t.id == id && !t.closing).and_then(|t| t.action.take());
        if action.is_some() {
            // Drop the acted toast immediately so it never flashes or collides with the replacement toast.
            self.toasts.retain(|t| t.id != id);
            if let Some(last) = &mut self.island_last
                && last.id == id
            {
                last.action = None;
            }
            if !self.toasts.iter().any(|t| !t.closing) {
                self.toast_hover = false;
            }
            self.apply_toast_action(action);
        } else {
            self.dismiss_toast_by_id(id);
        }
    }

    fn apply_toast_action(&mut self, action: Option<ToastAction>) {
        if let Some(act) = action {
            match act {
                ToastAction::UndoDislike(track) => {
                    self.undislike_track(&track);
                }
            }
        }
    }

    pub fn blizzard_active(&self) -> bool {
        !self.settings.reduce_motion && !self.headless && self.blizzard_at >= 0.0 && (self.now - self.blizzard_at) < 2.45
    }

    pub fn check_new_year_greeting(&mut self) {
        if self.headless || self.new_year_open {
            return;
        }
        let Some((year, month, day, _hour)) = local_calendar_date() else { return };
        if month == 12 && day >= 15 {
            let target_year = year.saturating_add(1);
            if self.settings.new_year_upcoming_greeted < target_year && self.settings.new_year_greeted < target_year {
                self.open_new_year_greeting_phase(Some(target_year), Some(false));
            }
        } else if month == 1 && day <= 10 {
            let target_year = year;
            if self.settings.new_year_greeted < target_year {
                self.open_new_year_greeting_phase(Some(target_year), Some(true));
            }
        }
    }

    pub fn open_new_year_greeting(&mut self, year: Option<u16>) {
        self.open_new_year_greeting_phase(year, None);
    }

    pub fn open_new_year_greeting_phase(&mut self, year: Option<u16>, arrived: Option<bool>) {
        let cal = local_calendar_date();
        let target = year.unwrap_or_else(|| cal.map_or(2027, |(y, m, _, _)| if m == 12 { y.saturating_add(1) } else { y }));
        let is_arrived = arrived.unwrap_or_else(|| cal.is_some_and(|(_, m, d, _)| m == 1 && d <= 10));
        self.new_year_year = target;
        self.new_year_arrived = is_arrived;
        self.new_year_born = self.now;
        self.new_year_open = true;
        if self.settings.reduce_motion {
            self.new_year_pop = super::Pop { t: 1.0, v: 0.0 };
        }
    }

    fn record_new_year_seen(&mut self) {
        let mut dirty = false;
        if self.new_year_arrived {
            if self.new_year_year > self.settings.new_year_greeted {
                self.settings.new_year_greeted = self.new_year_year;
                dirty = true;
            }
            if self.new_year_year > self.settings.new_year_upcoming_greeted {
                self.settings.new_year_upcoming_greeted = self.new_year_year;
                dirty = true;
            }
        } else if self.new_year_year > self.settings.new_year_upcoming_greeted {
            self.settings.new_year_upcoming_greeted = self.new_year_year;
            dirty = true;
        }
        if dirty {
            self.mark_settings_dirty();
        }
    }

    pub fn dismiss_new_year_greeting(&mut self) {
        self.new_year_open = false;
        self.santa_edit.focused = false;
        self.record_new_year_seen();
        if self.settings.reduce_motion {
            self.new_year_pop = super::Pop::default();
        }
    }

    pub fn enter_new_year(&mut self) {
        self.new_year_open = false;
        self.santa_edit.focused = false;
        self.record_new_year_seen();
        if !self.settings.winter_fx {
            self.settings.winter_fx = true;
            self.mark_settings_dirty();
        }
        if !self.settings.reduce_motion && !self.headless {
            self.blizzard_at = self.now;
        } else {
            self.new_year_pop = super::Pop::default();
        }
    }

    /// Sends the optional New Year "Letter to Santa" wish via zero-infrastructure HTTP POST
    /// (Google Forms, Web3Forms, or Formspree/webhook configured via build-time env vars).
    #[allow(dead_code)]
    pub fn send_santa_letter(&mut self) {
        let message = self.santa_edit.text.trim().to_owned();
        if message.is_empty() || self.santa_state == super::SantaState::Sending {
            return;
        }
        self.santa_state = super::SantaState::Sending;
        self.santa_edit.focused = false;

        let version = env!("CARGO_PKG_VERSION").to_owned();
        let platform = std::env::consts::OS.to_owned();
        let lang = match self.lang {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
        .to_owned();
        let endpoint = option_env!("GLINT_SANTA_ENDPOINT").unwrap_or("").trim().to_owned();
        let api_key = option_env!("GLINT_SANTA_KEY").unwrap_or("").trim().to_owned();
        let form_field = option_env!("GLINT_SANTA_FIELD").unwrap_or("").trim().to_owned();
        let local_log = self.store.logs_dir().map(|d| d.join("santa-letters.txt"));

        self.job(
            async move {
                let formatted = format!("[Glint v{version} | {platform} | {lang}] {message}");
                if endpoint.is_empty() && api_key.is_empty() {
                    if let Some(path) = local_log {
                        let _ = tokio::task::spawn_blocking(move || {
                            if let Some(parent) = path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            use std::io::Write as _;
                            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                                let _ = writeln!(f, "{formatted}");
                            }
                        })
                        .await;
                    }
                    return Ok(());
                }

                let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(12)).build().map_err(|_| ())?;
                let resp = if endpoint.contains("docs.google.com/forms") && !form_field.is_empty() {
                    client.post(&endpoint).form(&[(form_field.as_str(), formatted.as_str())]).send().await.map_err(|_| ())?
                } else if !api_key.is_empty() {
                    let target = if endpoint.is_empty() { "https://api.web3forms.com/submit" } else { endpoint.as_str() };
                    let payload = serde_json::json!({
                        "access_key": api_key,
                        "subject": format!("Glint v{version} — Letter to Santa"),
                        "from_name": format!("Glint {version} ({platform})"),
                        "message": formatted,
                    });
                    client.post(target).json(&payload).send().await.map_err(|_| ())?
                } else {
                    let payload = serde_json::json!({
                        "subject": format!("Glint v{version} — Letter to Santa"),
                        "version": version,
                        "platform": platform,
                        "lang": lang,
                        "message": message,
                    });
                    client.post(&endpoint).json(&payload).send().await.map_err(|_| ())?
                };
                if resp.status().is_success() || resp.status().is_redirection() { Ok(()) } else { Err(()) }
            },
            |s, _tx, res| match res {
                Ok(()) => {
                    s.santa_state = super::SantaState::Sent;
                    s.santa_edit.clear();
                }
                Err(()) => {
                    s.santa_state = super::SantaState::Failed;
                }
            },
        );
    }

    pub fn open_download_folder(&self, tx: &mut Tx) {
        let Some(path) = self.store.downloads_dir() else { return };
        let _ = tx.open_path(&path);
    }

    pub fn open_logs_folder(&self, tx: &mut Tx) {
        let Some(path) = self.store.logs_dir() else { return };
        let _ = std::fs::create_dir_all(&path);
        let _ = tx.open_path(&path);
    }

    pub fn refresh_log_preview(&mut self) {
        self.log_preview = crate::diag_log::read_tail(120);
    }

    pub fn export_logs(&self, tx: &mut Tx) {
        let bundle = crate::diag_log::read_full_export();
        if bundle.is_empty() {
            return;
        }
        #[cfg(target_os = "android")]
        {
            tx.copy(bundle);
        }
        #[cfg(not(target_os = "android"))]
        {
            let opts = rune::FileDialogOptions { title: S::ExportLogs.get(self.lang).into(), file_name: Some("glint-logs.txt".into()), ..Default::default() };
            tx.save_file(opts, move |s: &mut State, res, _| {
                if let Ok(Some(path)) = res
                    && std::fs::write(&path, bundle.as_bytes()).is_ok()
                {
                    let msg = s.tr(S::LogsExported);
                    s.toast(msg);
                }
            });
        }
    }

    /// Samples current memory and GPU/art counters into the local diagnostic log.
    pub fn log_mem(&self, reason: &str) {
        crate::diag_log::log_memory(reason, self.art.stats(), crate::fx::gpu_stats());
    }

    /// Reclaims offscreen covers, CPU shape caches, unused waveforms, and freed working-set pages
    /// when the main window hides to the tray or mini player.
    pub fn trim_hidden_memory(&mut self) {
        let keep = self.current().and_then(|t| State::cover_key(t.cover_template()));
        self.art.trim_hidden(keep.as_deref());
        crate::ui::blobs::clear_cache();
        if !self.settings.backdrop.on {
            self.backdrop = None;
        }
        crate::diag_log::trim_working_set();
    }
}

impl State {
    /// Whether a track can be played or downloaded right now (available on Yandex, already
    /// downloaded offline, or backed by an active FkCensor replacement).
    pub fn track_playable(&self, track: &Track) -> bool {
        track.is_available() || matches!(self.downloads.get(&track.id), Some(DownloadState::Done)) || (self.settings.fkcensor && self.fkcensor.has_track(&track.id))
    }

    /// Whether `tracks` are downloaded as far as possible (at least one done, all others permanently unavailable).
    pub fn downloads_settled(&self, tracks: &[Track]) -> bool {
        let mut any = false;
        for t in tracks {
            match self.downloads.get(&t.id) {
                Some(DownloadState::Done) => any = true,
                Some(DownloadState::Failed) if self.download_errors.get(&t.id).is_some_and(|f| f.lasting()) => {}
                _ if !self.track_playable(t) => {}
                _ => return false,
            }
        }
        any
    }

    /// Localized reason why the download of track `id` failed, if it failed.
    pub fn download_why(&self, id: &str) -> Option<&'static str> {
        self.download_errors.get(id).map(|f| f.reason().get(self.lang))
    }

    pub(crate) fn wipe_downloads(&mut self) {
        self.downloads_gen = self.downloads_gen.wrapping_add(1);
        self.deleted_downloads.extend(self.downloads.keys().cloned());
        if let Some(store) = &self.download_store {
            let _ = store.clear();
        }
        self.downloads.clear();
        self.download_titles.clear();
        self.downloaded_tracks.clear();
        self.download_errors.clear();
        self.download_order.clear();
        self.download_activity = None;
    }

    pub fn clear_download_history(&mut self) {
        self.wipe_downloads();
        self.toast(self.tr(S::DownloadHistoryCleared));
    }

    pub fn error_toast(&mut self, e: &ym_api::Error) {
        #[cfg(feature = "tooling")]
        if matches!(self.backend, Backend::Fixture(_)) {
            return;
        }
        // Connection / offline errors are surfaced by the page error state and topbar pill;
        // showing a toast on top is redundant and obscures the page.
        if matches!(e, ym_api::Error::Network(_)) || !self.network.online {
            return;
        }
        let text = net::describe(e, self.lang);
        self.push_toast(text, ToastKind::Error, None, 3.8);
    }

    pub fn mark_settings_dirty(&mut self) {
        self.settings_dirty_at = Some(self.now);
    }

    fn sync_settings_fields(&mut self) {
        self.settings.lang = Some(self.lang.code().into());
        self.settings.volume = self.player.volume;
        self.settings.shuffle = self.player.shuffle;
        self.settings.repeat = self.player.repeat;
        self.settings.eq_enabled = self.player.eq.enabled;
        self.settings.eq_preamp = self.player.eq.preamp_db;
        self.settings.eq_gains = self.player.eq.gains_db;
        self.settings.wave = self.wave_choice.clone();
        self.settings.pinned = self.pinned_items.iter().map(PinnedItem::setting).collect();
    }

    pub fn save_settings_now(&mut self) {
        self.sync_settings_fields();
        self.store.save(&self.settings);
        self.settings_dirty_at = None;
        self.save_playback_now();
    }

    pub fn save_settings_async(&mut self) {
        self.sync_settings_fields();
        self.store.save_settings_async(self.settings.clone());
        self.settings_dirty_at = None;
        self.save_playback_async();
    }

    /// Updates the lrc.red contact on the API client and reloads lyrics if its availability flipped.
    pub fn apply_lrc(&mut self) {
        let contact = self.settings.word_lyrics.then_some(APP_URL);
        if let Backend::Live(c) = &self.backend {
            c.set_lrcred_contact(contact);
        }
        let usable = contact.is_some();
        if usable != self.lrc_usable {
            self.lrc_usable = usable;
            self.lyrics.for_track = None;
            self.load_lyrics_for_current();
        }
    }

    pub fn set_quality(&mut self, quality: crate::store::QualityPref) {
        if self.settings.quality == quality {
            return;
        }
        self.settings.quality = quality;
        self.mark_settings_dirty();
        self.reload_current();
    }

    pub fn set_normalize_volume(&mut self, on: bool) {
        if self.settings.normalize_volume == on {
            return;
        }
        self.settings.normalize_volume = on;
        self.mark_settings_dirty();
        let cur_gain = self.current().map_or(1.0, |t| self.track_norm_gain(t));
        let next_gain = self.player.next.and_then(|(_, i)| self.player.queue.get(i)).map_or(1.0, |t| self.track_norm_gain(t));
        if let Some(e) = &self.player.engine {
            e.set_track_gain(cur_gain);
            e.set_next_track_gain(next_gain);
        }
    }

    pub fn set_crossfade_secs(&mut self, secs: u8) {
        let secs = secs.min(12);
        if self.settings.crossfade_secs == secs {
            return;
        }
        self.settings.crossfade_secs = secs;
        self.mark_settings_dirty();
        if let Some(e) = &self.player.engine {
            e.set_crossfade(secs);
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn set_output_device(&mut self, name: Option<String>) {
        let name = name.filter(|n| !n.trim().is_empty());
        if self.settings.output_device == name {
            return;
        }
        self.settings.output_device = name.clone();
        self.mark_settings_dirty();
        if let Some(e) = &self.player.engine {
            e.set_output_device(name);
        }
    }

    pub fn set_offline_mode(&mut self, on: bool) {
        if self.settings.offline_mode == on {
            return;
        }
        self.settings.offline_mode = on;
        self.mark_settings_dirty();
    }

    pub fn set_custom_cache_dir(&mut self, dir: Option<String>) {
        let dir = dir.map(|d| d.trim().to_owned()).filter(|d| !d.is_empty());
        if self.settings.custom_cache_dir == dir {
            return;
        }
        self.settings.custom_cache_dir = dir.clone();
        self.store.apply_cache_override(dir.as_deref());
        if let Some(root) = self.store.cache_root() {
            ym_audio::set_stream_dir(root.join("stream"));
        }
        self.cache = self.store.cache_dir().and_then(|d| ym_audio::DiskCache::open(d, 256 * 1024 * 1024).ok()).map(std::sync::Arc::new);
        self.download_store = self.store.downloads_dir().and_then(|d| crate::store::DownloadStore::open(d).ok()).map(std::sync::Arc::new);
        self.downloads.clear();
        if let Some(ds) = &self.download_store {
            for t in ds.tracks() {
                self.downloads.insert(t.track.id, DownloadState::Done);
            }
        }
        self.disk_usage.set((0, 0, 0, f64::NEG_INFINITY));
        self.disk_usage_busy.set(false);
        self.mark_settings_dirty();
        let text = self.tr(S::CacheFolderUpdated);
        self.toast(text);
    }

    /// Parses and navigates to a `music.yandex.ru` / `music.yandex.com` URL (album, artist,
    /// playlist, or track). Returns `true` if the URL was recognized.
    pub fn open_yandex_url(&mut self, url: &str) -> bool {
        let stripped = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("http://")).unwrap_or(url.trim());
        let path = stripped.strip_prefix("music.yandex.ru").or_else(|| stripped.strip_prefix("music.yandex.com")).unwrap_or("");
        let clean = path.split(['?', '#']).next().unwrap_or("");
        let segs: Vec<&str> = clean.split('/').filter(|s| !s.is_empty()).collect();
        match segs.as_slice() {
            ["album", album_id, ..] if !album_id.is_empty() => {
                self.open_album(album_id);
                true
            }
            ["artist", artist_id, ..] if !artist_id.is_empty() => {
                self.open_artist(artist_id);
                true
            }
            ["users", uid_str, "playlists", kind_str, ..] => {
                if let (Ok(uid), Ok(kind)) = (uid_str.parse::<i64>(), kind_str.parse::<i64>()) {
                    self.open_playlist(uid, kind);
                    true
                } else {
                    false
                }
            }
            ["track", track_id, ..] if !track_id.is_empty() => {
                let b = self.backend.clone();
                let tid = (*track_id).to_owned();
                self.job(async move { b.tracks(&[tid]).await }, |s, _, res| {
                    if let Ok(tracks) = res
                        && !tracks.is_empty()
                    {
                        s.play_queue(tracks, 0, Source::Manual);
                    }
                });
                true
            }
            _ => false,
        }
    }

    pub fn set_word_lyrics(&mut self, on: bool) {
        self.settings.word_lyrics = on;
        self.apply_lrc();
        self.mark_settings_dirty();
    }

    pub fn set_fkcensor(&mut self, on: bool) {
        if self.settings.fkcensor == on {
            return;
        }
        self.settings.fkcensor = on;
        if on && let Backend::Live(client) = &self.backend {
            self.refresh_fkcensor(client.clone());
        }
        self.reapply_fkcensor();
        self.reload_current();
        self.mark_settings_dirty();
    }

    fn reapply_fkcensor(&mut self) {
        if self.settings.fkcensor
            && let Load::Ready(tracks) = &mut self.library.tracks
        {
            self.fkcensor.patch_tracks(tracks);
        }
        match self.detail.page.clone() {
            Some(Page::Album(id)) => self.open_album(&id),
            Some(Page::Artist(id)) => self.open_artist(&id),
            _ => {}
        }
    }

    pub(super) fn refresh_fkcensor(&mut self, client: ym_api::Client) {
        self.fkcensor_checked = self.now;
        let fkcensor = self.fkcensor.clone();
        self.job(async move { fkcensor.refresh(&client).await }, |s, _tx, changed| {
            if changed && s.settings.fkcensor {
                s.reapply_fkcensor();
                s.reload_current();
            }
        });
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
        if let Backend::Live(c) = &self.backend {
            c.set_language(lang.code());
        }
        self.mark_settings_dirty();
        if self.session != Session::LoggedOut {
            self.reload_content();
        }
    }

    /// True while the window is on screen and the system is awake.
    pub fn active_screen(&self) -> bool {
        self.headless || (self.window_visible && !self.system_sleeping)
    }

    /// Whether any visible surface actually reads live 32-band FFT / beat / tone analysis.
    pub fn needs_audio_analysis(&self) -> bool {
        if !self.active_screen() || !self.player.playing || self.player.loading || self.settings.reduce_motion {
            return false;
        }
        self.np_open || self.np.t > 0.001 || self.page == Page::Home || self.page == Page::Explore || self.settings.stage.waveform
    }

    /// Whether the Home butterflies should animate this frame.
    pub fn bugs_alive(&self) -> bool {
        self.page == Page::Home
            && !self.np_open
            && self.session != Session::LoggedOut
            && self.settings.butterflies
            && !self.settings.reduce_motion
            && (self.headless || (self.window_visible && !self.system_sleeping && (self.player.playing || self.swarm.is_scared(self.now))))
    }

    /// Trims decoded covers not pinned or currently shown, plus idle blob cache and working set.
    pub fn trim_offscreen_covers(&mut self) {
        let mut keep = Vec::with_capacity(2 + self.pinned_items.len());
        if let Some(tpl) = self.current().and_then(|t| t.cover_template()) {
            if let Some(card) = State::cover_key(Some(tpl)) {
                keep.push(card);
            }
            if self.np_open
                && let Some(lg) = State::cover_key_px(Some(tpl), crate::art::COVER_LG)
            {
                keep.push(lg);
            }
        }
        for item in &self.pinned_items {
            if let Some(sm) = State::cover_key_px(item.cover.as_deref(), crate::art::COVER_SM) {
                keep.push(sm);
            }
        }
        let refs: Vec<&str> = keep.iter().map(String::as_str).collect();
        let evicted = self.art.trim_offscreen(&refs);
        if evicted {
            self.art_evict_gen = self.art_evict_gen.wrapping_add(1);
        }
        if self.page != Page::Home || self.np_open {
            crate::ui::blobs::clear_cache();
        }
        if evicted && self.now - self.ws_trimmed_at >= 10.0 && crate::diag_log::trim_working_set_if_above(30 << 20) {
            self.ws_trimmed_at = self.now;
        }
        self.art_trim_at = None;
        self.art_trimmed_at = self.now;
    }

    /// Advances all per-frame state. Returns true when the view needs a rebuild.
    pub fn tick(&mut self, t: f64) -> bool {
        self.prev_now = self.now;
        self.now = t;
        self.sync_backdrop();
        if self.settings.fkcensor
            && t - self.fkcensor_checked >= 600.0
            && let Backend::Live(client) = &self.backend
        {
            self.refresh_fkcensor(client.clone());
        }
        let raw_dt = (self.now - self.prev_now).max(0.0) as f32;
        let dt = raw_dt.min(0.25);
        // Waking from an idle window produces a large dt; step UI springs by one frame instead
        // of skipping past the start of an opening animation.
        let anim_dt = if raw_dt > 0.1 { 1.0 / 60.0 } else { raw_dt.min(0.05) };
        let mut changed = false;
        if (self.settings.show_fps || crate::diag_log::is_enabled()) && raw_dt > 0.0005 && raw_dt < 0.25 {
            if self.fps_samples.len() >= 240 {
                self.fps_samples.pop_front();
            }
            self.fps_samples.push_back(raw_dt);
            if self.now - self.fps_ui_at >= 0.25 && !self.fps_samples.is_empty() {
                self.fps_ui_at = self.now;
                let n = self.fps_samples.len();
                let sum: f32 = self.fps_samples.iter().copied().sum();
                let avg = if sum > 0.0 { n as f32 / sum } else { 0.0 };
                let mut sorted: Vec<f32> = self.fps_samples.iter().copied().collect();
                sorted.sort_by(|a, b| b.total_cmp(a));
                let low_n = (n / 100).max(1);
                let low_sum: f32 = sorted[..low_n].iter().copied().sum();
                let low1 = if low_sum > 0.0 { low_n as f32 / low_sum } else { 0.0 };
                let prev_disp = (self.fps_avg.round() as u32, self.fps_low1.round() as u32);
                self.fps_avg = avg;
                self.fps_low1 = low1;
                if self.settings.show_fps && prev_disp != (avg.round() as u32, low1.round() as u32) {
                    changed = true;
                }
            }
            if crate::diag_log::is_enabled() && self.now - self.fps_log_at >= 30.0 && self.fps_samples.len() >= 10 {
                self.fps_log_at = self.now;
                crate::diag_log::event("perf", &format!("fps={:.1} low1={:.1} samples={}", self.fps_avg, self.fps_low1, self.fps_samples.len()));
            }
        }
        if self.vol_close_at.is_some_and(|at| self.now >= at) {
            self.vol_close_at = None;
            if !self.vol_button_hover && !self.vol_card_hover && !self.vol_bridge_hover {
                self.vol_open = false;
                changed = true;
            }
        }
        changed |= self.tick_menu(anim_dt);
        if let Some(until) = self.sleep_until
            && self.now >= until
        {
            self.sleep_until = None;
            if self.player.playing {
                self.toggle_pause();
            }
            let text = self.tr(S::SleepPaused);
            self.toast(text);
            changed = true;
        }
        let arc_diff = self.wave_arc_to - self.wave_arc;
        if arc_diff.abs() > 0.0005 || self.wave_arc_vel.abs() > 0.002 {
            if self.settings.reduce_motion {
                self.wave_arc = self.wave_arc_to;
                self.wave_arc_vel = 0.0;
            } else {
                let (next_arc, next_vel) = rune_motion::Spring::from_response(0.28, 0.96).sample(self.wave_arc, self.wave_arc_vel, self.wave_arc_to, anim_dt);
                self.wave_arc = next_arc;
                self.wave_arc_vel = next_vel;
                if (self.wave_arc_to - self.wave_arc).abs() <= 0.0005 && self.wave_arc_vel.abs() <= 0.005 {
                    self.wave_arc = self.wave_arc_to;
                    self.wave_arc_vel = 0.0;
                    let count = self.arc_wave_count().max(1) as f32;
                    if self.wave_arc.abs() > count * 100.0 {
                        let shift = (self.wave_arc / count).floor() * count;
                        self.wave_arc -= shift;
                        self.wave_arc_to -= shift;
                        self.wave_arc_last_slot = self.wave_arc.round() as i32;
                    }
                }
            }
            let cur_slot = self.wave_arc.round() as i32;
            if cur_slot != self.wave_arc_last_slot {
                self.wave_arc_last_slot = cur_slot;
                crate::haptic::tick();
            }
            changed = true;
        }
        changed |= self.tick_player(dt);
        changed |= self.drive_art();
        if self.launch_play && matches!(self.backend, Backend::Live(_)) && self.boot_playback_done {
            self.launch_play = false;
            if self.current().is_some() {
                if !self.player.playing {
                    self.toggle_pause();
                }
            } else if self.player.queue.is_empty() {
                let id = self.wave_choice.clone();
                self.start_wave(&id);
            }
            changed = true;
        }
        if self.autoplay
            && let Load::Ready(tracks) = &self.library.tracks
            && !tracks.is_empty()
        {
            self.autoplay = false;
            let queue = tracks.clone();
            self.play_queue(queue, 0, Source::Manual);
            if std::env::var("GLINT_AUTOPLAY").is_ok_and(|v| v == "np") {
                self.set_np(true);
            }
        }
        self.sync_desktop();
        self.sync_mini();
        if self.page == Page::Search {
            self.drive_search();
        }
        if self.toast_hover || self.toast_dragging {
            for x in &mut self.toasts {
                if !x.closing {
                    x.born += f64::from(dt);
                }
            }
        }
        let instant = self.settings.reduce_motion || self.headless;
        for x in &mut self.toasts {
            if !x.closing && self.now - x.born >= x.duration {
                x.closing = true;
                changed = true;
            }
            let target = if x.closing { 0.0 } else { 1.0 };
            if instant {
                if (x.pop_t - target).abs() > 0.0005 || x.pop_v != 0.0 {
                    x.pop_t = target;
                    x.pop_v = 0.0;
                    changed = true;
                }
            } else {
                let mut pop = super::Pop { t: x.pop_t, v: x.pop_v };
                let moved = if x.closing { pop.settle(0.0, 0.20, 0.90, dt) } else { pop.settle(1.0, 0.30, 0.70, dt) };
                x.pop_t = pop.t;
                x.pop_v = pop.v;
                changed |= moved;
            }
            if !instant && self.now - x.shake_at < 0.52 {
                changed = true;
            }
        }
        let before = self.toasts.len();
        self.toasts.retain(|x| !x.closing || x.pop_t > 0.004 || x.pop_v.abs() > 0.005);
        changed |= before != self.toasts.len();
        if !self.toasts.iter().any(|x| !x.closing) {
            self.toast_hover = false;
        }
        if self.download_activity.is_some_and(|a| a.active == 0 && self.now - a.changed_at >= 3.8) {
            self.download_activity = None;
            changed = true;
        }
        let burst = self.now - self.like_burst < 1.3;
        if burst != self.burst_on {
            self.burst_on = burst;
            changed = true;
        }
        if let Some(at) = self.settings_dirty_at
            && self.now - at > 0.8
        {
            self.save_settings_async();
        }
        let since = self.now - self.playback_saved_at;
        if (self.playback_dirty && since > 1.0) || (self.player.playing && since > 15.0) {
            self.save_playback_async();
        }
        let ynison_since = self.now - self.ynison_published_at;
        if !self.ynison_in_flight && ((self.ynison_dirty && ynison_since >= 1.5) || (self.player.playing && !self.player.loading && ynison_since >= 20.0)) {
            self.publish_ynison_async();
        }
        let pipes_gen = crate::fx::pipes_settled_gen();
        if pipes_gen != self.pipes_gen_seen {
            self.pipes_gen_seen = pipes_gen;
            if self.now - self.ws_trimmed_at >= 12.0 {
                self.startup_trim_at = Some(self.now + 1.5);
            }
        }
        if !self.menu_moving() && !self.is_resizing() && self.startup_trim_at.is_some_and(|at| self.now >= at) && crate::fx::ready() {
            self.startup_trim_at = None;
            crate::diag_log::trim_working_set();
            self.ws_trimmed_at = self.now;
            self.log_mem("startup:trim");
        }
        // Evict offscreen covers promptly once navigation settles; periodic active trimming runs
        // through RUNE's `App::on_active_trim` / `App::on_rest`.
        let due_nav_trim = self.art_trim_at.is_some_and(|at| self.now >= at);
        if !self.menu_moving() && !self.is_resizing() && due_nav_trim {
            self.trim_offscreen_covers();
        }
        changed
    }
}

/// Reads the user's local `(year, month 1..=12, day 1..=31, hour 0..=23)` from the OS clock.
// The Windows clock can't fail; on Unix it can, and platforms without a clock return None.
#[cfg_attr(windows, allow(clippy::unnecessary_wraps))]
pub fn local_calendar_date() -> Option<(u16, u8, u8, u8)> {
    #[cfg(unix)]
    {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as libc::time_t;
        // SAFETY: `libc::tm` is a plain C struct where an all-zero bit pattern is valid.
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        // SAFETY: `secs` and `tm` are valid aligned pointers for the duration of the call.
        let res = unsafe { libc::localtime_r(&secs, &mut tm) };
        if res.is_null() {
            return None;
        }
        Some(((tm.tm_year + 1900).max(0) as u16, (tm.tm_mon + 1).clamp(1, 12) as u8, tm.tm_mday.clamp(1, 31) as u8, tm.tm_hour.clamp(0, 23) as u8))
    }
    #[cfg(windows)]
    {
        // SAFETY: `SYSTEMTIME` is a plain C struct where an all-zero bit pattern is valid.
        let mut st: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
        // SAFETY: `st` is a valid writable pointer to `SYSTEMTIME`.
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st) };
        Some((st.wYear, st.wMonth.clamp(1, 12) as u8, st.wDay.clamp(1, 31) as u8, st.wHour.clamp(0, 23) as u8))
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// Whether the local calendar date is inside the New Year holiday window (Dec 15 – Jan 10).
#[cfg(feature = "dev-tools")]
static DEV_FORCE_HOLIDAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(feature = "dev-tools")]
pub fn dev_force_holiday() -> bool {
    DEV_FORCE_HOLIDAY.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "dev-tools")]
pub fn set_dev_force_holiday(on: bool) {
    DEV_FORCE_HOLIDAY.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_holiday_season() -> bool {
    #[cfg(feature = "dev-tools")]
    if dev_force_holiday() {
        return true;
    }
    local_calendar_date().is_some_and(|(_, month, day, _)| (month == 12 && day >= 15) || (month == 1 && day <= 10))
}
