//! Menus, popovers, volume card, details sheet, and Now Playing panel visibility.

use rune::PopupAnchor;
use ym_api::Track;

use super::{Lightbox, LightboxItem, Load, NpTab, Pop, Popover, Sheet, State, TrackMenu};

impl State {
    /// Opens the system share sheet for `url` anchored at `anchor`, falling back to clipboard copy
    /// + toast on platforms without a native share manager (e.g. Windows/Linux).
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
                s.toast(text);
            }
        });
    }

    /// Closes the dock volume popover and resets its hover grace state.
    pub fn close_volume(&mut self) {
        self.vol_open = false;
        self.vol_button_hover = false;
        self.vol_card_hover = false;
        self.vol_bridge_hover = false;
        self.vol_close_at = None;
    }

    /// Whether the profile menu is visible (open or still closing).
    pub fn menu_visible(&self) -> bool {
        self.menu_open || self.menu.t > 0.001 || self.menu.v != 0.0
    }

    /// Steps every menu, popover, sheet, settings modal, dock bar, and Now Playing spring.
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
        let sheet_drag_moved = if self.sheet_open { settle_zero(&mut self.sheet_drag, self.sheet_dragging, 0.42, 0.88) } else { false };
        let lightbox_dy_moved = if self.lightbox_open { settle_zero(&mut self.lightbox_drag_y, self.lightbox_dragging, 0.34, 0.88) } else { false };
        let lightbox_dx_moved = if self.lightbox_open { settle_zero(&mut self.lightbox_drag_x, self.lightbox_dragging, 0.30, 0.88) } else { false };
        let home_swipe_moved = settle_zero(&mut self.home_swipe, self.home_swiping, 0.34, 0.74);
        let mbar_swipe_moved = settle_zero(&mut self.mbar_swipe, self.mbar_swiping, 0.34, 0.74);
        let np_swipe_moved = settle_zero(&mut self.np_swipe, self.np_swiping, 0.34, 0.74);
        let cover_target = if self.player.playing { 1.0 } else { 0.90 };
        let cover_scale_moved = if instant {
            let diff = (self.cover_scale.t - cover_target).abs() > 0.0005 || self.cover_scale.v != 0.0;
            if diff {
                self.cover_scale = Pop { t: cover_target, v: 0.0 };
            }
            diff
        } else {
            self.cover_scale.settle(cover_target, 0.34, 0.82, dt)
        };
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
            if mobile { self.island_pop.settle(1.0, 0.34, 0.74, dt) } else { self.island_pop.settle(1.0, 0.26, 0.88, dt) }
        } else if mobile {
            self.island_pop.settle(0.0, 0.22, 0.92, dt)
        } else {
            self.island_pop.settle(0.0, 0.18, 0.96, dt)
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
            | self.bar_pop.step(bar_target, dt, instant)
            | self.page_pop.nav(dt, instant)
            | sheet_drag_moved
            | home_swipe_moved
            | mbar_swipe_moved
            | np_swipe_moved
            | cover_scale_moved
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
            changed = true;
        }
        if !self.tmenu_open && self.tmenu.t == 0.0 && self.tmenu.v == 0.0 && self.track_menu.is_some() {
            self.track_menu = None;
            changed = true;
        }
        changed
    }

    /// Whether the Settings modal is visible (open or still closing).
    pub fn settings_visible(&self) -> bool {
        self.settings_open || self.settings_pop.t > 0.001 || self.settings_pop.v != 0.0
    }

    /// Whether the bottom player dock bar should be up (a track is loaded or a wave is starting).
    pub fn bar_active(&self) -> bool {
        self.current().is_some() || (self.player.wave_fetching && self.wave_label.is_some())
    }

    /// Whether the bottom player dock bar is visible (mounted or still sliding out).
    pub fn bar_visible(&self) -> bool {
        let active = self.bar_active();
        let want = self.session != super::Session::LoggedOut && active && self.page != super::Page::Home;
        want || (active && (self.bar_pop.t > 0.001 || self.bar_pop.v != 0.0))
    }

    /// Whether any menu, sheet, modal, bar, or overlay spring is still animating.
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
            || self.bar_pop.moving(bar_target)
            || self.page_pop.moving(true)
            || (self.sheet_open && !self.sheet_dragging && (self.sheet_drag.t != 0.0 || self.sheet_drag.v != 0.0))
            || (!self.home_swiping && (self.home_swipe.t != 0.0 || self.home_swipe.v != 0.0))
            || (!self.mbar_swiping && (self.mbar_swipe.t != 0.0 || self.mbar_swipe.v != 0.0))
            || (!self.np_swiping && (self.np_swipe.t != 0.0 || self.np_swipe.v != 0.0))
            || (self.cover_scale.t - if self.player.playing { 1.0 } else { 0.90 }).abs() > 0.0005
            || self.cover_scale.v.abs() > 0.001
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
                (t.pop_t - tgt).abs() > 0.001 || t.pop_v.abs() > 0.002 || (self.now - t.shake_at < 0.52 && !self.settings.reduce_motion)
            })
            || (self.wave_arc - self.wave_arc_to).abs() > 0.0005
            || self.wave_arc_vel.abs() > 0.002
    }

    /// Whether the volume card is visible (open or still closing).
    pub fn vol_visible(&self) -> bool {
        self.vol_open || self.vol.t > 0.001 || self.vol.v != 0.0
    }

    /// Opens the context menu for `track` anchored to a cursor point or element key.
    pub fn open_track_menu(&mut self, track: Track, queue_index: Option<usize>, anchor: PopupAnchor) {
        self.menu_open = false;
        self.close_volume();
        self.track_menu = Some(TrackMenu { track, queue_index, anchor, player: false, pl_hover: false, pl_panel_hover: false, pl_bridge_hover: false, pl_pinned: false });
        self.tmenu_open = true;
    }

    /// Opens the context menu for the playing track from the bar or Now Playing screen.
    pub fn open_player_menu(&mut self, anchor: PopupAnchor) {
        let Some(t) = self.current().cloned() else { return };
        self.open_track_menu(t, None, anchor);
        if let Some(m) = &mut self.track_menu {
            m.player = true;
        }
    }

    /// Opens the details modal for a track or the current page.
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

    /// Fetches track credits (performers, authors, label) once per track id.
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

    /// Opens a popover anchored to `p.anchor()`, or toggles it closed if the same anchor is active.
    pub fn open_popover(&mut self, p: Popover) {
        let again = self.popover_open && self.popover.as_ref().is_some_and(|q| std::mem::discriminant(q) == std::mem::discriminant(&p) && q.anchor() == p.anchor());
        self.menu_open = false;
        self.tmenu_open = false;
        self.close_volume();
        if again {
            self.popover_open = false;
            return;
        }
        if self.popover.is_none() {
            self.pop = Pop::default();
        }
        self.popover = Some(p);
        self.popover_open = true;
    }

    pub fn close_popover(&mut self) {
        self.popover_open = false;
    }

    pub fn popover_visible(&self) -> bool {
        self.popover.is_some() && (self.popover_open || self.pop.t > 0.001 || self.pop.v != 0.0)
    }

    /// Whether lyrics for the current track were checked and none are available.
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

    /// Switches the Now Playing side panel while remembering the previous tab for smooth transitions.
    pub fn set_np_tab(&mut self, tab: NpTab) {
        if self.np_tab == tab {
            return;
        }
        self.np_tab_prev = self.np_panel();
        self.np_tab = tab;
    }

    /// Active side panel on Now Playing, keeping the lyrics panel steady while the next track's
    /// lyrics are in flight so it never flashes shut between tracks.
    pub fn np_panel(&self) -> NpTab {
        if self.np_tab != NpTab::Lyrics {
            return self.np_tab;
        }
        let there = match &self.lyrics.lyrics {
            Load::Ready(l) => {
                let v = !l.instrumental && l.has_words();
                self.ly_panel.set(v);
                v
            }
            Load::Failed(_) => {
                self.ly_panel.set(false);
                false
            }
            _ => self.ly_panel.get(),
        };
        if there { NpTab::Lyrics } else { NpTab::Closed }
    }

    pub fn track_menu_visible(&self) -> bool {
        self.track_menu.is_some() && (self.tmenu_open || self.tmenu.t > 0.001 || self.tmenu.v != 0.0)
    }
}
