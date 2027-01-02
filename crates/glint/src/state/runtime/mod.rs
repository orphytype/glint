mod actions;
mod tick;

#[cfg(feature = "dev-tools")]
pub use crate::core::calendar::{dev_force_holiday, set_dev_force_holiday};
pub use crate::core::calendar::{is_holiday_season, local_calendar_date};

use std::future::Future;

use rune::Tx;

use super::{State, Toast, ToastAction, ToastGroup, ToastKind, ToastSnapshot};
use crate::i18n::{Lang, S};
use crate::net;
use crate::store::ThemeMode;
use crate::theme::{self, Pal};

impl State {
    pub fn resize_settles_in(&self) -> f64 {
        self.resized_at.get() + 0.12 - self.now
    }

    pub fn on_network_change(&mut self, status: rune::NetworkStatus) {
        let was_online = self.network.online;
        self.network = status;
        if !was_online && status.online {
            self.player.fail_streak = 0;
            if self.player.loading && self.current().is_some() {
                self.reload_current();
            }
            self.retry_current_page();
            self.backfill_offline_art();
            let msg = match self.lang {
                Lang::Ru => "Сеть восстановлена",
                Lang::En => "Back online",
            };
            self.toast_in(ToastGroup::Network, msg);
        }
    }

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

    pub fn job<T: Send + 'static>(&self, fut: impl Future<Output = T> + Send + 'static, apply: impl FnOnce(&mut State, &mut Tx, T) + Send + 'static) {
        let Some(app) = self.app.clone() else { return };
        net::spawn(async move {
            let out = fut.await;
            app.update(move |s, tx| {
                let was = s.track_mark();
                apply(s, tx, out);
                s.animate_if_moved(tx, &was);
                s.animate_if_toast_morphed(tx);
            });
        });
    }

    pub fn track_mark(&self) -> (Option<usize>, Option<String>) {
        (self.player.index, self.current().map(|t| t.id.clone()))
    }

    pub fn animate_if_moved(&self, tx: &mut Tx, was: &(Option<usize>, Option<String>)) {
        let swiping = self.home_swipe.t.abs() > 1.0 || self.mbar_swipe.t.abs() > 1.0 || self.np_swipe.t.abs() > 1.0;
        if &self.track_mark() != was && !self.settings.reduce_motion && !swiping {
            tx.animated();
        }
    }

    pub(crate) fn trigger_auto_swipe_next(&mut self) {
        if self.settings.reduce_motion || self.headless {
            return;
        }
        let w = self.win_w.get();
        if w <= 1.0 || w >= crate::ui::kit::MOBILE_BREAKPOINT {
            return;
        }
        if self.page == crate::app::Page::Home && !self.np_open && !self.home_swiping {
            self.home_swipe.t = w + 18.0;
            self.home_swipe.v = -240.0;
        } else if self.page != crate::app::Page::Home && !self.np_open && !self.mbar_swiping {
            let card_w = (w - 28.0).max(240.0);
            self.mbar_swipe.t = card_w + 8.0;
            self.mbar_swipe.v = -220.0;
        } else if self.np_open && !self.np_swiping {
            let cov = (w - 76.0).clamp(232.0, 360.0);
            self.np_swipe.t = (0.94 * cov + 14.0).round();
            self.np_swipe.v = -220.0;
        }
    }

    pub fn tr(&self, s: S) -> &'static str {
        s.get(self.lang)
    }

    pub fn pal(&self) -> Pal {
        Pal::new(theme::accent_srgb(self.settings.accent, self.palette.accent))
    }

    pub fn is_light(&self) -> bool {
        match self.settings.theme {
            ThemeMode::Dark => false,
            ThemeMode::Light => true,
            ThemeMode::System => self.sys_light.get(),
        }
    }

    pub fn set_np(&mut self, open: bool) {
        let open = open && self.current().is_some();
        self.menu_open = false;
        self.tmenu_open = false;
        if !open {
            self.np_settings_open = false;
        }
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
            self.art_trim_at = Some(self.now + 1.5);
        }
        if self.settings.reduce_motion {
            self.np = super::Pop { t: if open { 1.0 } else { 0.0 }, v: 0.0 };
        }
    }

    pub fn animate_if_toast_morphed(&mut self, tx: &mut Tx) {
        if self.toast_morphed {
            self.toast_morphed = false;
            if !self.settings.reduce_motion && !self.headless {
                tx.animated();
            }
        }
    }

    pub fn set_sleep_minutes(&mut self, mins: u32) {
        self.sleep_end_of_track = false;
        self.sleep_until = Some(self.now + f64::from(mins) * 60.0);
        crate::haptic::light();
        let text = format!("{}: {} {}", self.tr(S::SleepSet), mins, self.tr(S::SleepMinShort));
        self.toast_in(ToastGroup::SleepTimer, text);
    }

    pub fn set_sleep_end_of_track(&mut self) {
        self.sleep_until = None;
        self.sleep_end_of_track = true;
        crate::haptic::light();
        let text = format!("{}: {}", self.tr(S::SleepSet), self.tr(S::SleepEndOfTrack));
        self.toast_in(ToastGroup::SleepTimer, text);
    }

    pub fn clear_sleep_timer(&mut self) {
        self.sleep_until = None;
        self.sleep_end_of_track = false;
        crate::haptic::light();
        let text = self.tr(S::SleepCleared);
        self.toast_in(ToastGroup::SleepTimer, text);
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
        self.push_toast_in(ToastGroup::None, text, ToastKind::Info, None, 2.7);
    }

    pub fn toast_in(&mut self, group: ToastGroup, text: impl Into<String>) {
        self.push_toast_in(group, text, ToastKind::Info, None, 2.7);
    }

    pub fn toast_loading_in(&mut self, group: ToastGroup, text: impl Into<String>) {
        self.push_toast_in(group, text, ToastKind::Loading, None, 12.0);
    }

    pub fn toast_success_in(&mut self, group: ToastGroup, text: impl Into<String>) {
        self.push_toast_in(group, text, ToastKind::Success, None, 2.6);
    }

    pub fn toast_error_in(&mut self, group: ToastGroup, text: impl Into<String>) {
        self.push_toast_in(group, text, ToastKind::Error, None, 3.8);
    }

    pub fn toast_with_action(&mut self, text: impl Into<String>, kind: ToastKind, action: ToastAction) {
        self.push_toast_in(ToastGroup::None, text, kind, Some(action), 4.8);
    }

    pub fn toast_with_action_in(&mut self, group: ToastGroup, text: impl Into<String>, kind: ToastKind, action: ToastAction) {
        self.push_toast_in(group, text, kind, Some(action), 4.8);
    }

    pub(super) fn push_toast_in(&mut self, group: ToastGroup, text: impl Into<String>, kind: ToastKind, action: Option<ToastAction>, duration: f64) {
        let text = text.into();
        match kind {
            ToastKind::Success => glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Success),
            ToastKind::Error => glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Error),
            ToastKind::Info => glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Notify),
            ToastKind::Dislike => glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Warning),
            ToastKind::Loading => {}
        }
        let instant = self.settings.reduce_motion || self.headless;
        if group != ToastGroup::None
            && let Some(existing) = self.toasts.iter_mut().rev().find(|t| t.group == group && (!t.closing || t.pop_t > 0.25))
        {
            if existing.kind == kind && existing.text == text && existing.action.is_some() == action.is_some() {
                existing.born = self.now;
                existing.duration = existing.duration.max(duration);
                existing.closing = false;
                existing.shake_at = self.now;
                if action.is_some() {
                    existing.action = action;
                }
                self.island_last = Some(existing.clone());
                self.toast_drag_y = super::Pop::default();
                self.toast_dragging = false;
                return;
            }
            existing.prev = if instant {
                None
            } else {
                Some(Box::new(ToastSnapshot {
                    text: existing.text.clone(),
                    kind: existing.kind,
                    error: existing.error,
                    action_label: existing.action.as_ref().map(ToastAction::label),
                }))
            };
            existing.text = text;
            existing.kind = kind;
            existing.error = kind == ToastKind::Error;
            existing.action = action;
            existing.born = self.now;
            existing.duration = duration;
            existing.closing = false;
            existing.shake_at = -10.0;
            existing.morph_t = if instant { 1.0 } else { 0.0 };
            existing.morph_v = 0.0;
            existing.morph_gen = existing.morph_gen.wrapping_add(1);
            self.toast_morphed = true;
            self.island_last = Some(existing.clone());
            self.toast_drag_y = super::Pop::default();
            self.toast_dragging = false;
            return;
        }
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
        let t = Toast {
            id: self.toast_seq,
            group,
            text,
            kind,
            action,
            born: self.now,
            duration,
            error,
            shake_at: -10.0,
            closing: false,
            pop_t: if instant { 1.0 } else { 0.0 },
            pop_v: 0.0,
            prev: None,
            morph_t: 1.0,
            morph_v: 0.0,
            morph_gen: 0,
        };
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
                ToastAction::UndoRemoveQueue { track, index } => {
                    self.restore_to_queue(*track, index);
                }
                ToastAction::OpenUpdates => {
                    self.open_settings_updates();
                }
            }
        }
    }

    pub fn winter_active(&self) -> bool {
        self.settings.winter_fx && (self.headless || is_holiday_season())
    }

    pub fn blizzard_active(&self) -> bool {
        !self.settings.reduce_motion && self.blizzard_at >= 0.0 && (self.now - self.blizzard_at) < 2.70
    }

    pub fn sync_holiday_season(&mut self) {
        self.holiday_checked_at = self.now;
        if self.headless {
            return;
        }
        if let Some(season) = crate::core::calendar::holiday_season_year() {
            if self.settings.winter_fx_season < season {
                self.settings.winter_fx_season = season;
                self.settings.winter_fx = true;
                self.mark_settings_dirty();
            }
            self.check_new_year_greeting();
        }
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

    pub fn open_new_year_greeting_phase(&mut self, year: Option<u16>, arrived: Option<bool>) {
        let cal = local_calendar_date();
        let target = year.unwrap_or_else(crate::core::calendar::upcoming_new_year);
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
        self.record_new_year_seen();
        if self.settings.reduce_motion {
            self.new_year_pop = super::Pop::default();
        }
    }

    pub fn enter_new_year(&mut self) {
        self.new_year_open = false;
        self.record_new_year_seen();
        if !self.settings.winter_fx {
            self.settings.winter_fx = true;
            self.mark_settings_dirty();
        }
        if !self.settings.reduce_motion && !self.headless {
            self.blizzard_at = self.now;
            crate::fx::trigger_snow_blizzard();
        } else {
            self.new_year_pop = super::Pop::default();
        }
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
}
