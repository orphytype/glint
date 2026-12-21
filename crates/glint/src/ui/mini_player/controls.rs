use rune::{Color, Cursor, Drag, El, Icon, Phase, SurfaceFit, Transition, Tx, col, el, icon, row};

use super::{MINI_TIME, MiniState};
use crate::app::State;
use crate::i18n::S;
use crate::player::fmt_time;
use crate::theme as th;
use crate::ui::kit::{Hover as _, label};
use crate::ui::np::icons as ni;

pub(super) fn base_opacity(m: &MiniState) -> f32 {
    m.opacity.clamp(0.65, 1.0)
}

pub(super) fn surface_rgb(m: &MiniState) -> Color {
    let [r, g, b] = m.tint;
    if m.light {
        th::srgb([(0.95 + r * 0.04).min(1.0), (0.95 + g * 0.04).min(1.0), (0.96 + b * 0.04).min(1.0)])
    } else {
        th::srgb([(0.065 + r * 0.13).min(0.20), (0.068 + g * 0.13).min(0.20), (0.082 + b * 0.13).min(0.22)])
    }
}

pub(super) fn surface_bg(m: &MiniState) -> Color {
    surface_rgb(m).alpha(base_opacity(m))
}

pub(super) fn ink1(m: &MiniState) -> Color {
    if m.light { th::rgb(0x141418) } else { th::rgb(0xf5f5f7) }
}

pub(super) fn ink2(m: &MiniState) -> Color {
    if m.light { th::rgba(0x141418, 0.64) } else { th::rgba(0xf5f5f7, 0.66) }
}

pub(super) fn ink3(m: &MiniState) -> Color {
    if m.light { th::rgba(0x141418, 0.40) } else { th::rgba(0xf5f5f7, 0.42) }
}

pub(super) fn veil_c(m: &MiniState, a: f32) -> Color {
    if m.light { th::rgba(0x000000, a * 0.72) } else { th::rgba(0xffffff, a) }
}

pub(super) fn ambient_wash(m: &MiniState, w: f32, h: f32, corner: f32) -> El {
    let a = base_opacity(m);
    let glow = th::srgb(m.tint2);
    let mut layer = el().absolute(0.0, 0.0).w(w).h(h).radius(corner).transition(Transition::none());
    if let Some(px) = &m.soft_cover {
        let strength = if m.light { 0.16 } else { 0.34 };
        layer = layer.child(el().absolute(0.0, 0.0).w(w).h(h).radius(corner).opacity(strength * a).pixels_fit(px, SurfaceFit::Fill));
    }
    let wash = surface_rgb(m);
    let top_a = (if m.light { 0.62 } else { 0.54 }) * a;
    let bot_a = (if m.light { 0.86 } else { 0.80 }) * a;
    layer.child(el().absolute(0.0, 0.0).w(w).h(h).radius(corner).linear_gradient(std::f32::consts::PI, [(0.0, wash.alpha(top_a)), (1.0, wash.alpha(bot_a))])).child(
        el().absolute(0.0, 0.0).w(w).h(h).radius(corner).radial_gradient(
            [0.14, 0.25],
            w.max(h) * 0.72,
            [(0.0, glow.alpha((if m.light { 0.14 } else { 0.22 }) * a)), (1.0, glow.alpha(0.0))],
        ),
    )
}

pub(super) fn mini_ibtn(m: &MiniState, key: &'static str, ic: &'static Icon, glyph: f32, size: f32, color: Color, tip: &str) -> El {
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
        .hov(veil_c(m, 0.09))
        .press(veil_c(m, 0.16))
        .child(icon(ic, glyph).color(color))
}

pub(super) fn mini_play_btn(m: &MiniState, size: f32, glyph: f32, over_art: bool) -> El {
    let tip = if m.playing { S::Pause.get(m.lang) } else { S::Play.get(m.lang) };
    let ic = if m.playing { &ni::PAUSE } else { &ni::PLAY };
    let (bg, fg) = if over_art || !m.light { (th::rgb(0xffffff), th::rgb(0x111114)) } else { (th::rgb(0x141418), th::rgb(0xffffff)) };
    row()
        .key("mini-play")
        .role("button")
        .label(tip)
        .help(tip)
        .w(size)
        .h(size)
        .radius(size * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .fill(bg)
        .hov(bg.alpha(0.90))
        .press(bg.alpha(0.80))
        .on_press(|m: &mut MiniState| {
            m.playing = !m.playing;
            m.send(State::toggle_pause);
        })
        .child(icon(ic, glyph).color(fg))
}

pub(super) fn mini_cover_btn(m: &MiniState, side: f32, radius: f32) -> El {
    let mut box_el = el()
        .key("mini-cover")
        .role("button")
        .label(S::MiniExpand.get(m.lang))
        .help(S::MiniExpand.get(m.lang))
        .w(side)
        .h(side)
        .radius(radius)
        .fill(veil_c(m, 0.08))
        .border(1.0, veil_c(m, 0.12))
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov_group()
        .on_press(|m: &mut MiniState| m.send(State::expand_mini_player));
    if let Some(px) = &m.cover {
        box_el = box_el.child(el().w_full().h_full().radius(radius).pixels_fit(px, SurfaceFit::Fill));
    } else {
        box_el = box_el.child(row().w_full().h_full().center().child(icon(&ni::NOTE, (side * 0.42).clamp(16.0, 42.0)).color(ink3(m))));
    }
    box_el.child(
        row()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius)
            .center()
            .fill(th::rgba(0x0c0e14, 0.52))
            .gop(0.0, 1.0)
            .child(icon(&ni::EXPAND, (side * 0.34).clamp(14.0, 18.0)).color(th::rgb(0xffffff))),
    )
}

pub(super) fn mini_seek_bar(m: &MiniState, w: f32, show_times: bool, dark_art: bool) -> El {
    let frac = if m.dur_ms > 0 { (m.pos_ms as f32 / m.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let fill_w = if frac > 0.002 { (w * frac).max(3.0) } else { 0.0 };
    let thumb_x = (w * frac - 5.0).clamp(0.0, (w - 10.0).max(0.0));
    let track_bg = if dark_art { th::rgba(0xffffff, 0.20) } else { veil_c(m, 0.15) };
    let fill_col = if dark_art { th::rgb(0xffffff) } else { m.accent };
    let thumb_col = if dark_art { th::rgb(0xffffff) } else { ink1(m) };
    let time_col = if dark_art { th::rgba(0xffffff, 0.58) } else { ink3(m) };

    let track = el()
        .key("mini-seek")
        .role("slider")
        .w(w)
        .h(14.0)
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
        .child(el().absolute(0.0, 5.5).w(w).h(3.0).radius(1.5).fill(track_bg))
        .child(el().absolute(0.0, 5.5).w(fill_w).h(3.0).radius(1.5).fill(fill_col))
        .child(el().absolute(thumb_x, 2.0).w(10.0).h(10.0).radius(5.0).fill(thumb_col).gop(0.0, 1.0));
    if !show_times {
        return track;
    }
    let cur_str = fmt_time(m.pos_ms);
    let rem_str = format!("-{}", fmt_time(m.dur_ms.saturating_sub(m.pos_ms)));
    col().w(w).gap(1.0).child(track).child(row().w(w).justify_between().items_center().child(label(cur_str, MINI_TIME, time_col)).child(label(rem_str, MINI_TIME, time_col)))
}

pub(super) fn mini_volume_slider(m: &MiniState, w: f32) -> El {
    let v = m.volume.clamp(0.0, 1.0);
    let fill_w = if v > 0.005 { (w * v).max(3.0) } else { 0.0 };
    let thumb_x = (w * v - 4.0).clamp(0.0, (w - 8.0).max(0.0));
    let ic = if v < 0.01 {
        &ni::VOLUME_MUTE
    } else if v < 0.5 {
        &ni::VOLUME_LOW
    } else {
        &ni::VOLUME
    };
    let mute_btn = mini_ibtn(m, "mini-mute", ic, 14.0, 24.0, ink2(m), S::Mute.get(m.lang)).on_press(|m: &mut MiniState| {
        m.send(State::toggle_mute);
    });
    let bar = el()
        .key("mini-vol")
        .role("slider")
        .w(w)
        .h(18.0)
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov_group()
        .instant_changes()
        .on_drag(|m: &mut MiniState, d: &mut Drag, _tx: &mut Tx| {
            let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
            m.volume = f;
            m.send(move |s| s.set_volume(f));
        })
        .child(el().absolute(0.0, 7.5).w(w).h(3.0).radius(1.5).fill(veil_c(m, 0.16)))
        .child(el().absolute(0.0, 7.5).w(fill_w).h(3.0).radius(1.5).fill(ink2(m)))
        .child(el().absolute(thumb_x, 5.0).w(8.0).h(8.0).radius(4.0).fill(ink1(m)).gop(0.0, 1.0));
    row().gap(2.0).items_center().child(mute_btn).child(bar)
}

pub(super) fn chrome_pill(m: &MiniState, over_art: bool) -> El {
    let lang = m.lang;
    let (pill_bg, pill_edge, ic_idle, hov_col) = if over_art {
        (th::rgba(0x0c0e14, 0.72), th::rgba(0xffffff, 0.16), th::rgba(0xffffff, 0.82), th::rgba(0xffffff, 0.14))
    } else if m.light {
        (surface_rgb(m).alpha(0.95), th::rgba(0x000000, 0.10), th::rgba(0x141418, 0.62), th::rgba(0x000000, 0.07))
    } else {
        (surface_rgb(m).alpha(0.95), th::rgba(0xffffff, 0.13), th::rgba(0xffffff, 0.68), th::rgba(0xffffff, 0.10))
    };
    let pill_btn = |key: &'static str, ic: &'static Icon, col: Color, tip: &str| {
        row()
            .key(key)
            .role("button")
            .label(tip)
            .help(tip)
            .w(22.0)
            .h(22.0)
            .radius(11.0)
            .center()
            .cursor(Cursor::Pointer)
            .no_window_drag()
            .hov(hov_col)
            .press(hov_col)
            .child(icon(ic, 13.0).color(col))
    };
    let pin_ic = if m.always_on_top { &ni::PIN } else { &ni::PIN_OFF };
    let pin_col = if m.always_on_top { m.accent } else { ic_idle };
    let pin = pill_btn("mini-pin", pin_ic, pin_col, S::MiniAlwaysOnTop.get(lang)).on_press(MiniState::toggle_pin);
    let style_btn = pill_btn("mini-style", &ni::LAYOUT, ic_idle, S::MiniStyle.get(lang)).on_press(MiniState::cycle_style);
    let expand = pill_btn("mini-expand", &ni::EXPAND, ic_idle, S::MiniExpand.get(lang)).on_press(|m: &mut MiniState| m.send(State::expand_mini_player));
    let close = pill_btn("mini-close", &ni::CLOSE, ic_idle, S::Close.get(lang)).on_press(|m: &mut MiniState| m.send(|s| s.set_mini_player(false)));

    row()
        .key("mini-chrome")
        .h(26.0)
        .px(3.0)
        .gap(1.0)
        .radius(13.0)
        .items_center()
        .fill(pill_bg)
        .border(1.0, pill_edge)
        .no_window_drag()
        .gop(0.0, 1.0)
        .child(pin)
        .child(style_btn)
        .child(expand)
        .child(close)
}
