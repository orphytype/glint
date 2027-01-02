use glint_core::api::Track;
use rune::PopupAnchor;

use super::{Lightbox, LightboxItem, Load, NpTab, Pop, Popover, Sheet, State, TrackMenu};

impl State {
    pub fn share_link(tx: &mut rune::Tx, title: impl Into<String>, url: impl Into<String>, anchor: impl Into<PopupAnchor>) {
        let title = title.into();
        let url = url.into();
        let fallback = url.clone();
        let mut payload = rune::Share::new().url(url);
        if !title.is_empty() {
            payload = payload.title(title);
        }
        tx.share(payload, anchor, move |s: &mut State, res, tx: &mut rune::Tx| {
            if matches!(res, Err(rune::ShareError::Unsupported(_) | rune::ShareError::Failed(_))) {
                tx.copy(fallback);
                let text = s.tr(crate::i18n::S::LinkCopied);
                s.toast_in(super::ToastGroup::Clipboard, text);
            }
        });
    }

    pub fn close_volume(&mut self) {
        self.vol_open = false;
        self.vol_button_hover = false;
        self.vol_card_hover = false;
        self.vol_bridge_hover = false;
        self.vol_close_at = None;
    }

    pub fn menu_visible(&self) -> bool {
        self.menu_open || self.menu.t > 0.001 || self.menu.v != 0.0
    }

    pub(crate) fn tick_menu(&mut self, dt: f32) -> bool {
        let instant = self.settings.reduce_motion;
        let np_target = self.np_open && self.current().is_some();
        let bar_target = self.session != super::Session::LoggedOut && self.bar_active() && self.page != super::Page::Home;
        let settle_zero = |pop: &mut Pop, dragging: bool, response: f32, zeta: f32| -> bool {
            if dragging {
                return false;
            }
            if instant {
                let had = pop.t != 0.0 || pop.v != 0.0;
                if had {
                    *pop = Pop::default();
                }
                had
            } else {
                pop.settle(0.0, response, zeta, dt)
            }
        };
        let any_sheet_open = self.sheet_open || self.popover_open || self.tmenu_open || self.menu_open;
        let sheet_drag_moved = if any_sheet_open { settle_zero(&mut self.sheet_drag, self.sheet_dragging, 0.30, 0.86) } else { false };
        let lightbox_dy_moved = if self.lightbox_open { settle_zero(&mut self.lightbox_drag_y, self.lightbox_dragging, 0.34, 0.88) } else { false };
        let lightbox_dx_moved = if self.lightbox_open { settle_zero(&mut self.lightbox_drag_x, self.lightbox_dragging, 0.30, 0.88) } else { false };
        let home_swipe_moved = settle_zero(&mut self.home_swipe, self.home_swiping, 0.34, 0.74);
        let mbar_swipe_moved = settle_zero(&mut self.mbar_swipe, self.mbar_swiping, 0.34, 0.74);
        let np_swipe_moved = settle_zero(&mut self.np_swipe, self.np_swiping, 0.34, 0.74);
        let cover_target = if self.player.playing { 1.0 } else { 0.965 };
        let cover_scale_moved = if instant {
            let diff = (self.cover_scale.t - cover_target).abs() > 0.0005 || self.cover_scale.v != 0.0;
            if diff {
                self.cover_scale = Pop { t: cover_target, v: 0.0 };
            }
            diff
        } else {
            self.cover_scale.settle(cover_target, 0.26, 0.90, dt)
        };
        let play_target = if self.player.playing { 1.0 } else { 0.0 };
        let play_morph_moved = if instant {
            let diff = (self.play_morph.t - play_target).abs() > 0.0005 || self.play_morph.v != 0.0;
            if diff {
                self.play_morph = Pop { t: play_target, v: 0.0 };
            }
            diff
        } else {
            self.play_morph.settle(play_target, 0.22, 0.96, dt)
        };
        if self.player.loading {
            if self.loading_since.is_none() {
                self.loading_since = Some(self.now);
            }
        } else {
            self.loading_since = None;
        }
        let load_target = if self.show_play_loader() { 1.0 } else { 0.0 };
        let load_morph_moved = if instant {
            let diff = (self.load_morph.t - load_target).abs() > 0.0005 || self.load_morph.v != 0.0;
            if diff {
                self.load_morph = Pop { t: load_target, v: 0.0 };
            }
            diff
        } else {
            self.load_morph.settle(load_target, 0.16, 0.92, dt)
        };
        let focus_thumb_target = if self.np_open && self.np_panel() != NpTab::Closed { 1.0 } else { 0.0 };
        let focus_thumb_moved = if instant {
            let diff = (self.focus_thumb.t - focus_thumb_target).abs() > 0.0005 || self.focus_thumb.v != 0.0;
            if diff {
                self.focus_thumb = Pop { t: focus_thumb_target, v: 0.0 };
            }
            diff
        } else {
            self.focus_thumb.settle(focus_thumb_target, 0.24, 0.92, dt)
        };
        let mut marquee_moved = false;
        if let Some(ms) = &mut self.marquee_scrub
            && !ms.dragging
        {
            if ms.vel.abs() > 2.0 {
                ms.offset += ms.vel * dt;
                ms.vel *= (-7.5 * dt).exp();
                let lo = -ms.max_scroll;
                if ms.offset > 0.0 {
                    ms.offset *= 0.78;
                    ms.vel *= 0.5;
                } else if ms.offset < lo {
                    ms.offset = lo + (ms.offset - lo) * 0.78;
                    ms.vel *= 0.5;
                }
                marquee_moved = true;
            } else {
                ms.vel = 0.0;
                let lo = -ms.max_scroll;
                if ms.offset > 0.2 {
                    ms.offset *= (-14.0 * dt).exp();
                    if ms.offset < 0.2 {
                        ms.offset = 0.0;
                    }
                    marquee_moved = true;
                } else if ms.offset < lo - 0.2 {
                    ms.offset = lo + (ms.offset - lo) * (-14.0 * dt).exp();
                    if (ms.offset - lo).abs() < 0.2 {
                        ms.offset = lo;
                    }
                    marquee_moved = true;
                } else if self.now >= ms.hold_until {
                    self.marquee_scrub = None;
                    marquee_moved = true;
                }
            }
        }
        let mobile = crate::ui::kit::is_mobile();
        let island_active = self.toasts.iter().any(|t| !t.closing) || self.download_activity.is_some_and(|a| a.active > 0 || self.now - a.changed_at <= 3.8);
        let island_target = if island_active { 1.0 } else { 0.0 };
        let island_moved = if instant {
            let diff = (self.island_pop.t - island_target).abs() > 0.0005 || self.island_pop.v != 0.0;
            if diff {
                self.island_pop = Pop { t: island_target, v: 0.0 };
            }
            diff
        } else if island_active {
            if mobile { self.island_pop.settle(1.0, 0.26, 0.82, dt) } else { self.island_pop.settle(1.0, 0.20, 0.92, dt) }
        } else if mobile {
            self.island_pop.settle(0.0, 0.18, 0.95, dt)
        } else {
            self.island_pop.settle(0.0, 0.14, 1.0, dt)
        };
        let toast_drag_moved = settle_zero(&mut self.toast_drag_y, self.toast_dragging, 0.28, 0.84);
        let ny_target = if self.new_year_open { 1.0 } else { 0.0 };
        let ny_moved = if instant {
            let diff = (self.new_year_pop.t - ny_target).abs() > 0.0005 || self.new_year_pop.v != 0.0;
            if diff {
                self.new_year_pop = Pop { t: ny_target, v: 0.0 };
            }
            diff
        } else if self.new_year_open {
            self.new_year_pop.settle(1.0, 0.38, 0.82, dt)
        } else {
            self.new_year_pop.settle(0.0, 0.24, 0.92, dt)
        };
        if !island_active && self.island_pop.t <= 0.002 && self.island_pop.v.abs() <= 0.002 && self.island_last.is_some() {
            self.island_last = None;
        }
        let mut changed = self.menu.step(self.menu_open, dt, instant)
            | self.tmenu.step(self.tmenu_open, dt, instant)
            | self.vol.step(self.vol_open, dt, instant)
            | if self.np_dragging { false } else { self.np.glide(np_target, dt, instant) }
            | self.pop.step(self.popover_open, dt, instant)
            | self.sheet_pop.morph(self.sheet_open, dt, instant)
            | self.lightbox_pop.lightbox(self.lightbox_open, dt, instant)
            | lightbox_dy_moved
            | lightbox_dx_moved
            | self.settings_pop.step(self.settings_open, dt, instant)
            | self.whats_new_pop.step(self.whats_new_open, dt, instant)
            | self.np_settings_pop.step(self.np_settings_open, dt, instant)
            | self.bar_pop.step(bar_target, dt, instant)
            | self.page_pop.nav(dt, instant)
            | sheet_drag_moved
            | home_swipe_moved
            | mbar_swipe_moved
            | np_swipe_moved
            | cover_scale_moved
            | play_morph_moved
            | load_morph_moved
            | focus_thumb_moved
            | marquee_moved
            | island_moved
            | toast_drag_moved
            | ny_moved;
        if !self.sheet_open && self.sheet_pop.t == 0.0 && self.sheet_pop.v == 0.0 && self.sheet.is_some() {
            self.sheet = None;
            self.sheet_drag = Pop::default();
            changed = true;
        }
        if !self.lightbox_open && self.lightbox_pop.t == 0.0 && self.lightbox_pop.v == 0.0 && self.lightbox.is_some() {
            self.lightbox = None;
            self.lightbox_origin.set(None);
            self.lightbox_drag_y = Pop::default();
            self.lightbox_drag_x = Pop::default();
            changed = true;
        }
        if !self.popover_open && self.pop.t == 0.0 && self.pop.v == 0.0 && self.popover.is_some() {
            self.popover = None;
            if !any_sheet_open {
                self.sheet_drag = Pop::default();
                self.sheet_dragging = false;
            }
            changed = true;
        }
        if !self.tmenu_open && self.tmenu.t == 0.0 && self.tmenu.v == 0.0 && self.track_menu.is_some() {
            self.track_menu = None;
            if !any_sheet_open {
                self.sheet_drag = Pop::default();
                self.sheet_dragging = false;
            }
            changed = true;
        }
        if !any_sheet_open
            && !self.sheet_dragging
            && (self.sheet_drag.t != 0.0 || self.sheet_drag.v != 0.0)
            && !self.popover_visible()
            && !self.track_menu_visible()
            && !self.menu_visible()
            && !self.sheet_visible()
        {
            self.sheet_drag = Pop::default();
            changed = true;
        }
        changed
    }

    pub fn settings_visible(&self) -> bool {
        self.settings_open || self.settings_pop.t > 0.001 || self.settings_pop.v != 0.0
    }

    pub fn whats_new_visible(&self) -> bool {
        self.whats_new_open || self.whats_new_pop.t > 0.001 || self.whats_new_pop.v != 0.0
    }

    pub fn np_settings_visible(&self) -> bool {
        self.np_open && (self.np_settings_open || self.np_settings_pop.t > 0.001 || self.np_settings_pop.v != 0.0)
    }

    pub fn toggle_np_settings(&mut self) {
        let next = !self.np_settings_open;
        if next {
            self.menu_open = false;
            self.tmenu_open = false;
            self.popover_open = false;
            self.close_volume();
        }
        self.np_settings_open = next;
    }

    pub fn bar_active(&self) -> bool {
        self.current().is_some() || (self.player.wave_fetching && self.wave_label.is_some())
    }

    pub fn bar_visible(&self) -> bool {
        let active = self.bar_active();
        let want = self.session != super::Session::LoggedOut && active && self.page != super::Page::Home;
        want || (active && (self.bar_pop.t > 0.001 || self.bar_pop.v != 0.0))
    }

    /// Returns true once playback has been loading continuously past the 280 ms grace window.
    pub fn show_play_loader(&self) -> bool {
        self.player.loading && self.loading_since.is_some_and(|at| self.now - at >= 0.28)
    }

    pub fn menu_moving(&self) -> bool {
        let bar_target = self.session != super::Session::LoggedOut && self.bar_active() && self.page != super::Page::Home;
        self.menu.moving(self.menu_open)
            || self.tmenu.moving(self.tmenu_open)
            || self.vol.moving(self.vol_open)
            || self.np_dragging
            || self.np.moving(self.np_open && self.current().is_some())
            || self.pop.moving(self.popover_open)
            || self.sheet_pop.moving(self.sheet_open)
            || self.lightbox_pop.moving(self.lightbox_open)
            || (self.lightbox_open
                && !self.lightbox_dragging
                && (self.lightbox_drag_y.t != 0.0 || self.lightbox_drag_y.v != 0.0 || self.lightbox_drag_x.t != 0.0 || self.lightbox_drag_x.v != 0.0))
            || self.settings_pop.moving(self.settings_open)
            || self.whats_new_pop.moving(self.whats_new_open)
            || self.np_settings_pop.moving(self.np_settings_open)
            || self.bar_pop.moving(bar_target)
            || self.page_pop.moving(true)
            || ((self.sheet_open || self.popover_open || self.tmenu_open || self.menu_open) && !self.sheet_dragging && (self.sheet_drag.t != 0.0 || self.sheet_drag.v != 0.0))
            || (!self.home_swiping && (self.home_swipe.t != 0.0 || self.home_swipe.v != 0.0))
            || (!self.mbar_swiping && (self.mbar_swipe.t != 0.0 || self.mbar_swipe.v != 0.0))
            || (!self.np_swiping && (self.np_swipe.t != 0.0 || self.np_swipe.v != 0.0))
            || (self.cover_scale.t - if self.player.playing { 1.0 } else { 0.965 }).abs() > 0.0005
            || self.cover_scale.v.abs() > 0.001
            || (self.play_morph.t - if self.player.playing { 1.0 } else { 0.0 }).abs() > 0.0005
            || self.play_morph.v.abs() > 0.001
            || (self.load_morph.t - if self.show_play_loader() { 1.0 } else { 0.0 }).abs() > 0.0005
            || self.load_morph.v.abs() > 0.001
            || (self.focus_thumb.t - if self.np_open && self.np_panel() != NpTab::Closed { 1.0 } else { 0.0 }).abs() > 0.0005
            || self.focus_thumb.v.abs() > 0.001
            || self.marquee_scrub.as_ref().is_some_and(|ms| !ms.dragging && (ms.vel.abs() > 2.0 || ms.offset > 0.2 || ms.offset < -ms.max_scroll - 0.2))
            || (self.island_pop.t - if !self.toasts.is_empty() || self.download_activity.is_some_and(|a| a.active > 0 || self.now - a.changed_at <= 3.8) { 1.0 } else { 0.0 }).abs()
                > 0.0005
            || self.island_pop.v.abs() > 0.001
            || (!self.toast_dragging && (self.toast_drag_y.t != 0.0 || self.toast_drag_y.v != 0.0))
            || (self.new_year_pop.t - if self.new_year_open { 1.0 } else { 0.0 }).abs() > 0.0005
            || self.new_year_pop.v.abs() > 0.001
            || (self.new_year_open && !self.settings.reduce_motion)
            || self.blizzard_active()
            || self.toasts.iter().any(|t| {
                let tgt = if t.closing { 0.0 } else { 1.0 };
                (t.pop_t - tgt).abs() > 0.001
                    || t.pop_v.abs() > 0.002
                    || t.prev.is_some()
                    || (t.morph_t - 1.0).abs() > 0.001
                    || t.morph_v.abs() > 0.002
                    || (self.now - t.shake_at < 0.52 && !self.settings.reduce_motion)
            })
            || (self.wave_arc - self.wave_arc_to).abs() > 0.0005
            || self.wave_arc_vel.abs() > 0.002
    }

    pub fn vol_visible(&self) -> bool {
        self.vol_open || self.vol.t > 0.001 || self.vol.v != 0.0
    }

    pub fn open_track_menu(&mut self, track: Track, queue_index: Option<usize>, anchor: PopupAnchor) {
        self.menu_open = false;
        self.close_volume();
        self.sheet_drag = Pop::default();
        self.sheet_dragging = false;
        self.prefetch_own_playlist_tracks();
        self.track_menu = Some(TrackMenu { track, queue_index, anchor, player: false, pl_hover: false, pl_panel_hover: false, pl_bridge_hover: false, pl_pinned: false });
        self.tmenu_open = true;
        crate::haptic::tick();
    }

    pub fn open_player_menu(&mut self, anchor: PopupAnchor) {
        let Some(t) = self.current().cloned() else { return };
        self.open_track_menu(t, None, anchor);
        if let Some(m) = &mut self.track_menu {
            m.player = true;
        }
    }

    pub fn open_sheet(&mut self, what: Sheet) {
        self.close_track_menu();
        self.close_popover();
        self.menu_open = false;
        self.close_volume();
        if let Sheet::Track(t) = &what {
            self.load_sheet_credits(t);
        }
        self.sheet = Some(what);
        self.sheet_open = true;
        self.sheet_seq += 1;
        self.sheet_drag = Pop::default();
        self.sheet_dragging = false;
    }

    fn load_sheet_credits(&mut self, track: &Track) {
        if self.sheet_credits.0.as_deref() == Some(track.id.as_str()) && matches!(self.sheet_credits.1, Load::Ready(_) | Load::Loading) {
            return;
        }
        self.sheet_credits = (Some(track.id.clone()), Load::Loading);
        let (b, t, id) = (self.backend.clone(), track.clone(), track.id.clone());
        self.job(async move { b.credits(&t).await }, move |s, _, res| {
            if s.sheet_credits.0.as_deref() != Some(id.as_str()) {
                return;
            }
            s.sheet_credits.1 = match res {
                Ok(c) => Load::Ready(c),
                Err(e) => Load::Failed(e.to_string()),
            };
        });
    }

    pub fn sheet_visible(&self) -> bool {
        self.sheet.is_some() && (self.sheet_open || self.sheet_pop.t > 0.001 || self.sheet_pop.v != 0.0)
    }

    pub fn open_lightbox(&mut self, items: Vec<LightboxItem>, index: usize) {
        if items.is_empty() {
            return;
        }
        self.close_track_menu();
        self.close_popover();
        self.menu_open = false;
        self.close_volume();
        let idx = index.min(items.len() - 1);
        self.lightbox = Some(Lightbox { items, index: idx });
        self.lightbox_open = true;
        self.lightbox_drag_y = Pop::default();
        self.lightbox_drag_x = Pop::default();
        self.lightbox_dragging = false;
        self.lightbox_drag_axis = 0;
        self.lightbox_origin.set(None);
    }

    pub fn open_lightbox_one(&mut self, template: impl Into<String>, title: impl Into<String>, subtitle: impl Into<String>, source_key: impl Into<String>, source_radius: f32) {
        self.open_lightbox(vec![LightboxItem { template: template.into(), title: title.into(), subtitle: subtitle.into(), source_key: source_key.into(), source_radius }], 0);
    }

    pub fn close_lightbox(&mut self) {
        self.lightbox_open = false;
    }

    pub fn lightbox_step(&mut self, delta: isize) {
        let Some(lb) = &mut self.lightbox else { return };
        if lb.items.len() <= 1 {
            return;
        }
        let next = (lb.index as isize + delta).clamp(0, (lb.items.len() - 1) as isize) as usize;
        if next != lb.index {
            lb.index = next;
            self.lightbox_origin.set(None);
        }
    }

    pub fn lightbox_visible(&self) -> bool {
        self.lightbox.is_some() && (self.lightbox_open || self.lightbox_pop.t > 0.001 || self.lightbox_pop.v != 0.0)
    }

    pub fn close_track_menu(&mut self) {
        self.tmenu_open = false;
    }

    pub fn open_popover(&mut self, p: Popover) {
        let again = self.popover_open && self.popover.as_ref().is_some_and(|q| std::mem::discriminant(q) == std::mem::discriminant(&p) && q.anchor() == p.anchor());
        self.menu_open = false;
        self.tmenu_open = false;
        self.close_volume();
        if again {
            self.popover_open = false;
            glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Close);
            return;
        }
        if self.popover.is_none() {
            self.pop = Pop::default();
        }
        self.sheet_drag = Pop::default();
        self.sheet_dragging = false;
        self.popover = Some(p);
        self.popover_open = true;
        crate::haptic::tick();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Open);
    }

    pub fn close_popover(&mut self) {
        if self.popover_open {
            glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Close);
        }
        self.popover_open = false;
    }

    pub fn popover_visible(&self) -> bool {
        self.popover.is_some() && (self.popover_open || self.pop.t > 0.001 || self.pop.v != 0.0)
    }

    pub fn lyrics_missing(&self) -> bool {
        if self.current().is_none() {
            return false;
        }
        match &self.lyrics.lyrics {
            Load::Failed(_) => true,
            Load::Ready(l) => l.instrumental || !l.has_words(),
            _ => false,
        }
    }

    pub fn set_np_tab(&mut self, tab: NpTab) {
        if tab == NpTab::Lyrics && self.lyrics_missing() {
            return;
        }
        if self.np_tab == tab {
            return;
        }
        self.np_tab_prev = self.np_tab;
        self.np_tab = tab;
        if tab == NpTab::Lyrics {
            self.lyrics.user_scroll_at = None;
            self.lyrics_opened_at = self.now;
            self.lyrics_snap = 2;
            self.scroll_lyrics = true;
        }
    }

    pub fn np_panel(&self) -> NpTab {
        self.np_tab
    }

    pub fn track_menu_visible(&self) -> bool {
        self.track_menu.is_some() && (self.tmenu_open || self.tmenu.t > 0.001 || self.tmenu.v != 0.0)
    }
}
