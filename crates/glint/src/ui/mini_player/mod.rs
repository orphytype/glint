mod controls;

use self::controls::{
    ambient_wash, base_opacity, chrome_pill, glass_rim_overlay, ink1, ink2, ink3, mini_cover_btn, mini_ibtn, mini_mode_btn, mini_play_btn, mini_seek_bar, mini_volume_slider,
    surface_bg, veil_c,
};
use std::hash::{Hash, Hasher};

use rune::{AppHandle, Color, Cursor, Drag, El, Icon, Key, KeyEvent, Phase, Pixels, SurfaceFit, TextStyle, Transition, Tx, WheelEvent, col, el, icon, row};

use super::kit::{Hover as _, label};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::store::{MiniStyle, Repeat};
use crate::theme as th;
use crate::ui::np::icons as ni;

const MINI_TITLE: TextStyle = TextStyle::new(13.5, 640.0).family(th::SANS).tracking(-0.15).lh(17.5);
const MINI_TITLE_LG: TextStyle = TextStyle::new(15.0, 680.0).family(th::SANS).tracking(-0.25).lh(19.0);
const MINI_SUB: TextStyle = TextStyle::new(12.0, 480.0).family(th::SANS).lh(15.5);
const MINI_TIME: TextStyle = TextStyle::new(10.5, 520.0).family(th::SANS).lh(13.0).features("'tnum' 1");
const HEART_HEX: u32 = 0xff4f70;
const DISLIKE_HEX: u32 = 0xef5350;

pub struct MiniState {
    pub main_app: Option<AppHandle<State>>,
    pub win: Option<rune::WindowHandle>,
    pub lang: Lang,
    pub style: MiniStyle,
    pub always_on_top: bool,
    pub opacity: f32,
    pub light: bool,
    pub accent: Color,
    pub tint: [f32; 3],
    pub tint2: [f32; 3],
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<Pixels>,
    pub soft_cover: Option<Pixels>,
    pub playing: bool,
    pub liked: bool,
    pub disliked: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub volume: f32,
    pub pos_ms: u64,
    pub dur_ms: u64,
    pub can_prev: bool,
    pub can_next: bool,
    pub scrubbing: bool,
}

impl Default for MiniState {
    fn default() -> Self {
        Self {
            main_app: None,
            win: None,
            lang: Lang::Ru,
            style: MiniStyle::Standard,
            always_on_top: true,
            opacity: 0.95,
            light: false,
            accent: th::rgb(0xffbe55),
            tint: [0.10, 0.10, 0.12],
            tint2: [0.14, 0.14, 0.18],
            track_id: String::new(),
            title: String::new(),
            artist: String::new(),
            cover: None,
            soft_cover: None,
            playing: false,
            liked: false,
            disliked: false,
            shuffle: false,
            repeat: Repeat::Off,
            volume: 0.8,
            pos_ms: 0,
            dur_ms: 0,
            can_prev: false,
            can_next: false,
            scrubbing: false,
        }
    }
}

impl MiniState {
    fn send(&self, f: impl FnOnce(&mut State) + Send + 'static) {
        if let Some(app) = &self.main_app {
            app.update(move |s, _tx| {
                f(s);
                s.sync_mini();
            });
        }
    }

    fn toggle_pin(&mut self) {
        let next = !self.always_on_top;
        self.always_on_top = next;
        if let Some(win) = &self.win {
            win.set_always_on_top(next);
        }
        self.send(move |s| {
            s.settings.mini_always_on_top = next;
            s.mark_settings_dirty();
        });
    }

    fn cycle_style(&mut self) {
        let next = self.style.next();
        self.style = next;
        self.send(move |s| s.set_mini_style(next));
    }

    fn toggle_like(&mut self) {
        if self.track_id.is_empty() {
            return;
        }
        self.liked = !self.liked;
        if self.liked {
            self.disliked = false;
        }
        self.send(|s| {
            if let Some(t) = s.current().cloned() {
                s.toggle_like(&t);
            }
        });
    }

    fn toggle_dislike(&mut self) {
        if self.track_id.is_empty() {
            return;
        }
        self.disliked = !self.disliked;
        if self.disliked {
            self.liked = false;
        }
        self.send(|s| {
            if let Some(t) = s.current().cloned() {
                s.toggle_dislike(&t);
            }
        });
    }

    fn nudge_volume(&mut self, delta: f32) {
        let next = (self.volume + delta).clamp(0.0, 1.0);
        self.volume = next;
        self.send(move |s| s.set_volume(next));
    }

    fn nudge_seek(&mut self, delta_ms: i64) {
        if self.dur_ms == 0 {
            return;
        }
        let end = self.dur_ms.saturating_sub(1) as i64;
        let next = (self.pos_ms as i64 + delta_ms).clamp(0, end.max(0)) as u64;
        self.pos_ms = next;
        self.send(move |s| s.seek_ms(next));
    }
}

pub fn on_key(m: &mut MiniState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    let mod_held = ev.mods.ctrl || ev.mods.cmd;
    match &ev.key {
        Key::Escape => {
            m.send(State::expand_mini_player);
            true
        }
        Key::Left => {
            if mod_held {
                if m.can_prev {
                    m.send(State::prev);
                }
            } else {
                m.nudge_seek(-5_000);
            }
            true
        }
        Key::Right => {
            if mod_held {
                if m.can_next {
                    m.send(State::next);
                }
            } else {
                m.nudge_seek(5_000);
            }
            true
        }
        Key::Up => {
            m.nudge_volume(0.05);
            true
        }
        Key::Down => {
            m.nudge_volume(-0.05);
            true
        }
        Key::Tab => {
            m.cycle_style();
            true
        }
        Key::Text(t) if !mod_held && !ev.mods.alt => match t.as_str() {
            " " => {
                m.playing = !m.playing;
                m.send(State::toggle_pause);
                true
            }
            "m" | "M" | "ь" | "Ь" => {
                m.send(State::toggle_mute);
                true
            }
            "l" | "L" | "д" | "Д" => {
                m.toggle_like();
                true
            }
            "d" | "D" | "в" | "В" => {
                m.toggle_dislike();
                true
            }
            "p" | "P" | "з" | "З" => {
                m.toggle_pin();
                true
            }
            "v" | "V" | "м" | "М" => {
                m.cycle_style();
                true
            }
            _ => false,
        },
        _ => false,
    }
}

impl State {
    pub fn set_mini_player(&mut self, open: bool) {
        if self.headless || self.mini_open == open {
            return;
        }
        self.mini_open = open;
        self.mini_sync_key = 0;
        if open {
            self.sync_mini();
            if let Some(win) = &self.mini_win {
                win.resize_instant(self.settings.mini_style.size());
                win.set_always_on_top(self.settings.mini_always_on_top);
                let sz = self.settings.mini_style.size();
                match self.settings.mini_pos {
                    Some(pos) if mini_pos_on_screen(pos) => win.set_position(crate::platform::place::clamp_pos(pos, sz)),
                    _ => {
                        win.place(rune::DisplayTarget::Primary, rune::OverlayPlacement::Edge { edge: rune::ScreenEdge::Bottom, margin: 72.0, align: rune::Align::End, inset: 24.0 })
                    }
                }
                win.open();
                #[cfg(windows)]
                crate::platform::resize::install_mini_clamp(win);
            }
            if let Some(app) = self.app.clone()
                && app.is_visible()
            {
                self.remax = crate::platform::place::hold(&app);
                app.hide();
            }
        } else {
            if let Some(win) = self.mini_win.clone() {
                if let Some(p) = win.placement() {
                    self.settings.mini_pos = Some(p.position);
                    self.mark_settings_dirty();
                }
                win.close();
            }
            if let Some(app) = self.app.clone()
                && !app.is_visible()
                && !self.keeps_running_when_closed()
            {
                self.arm_reopen_if_gpu_cold();
                app.open();
            }
        }
    }

    fn arm_reopen_if_gpu_cold(&mut self) {
        let cold = !crate::fx::gpu_up()
            || !crate::fx::glass_settled()
            || (self.np_open && self.current().is_some() && !crate::fx::stage_settled())
            || (self.session == crate::app::Session::Live && self.page == crate::app::Page::Home && !crate::fx::wave_settled());
        if cold && self.launch.is_none() {
            crate::ui::splash::arm_reopen(self);
        }
    }

    pub fn expand_mini_player(&mut self) {
        self.set_mini_player(false);
        self.arm_reopen_if_gpu_cold();
        if let Some(app) = &self.app {
            app.open();
        }
    }

    pub fn toggle_mini_player(&mut self) {
        self.set_mini_player(!self.mini_open);
    }

    pub fn set_mini_style(&mut self, style: MiniStyle) {
        if self.settings.mini_style == style {
            return;
        }
        self.settings.mini_style = style;
        self.mark_settings_dirty();
        if let Some(win) = &self.mini_win {
            let sz = style.size();
            if self.mini_open {
                let pos = win.placement().map(|p| p.position);
                win.resize_instant(sz);
                if let Some(pos) = pos {
                    win.set_position(crate::platform::place::clamp_pos(pos, sz));
                }
            } else {
                win.resize_instant(sz);
            }
        }
        self.mini_sync_key = 0;
        self.sync_mini();
    }

    pub fn set_mini_always_on_top(&mut self, on: bool) {
        self.settings.mini_always_on_top = on;
        self.mark_settings_dirty();
        if let Some(win) = &self.mini_win {
            win.set_always_on_top(on);
        }
        self.mini_sync_key = 0;
        self.sync_mini();
    }

    pub fn set_mini_opacity(&mut self, opacity: f32) {
        self.settings.mini_opacity = opacity.clamp(0.65, 1.0);
        self.mark_settings_dirty();
        self.mini_sync_key = 0;
        self.sync_mini();
    }

    pub fn sync_mini(&mut self) {
        if !self.mini_open || self.headless {
            return;
        }
        let Some(mini_app) = self.mini_app.clone() else { return };
        let cur = self.current();
        let track_id_owned = cur.map(|t| t.id.clone()).unwrap_or_default();
        let title = cur.map(glint_core::api::Track::full_title).unwrap_or_default();
        let artist = cur.map(glint_core::api::Track::artists_line).unwrap_or_default();
        let cov_key = cur
            .and_then(|t| State::cover_key_px(t.cover_template(), crate::art::COVER_LG))
            .filter(|k| self.art.ready(k))
            .or_else(|| cur.and_then(|t| State::cover_key(t.cover_template())));
        let cover_px = cov_key.as_deref().map(|k| self.art.pixels(k));
        let soft_px = cov_key.as_deref().and_then(|k| self.art.soft(k));
        let has_cover = cover_px.is_some();
        let has_soft = soft_px.is_some();
        let pos_sec = self.player.pos_ms / 1000;
        let dur_sec = self.player.dur_ms / 1000;
        let liked = !track_id_owned.is_empty() && self.is_liked(&track_id_owned);
        let disliked = !track_id_owned.is_empty() && self.is_disliked(&track_id_owned);
        let light = self.is_light();
        let accent = self.pal().accent;
        let vol_q = (self.player.volume.clamp(0.0, 1.0) * 100.0).round() as u8;
        let op_q = (self.settings.mini_opacity.clamp(0.65, 1.0) * 100.0).round() as u8;
        let can_prev = self.can_prev();
        let can_next = self.can_next();

        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        track_id_owned.hash(&mut hasher);
        has_cover.hash(&mut hasher);
        has_soft.hash(&mut hasher);
        self.player.playing.hash(&mut hasher);
        pos_sec.hash(&mut hasher);
        dur_sec.hash(&mut hasher);
        liked.hash(&mut hasher);
        disliked.hash(&mut hasher);
        self.player.shuffle.hash(&mut hasher);
        (self.player.repeat as u8).hash(&mut hasher);
        vol_q.hash(&mut hasher);
        (self.settings.mini_style as u8).hash(&mut hasher);
        self.settings.mini_always_on_top.hash(&mut hasher);
        op_q.hash(&mut hasher);
        light.hash(&mut hasher);
        self.settings.accent.hash(&mut hasher);
        self.palette.accent.map(f32::to_bits).hash(&mut hasher);
        self.palette.colors[0].map(f32::to_bits).hash(&mut hasher);
        self.palette.colors[1].map(f32::to_bits).hash(&mut hasher);
        can_prev.hash(&mut hasher);
        can_next.hash(&mut hasher);
        (self.lang as u8).hash(&mut hasher);
        let key = hasher.finish();
        if key == self.mini_sync_key {
            return;
        }
        self.mini_sync_key = key;

        let lang = self.lang;
        let style = self.settings.mini_style;
        let always_on_top = self.settings.mini_always_on_top;
        let opacity = self.settings.mini_opacity;
        let playing = self.player.playing;
        let shuffle = self.player.shuffle;
        let repeat = self.player.repeat;
        let volume = self.player.volume;
        let pos_ms = self.player.pos_ms;
        let dur_ms = self.player.dur_ms;
        let tint = self.palette.colors[0];
        let tint2 = self.palette.colors[1];
        let main_app = self.app.clone();
        let win = self.mini_win.clone();

        mini_app.update(move |m, _tx| {
            m.main_app = main_app;
            m.win = win;
            m.lang = lang;
            m.style = style;
            m.always_on_top = always_on_top;
            m.opacity = opacity;
            m.light = light;
            m.accent = accent;
            m.tint = tint;
            m.tint2 = tint2;
            m.track_id = track_id_owned;
            m.title = title;
            m.artist = artist;
            m.cover = cover_px;
            m.soft_cover = soft_px;
            m.playing = playing;
            m.liked = liked;
            m.disliked = disliked;
            m.shuffle = shuffle;
            m.repeat = repeat;
            m.volume = volume;
            if !m.scrubbing {
                m.pos_ms = pos_ms;
            }
            m.dur_ms = dur_ms;
            m.can_prev = can_prev;
            m.can_next = can_next;
        });
    }
}

fn mini_pos_on_screen(position: (i32, i32)) -> bool {
    crate::platform::place::rect_on_screen(position, (160, 60))
}

fn mini_wheel(m: &mut MiniState, e: WheelEvent, _tx: &mut Tx) -> bool {
    if e.dy == 0.0 {
        return false;
    }
    let step = if e.precise { e.dy * 0.004 } else { e.dy.signum() * 0.05 };
    m.nudge_volume(step);
    true
}

fn title_texts(m: &MiniState) -> (String, String) {
    if m.track_id.is_empty() { (S::TrayNothing.get(m.lang).to_owned(), "Glint".to_owned()) } else { (m.title.clone(), m.artist.clone()) }
}

fn view_compact(m: &MiniState, w: f32, h: f32, corner: f32) -> El {
    let (title, artist) = title_texts(m);
    let frac = if m.dur_ms > 0 { (m.pos_ms as f32 / m.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let track_inset = 18.0;
    let track_w = w - 2.0 * track_inset;
    let prog_w = if frac > 0.002 { (track_w * frac).max(3.5) } else { 0.0 };
    let thumb_x = (track_w * frac - 4.0).clamp(0.0, (track_w - 8.0).max(0.0));

    let prev =
        mini_ibtn(m, "mini-prev", &ni::PREV, 16.0, 28.0, if m.can_prev { ink1(m) } else { ink3(m) }, S::Previous.get(m.lang)).on_press(|m: &mut MiniState| m.send(State::prev));
    let next = mini_ibtn(m, "mini-next", &ni::NEXT, 16.0, 28.0, if m.can_next { ink1(m) } else { ink3(m) }, S::Next.get(m.lang)).on_press(|m: &mut MiniState| m.send(State::next));
    let heart_ic = if m.liked { &ni::HEART_FILL } else { &ni::HEART };
    let heart_col = if m.liked { th::rgb(HEART_HEX) } else { ink2(m) };
    let like = mini_ibtn(m, "mini-like", heart_ic, 15.0, 28.0, heart_col, S::Like.get(m.lang)).on_press(MiniState::toggle_like);
    let style_btn = mini_ibtn(m, "mini-style", &ni::LAYOUT, 13.5, 24.0, ink2(m), S::MiniStyle.get(m.lang)).gop(0.24, 1.0).on_press(MiniState::cycle_style);
    let close = mini_ibtn(m, "mini-close", &ni::CLOSE, 13.5, 24.0, ink2(m), S::Close.get(m.lang)).gop(0.24, 1.0).on_press(|m: &mut MiniState| m.send(|s| s.set_mini_player(false)));

    let scrub = el()
        .key("mini-seek")
        .role("slider")
        .absolute(track_inset, h - 10.0)
        .w(track_w)
        .h(10.0)
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov_group()
        .instant_changes()
        .on_drag(|m: &mut MiniState, d: &mut Drag, _tx: &mut Tx| {
            let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
            let up = d.phase == Phase::Up;
            m.scrubbing = !up;
            m.pos_ms = (f as f64 * m.dur_ms as f64) as u64;
            if up {
                m.send(move |s| s.seek_frac(f));
            }
        })
        .child(el().absolute(0.0, 5.25).w(track_w).h(2.5).radius(1.25).fill(veil_c(m, 0.14)))
        .child(el().absolute(0.0, 5.25).w(prog_w).h(2.5).radius(1.25).fill(ink1(m).alpha(0.88)))
        .child(el().absolute(thumb_x, 2.5).w(8.0).h(8.0).radius(4.0).fill(ink1(m)).gop(0.0, 1.0));

    // Concentric cover geometry: corner = 22, inset = 10 -> cover = 52x52, cover_r = 12.
    el().w(w)
        .h(h)
        .child(ambient_wash(m, w, h, corner))
        .child(
            row()
                .w(w)
                .h(h)
                .pl(10.0)
                .pr(10.0)
                .pb(2.0)
                .gap(11.0)
                .items_center()
                .child(mini_cover_btn(m, 52.0, (corner - 10.0).max(8.0)))
                .child(col().grow(1.0).min_w(0.0).gap(1.5).child(label(title, MINI_TITLE, ink1(m)).truncate()).child(label(artist, MINI_SUB, ink2(m)).truncate()))
                .child(
                    row()
                        .gap(2.0)
                        .items_center()
                        .child(like)
                        .child(prev)
                        .child(mini_play_btn(m, 34.0, 17.5, false))
                        .child(next)
                        .child(el().w(0.5).h(16.0).mx(3.0).fill(veil_c(m, 0.14)).gop(0.24, 1.0))
                        .child(style_btn)
                        .child(close),
                ),
        )
        .child(scrub)
}

fn view_standard(m: &MiniState, w: f32, h: f32, corner: f32) -> El {
    let (title, artist) = title_texts(m);
    let prev =
        mini_ibtn(m, "mini-prev", &ni::PREV, 17.0, 30.0, if m.can_prev { ink1(m) } else { ink3(m) }, S::Previous.get(m.lang)).on_press(|m: &mut MiniState| m.send(State::prev));
    let next = mini_ibtn(m, "mini-next", &ni::NEXT, 17.0, 30.0, if m.can_next { ink1(m) } else { ink3(m) }, S::Next.get(m.lang)).on_press(|m: &mut MiniState| m.send(State::next));
    let heart_ic = if m.liked { &ni::HEART_FILL } else { &ni::HEART };
    let heart_col = if m.liked { th::rgb(HEART_HEX) } else { ink2(m) };
    let like = mini_ibtn(m, "mini-like", heart_ic, 15.5, 28.0, heart_col, S::Like.get(m.lang)).on_press(MiniState::toggle_like);
    let dislike_col = if m.disliked { th::rgb(DISLIKE_HEX) } else { ink3(m) };
    let dislike = mini_ibtn(m, "mini-dislike", &ni::DISLIKE, 15.0, 26.0, dislike_col, S::Dislike.get(m.lang)).on_press(MiniState::toggle_dislike);
    let shuf = mini_mode_btn(m, "mini-shuf", &ni::SHUFFLE, m.shuffle, false, S::Shuffle.get(m.lang)).on_press(|m: &mut MiniState| {
        m.shuffle = !m.shuffle;
        m.send(State::toggle_shuffle);
    });
    let rep_ic = if m.repeat == Repeat::One { &ni::REPEAT_ONE } else { &ni::REPEAT };
    let rep = mini_mode_btn(m, "mini-rep", rep_ic, m.repeat != Repeat::Off, false, S::Repeat.get(m.lang)).on_press(|m: &mut MiniState| {
        m.repeat = m.repeat.next();
        m.send(State::cycle_repeat);
    });

    let top = row()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(mini_cover_btn(m, 58.0, (corner - 10.0).max(10.0)))
        .child(col().grow(1.0).min_w(0.0).gap(2.5).child(label(title, MINI_TITLE_LG, ink1(m)).truncate()).child(label(artist, MINI_SUB, ink2(m)).truncate()));

    let controls = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(row().gap(1.0).items_center().child(like).child(dislike).child(shuf).child(rep))
        .child(row().gap(4.0).items_center().child(prev).child(mini_play_btn(m, 38.0, 19.0, false)).child(next))
        .child(mini_volume_slider(m, 52.0));

    let pill_w = 97.0;
    el().w(w)
        .h(h)
        .child(ambient_wash(m, w, h, corner))
        .child(col().w(w).h(h).px(12.0).py(12.0).justify_between().child(top).child(mini_seek_bar(m, w - 24.0, true, false)).child(controls))
        .child(chrome_pill(m, false).absolute(w - pill_w - 10.0, 10.0))
}

fn view_cover(m: &MiniState, w: f32, h: f32, corner: f32) -> El {
    let (title, artist) = title_texts(m);
    let art_btn = |key: &'static str, ic: &'static Icon, glyph: f32, size: f32, color: Color, tip: &str| {
        row()
            .key(key)
            .role("button")
            .label(tip)
            .help(tip)
            .w(size)
            .h(size)
            .radius(size * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .no_window_drag()
            .hov(th::rgba(0xffffff, 0.14))
            .press(th::rgba(0xffffff, 0.24))
            .child(icon(ic, glyph).color(color))
    };

    let prev = art_btn("mini-prev", &ni::PREV, 17.0, 32.0, if m.can_prev { th::rgb(0xffffff) } else { th::rgba(0xffffff, 0.34) }, S::Previous.get(m.lang))
        .on_press(|m: &mut MiniState| m.send(State::prev));
    let next = art_btn("mini-next", &ni::NEXT, 17.0, 32.0, if m.can_next { th::rgb(0xffffff) } else { th::rgba(0xffffff, 0.34) }, S::Next.get(m.lang))
        .on_press(|m: &mut MiniState| m.send(State::next));
    let heart_ic = if m.liked { &ni::HEART_FILL } else { &ni::HEART };
    let heart_col = if m.liked { th::rgb(HEART_HEX) } else { th::rgba(0xffffff, 0.80) };
    let like = art_btn("mini-like", heart_ic, 16.0, 28.0, heart_col, S::Like.get(m.lang)).on_press(MiniState::toggle_like);
    let dislike_col = if m.disliked { th::rgb(DISLIKE_HEX) } else { th::rgba(0xffffff, 0.54) };
    let dislike = art_btn("mini-dislike", &ni::DISLIKE, 15.0, 26.0, dislike_col, S::Dislike.get(m.lang)).on_press(MiniState::toggle_dislike);
    let shuf = mini_mode_btn(m, "mini-shuf", &ni::SHUFFLE, m.shuffle, true, S::Shuffle.get(m.lang)).on_press(|m: &mut MiniState| {
        m.shuffle = !m.shuffle;
        m.send(State::toggle_shuffle);
    });
    let rep_ic = if m.repeat == Repeat::One { &ni::REPEAT_ONE } else { &ni::REPEAT };
    let rep = mini_mode_btn(m, "mini-rep", rep_ic, m.repeat != Repeat::Off, true, S::Repeat.get(m.lang)).on_press(|m: &mut MiniState| {
        m.repeat = m.repeat.next();
        m.send(State::cycle_repeat);
    });

    let [r, g, b] = m.tint;
    let deck = th::srgb([(0.048 + r * 0.13).min(0.16), (0.050 + g * 0.13).min(0.16), (0.064 + b * 0.13).min(0.18)]);
    let a = base_opacity(m);

    let art_h = w.max(h - 90.0);
    let art_layer = if let Some(px) = &m.cover {
        el().absolute(0.0, 0.0).w(w).h(art_h).pixels_fit(px, SurfaceFit::Fill)
    } else {
        row().absolute(0.0, 0.0).w(w).h(art_h).center().pb(40.0).fill(deck.alpha(a)).child(icon(&ni::NOTE, 48.0).color(th::rgba(0xffffff, 0.24)))
    };

    let fade_y = (h * 0.30).round();
    let fade = el()
        .absolute(0.0, fade_y)
        .w(w)
        .h((h - fade_y).max(1.0))
        .linear_gradient(std::f32::consts::PI, [(0.0, deck.alpha(0.0)), (0.28, deck.alpha(0.46 * a)), (0.58, deck.alpha(0.90 * a)), (1.0, deck.alpha(a))]);

    let info_row = row()
        .w_full()
        .gap(6.0)
        .items_center()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.5)
                .child(label(title, MINI_TITLE_LG, th::rgb(0xffffff)).truncate())
                .child(label(artist, MINI_SUB, th::rgba(0xffffff, 0.74)).truncate()),
        )
        .child(row().gap(2.0).items_center().child(dislike).child(like));

    let controls = row().w_full().items_center().justify_between().child(shuf).child(prev).child(mini_play_btn(m, 40.0, 20.0, true)).child(next).child(rep);

    let deck_box =
        col().absolute(0.0, h - 132.0).w(w).h(132.0).px(14.0).pb(12.0).pt(8.0).justify_between().child(info_row).child(mini_seek_bar(m, w - 28.0, true, true)).child(controls);

    let pill_w = 97.0;
    let _ = corner;
    el().w(w).h(h).fill(deck.alpha(a)).child(art_layer).child(fade).child(deck_box).child(chrome_pill(m, true).absolute(w - pill_w - 10.0, 10.0))
}

fn mini_shell(m: &MiniState) -> El {
    let (w, h) = m.style.size();
    let corner = if m.style == MiniStyle::Cover { 24.0 } else { 22.0 };
    let body = match m.style {
        MiniStyle::Compact => view_compact(m, w, h, corner),
        MiniStyle::Standard => view_standard(m, w, h, corner),
        MiniStyle::Cover => view_cover(m, w, h, corner),
    };
    let dark = m.style == MiniStyle::Cover || !m.light;
    el().key("mini-root")
        .w(w)
        .h(h)
        .radius(corner)
        .continuous_corners()
        .clip_rounded(corner)
        .fill(surface_bg(m))
        .hov_group()
        .transition(Transition::none())
        .child(body)
        .child(glass_rim_overlay(corner, dark))
}

pub fn view(m: &MiniState, cx: &mut rune::Cx<MiniState>) -> El {
    cx.help_look(super::kit::help_look(!m.light));
    mini_shell(m).w_full().h_full().window_drag().on_wheel(mini_wheel)
}

#[cfg(feature = "tooling")]
pub fn preview_showcase(s: &State) -> El {
    let cur = s.current();
    let cov_key = cur.and_then(|t| State::cover_key_px(t.cover_template(), crate::art::COVER_LG)).or_else(|| cur.and_then(|t| State::cover_key(t.cover_template())));
    let cover = cov_key.as_deref().map(|k| s.art.pixels(k));
    let soft_cover = cov_key.as_deref().and_then(|k| s.art.soft(k));
    let make = |style: MiniStyle, playing: bool| MiniState {
        lang: s.lang,
        style,
        always_on_top: true,
        opacity: 0.96,
        light: false,
        accent: s.pal().accent,
        tint: s.palette.colors[0],
        tint2: s.palette.colors[1],
        track_id: cur.map(|t| t.id.clone()).unwrap_or_else(|| "preview".into()),
        title: cur.map(glint_core::api::Track::full_title).unwrap_or_else(|| "Afterglow Drive".into()),
        artist: cur.map(glint_core::api::Track::artists_line).unwrap_or_else(|| "Nova Kestrel".into()),
        cover: cover.clone(),
        soft_cover: soft_cover.clone(),
        playing,
        liked: true,
        disliked: false,
        shuffle: true,
        repeat: Repeat::All,
        volume: 0.76,
        pos_ms: 84_000,
        dur_ms: 208_000,
        can_prev: true,
        can_next: true,
        ..MiniState::default()
    };
    let bar_m = make(MiniStyle::Compact, true);
    let card_m = make(MiniStyle::Standard, true);
    let cover_m = make(MiniStyle::Cover, false);
    row()
        .key("mini-preview-grid")
        .w_full()
        .gap(32.0)
        .items_start()
        .justify_center()
        .child(
            col()
                .gap(28.0)
                .items_start()
                .child(col().gap(10.0).child(label("Полоска · 416×72", th::SMALL, th::text3())).child(mini_shell(&bar_m).shadow(10.0, 32.0, th::rgba(0x000000, 0.45))))
                .child(col().gap(10.0).child(label("Карточка · 388×158", th::SMALL, th::text3())).child(mini_shell(&card_m).shadow(10.0, 32.0, th::rgba(0x000000, 0.45)))),
        )
        .child(col().gap(10.0).child(label("Обложка · 268×326", th::SMALL, th::text3())).child(mini_shell(&cover_m).shadow(10.0, 32.0, th::rgba(0x000000, 0.45))))
}
