use super::super::{Load, Page, Pop, Session, Source, State, ToastGroup};
use crate::i18n::S;
use crate::net::Backend;

impl State {
    pub fn active_screen(&self) -> bool {
        self.headless || (self.window_visible && !self.system_sleeping)
    }

    pub fn needs_audio_analysis(&self) -> bool {
        if !self.active_screen() || !self.player.playing || self.player.loading || self.settings.reduce_motion {
            return false;
        }
        self.np_open || self.np.t > 0.001 || self.page == Page::Home || self.page == Page::Explore
    }

    pub fn bugs_alive(&self) -> bool {
        self.page == Page::Home
            && !self.np_open
            && self.session != Session::LoggedOut
            && self.settings.butterflies
            && !self.settings.reduce_motion
            && (self.headless || (self.window_visible && !self.system_sleeping && (self.player.playing || self.swarm.is_scared(self.now))))
    }

    pub fn trim_offscreen_covers(&mut self) {
        let mut keep = Vec::with_capacity(2 + self.pinned_items.len());
        if let Some(tpl) = self.current().and_then(|t| t.cover_template()) {
            if let Some(card) = State::cover_key(Some(tpl)) {
                keep.push(card);
            }
            if let Some(lg) = State::cover_key_px(Some(tpl), crate::art::COVER_LG) {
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

    pub fn tick(&mut self, t: f64) -> bool {
        self.prev_now = self.now;
        self.now = t;
        if !self.headless && self.session == Session::Live && self.now - self.holiday_checked_at >= 60.0 {
            self.sync_holiday_season();
        }
        if self.settings.fkcensor
            && t - self.fkcensor_checked >= 600.0
            && let Backend::Live(client) = &self.backend
        {
            self.refresh_fkcensor(client.clone());
        }
        let raw_dt = (self.now - self.prev_now).max(0.0) as f32;
        let dt = raw_dt.min(0.25);
        let anim_dt = if raw_dt > 0.1 { 1.0 / 60.0 } else { raw_dt.min(0.05) };
        let mut changed = false;
        if self.settings.show_fps || crate::diag_log::is_enabled() {
            let (avg, low1) = crate::fx::live_fps();
            self.fps_avg = avg;
            self.fps_low1 = low1;
            if self.settings.show_fps {
                let disp = (avg.round() as u32, low1.round() as u32);
                if disp != self.fps_disp {
                    self.fps_disp = disp;
                    if disp.0 > 0 {
                        self.lives.fps_hud.set(format!("{} FPS · 1% {}", disp.0, disp.1));
                    } else {
                        self.lives.fps_hud.set("— FPS");
                    }
                }
            }
            if crate::diag_log::is_enabled() && self.now - self.fps_log_at >= 30.0 && avg > 0.5 {
                self.fps_log_at = self.now;
                crate::diag_log::event("perf", &format!("fps={avg:.1} low1={low1:.1}"));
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
            self.toast_in(ToastGroup::SleepTimer, text);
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
                let mut pop = Pop { t: x.pop_t, v: x.pop_v };
                let moved = if x.closing { pop.settle(0.0, 0.20, 0.90, dt) } else { pop.settle(1.0, 0.30, 0.70, dt) };
                x.pop_t = pop.t;
                x.pop_v = pop.v;
                changed |= moved;
            }
            if x.prev.is_some() || (x.morph_t - 1.0).abs() > 0.0005 || x.morph_v.abs() > 0.002 {
                if self.settings.reduce_motion {
                    x.morph_t = 1.0;
                    x.morph_v = 0.0;
                    x.prev = None;
                    changed = true;
                } else {
                    let mut mp = Pop { t: x.morph_t, v: x.morph_v };
                    let moved = mp.settle(1.0, 0.30, 0.86, dt);
                    x.morph_t = mp.t;
                    x.morph_v = mp.v;
                    changed |= moved;
                    if !moved && (x.morph_t - 1.0).abs() <= 0.004 && x.morph_v.abs() <= 0.006 {
                        x.morph_t = 1.0;
                        x.morph_v = 0.0;
                        x.prev = None;
                        changed = true;
                    }
                }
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
        let due_nav_trim = self.art_trim_at.is_some_and(|at| self.now >= at);
        if !self.menu_moving() && !self.is_resizing() && due_nav_trim {
            self.trim_offscreen_covers();
        }
        changed
    }
}
