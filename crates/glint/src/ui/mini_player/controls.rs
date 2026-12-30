use rune::{Color, Cursor, Drag, El, Icon, Phase, SurfaceFit, Transition, Tx, col, el, icon, row};

use super::{MINI_TIME, MiniState};
use crate::app::State;
use crate::i18n::S;
use crate::player::fmt_time;
use crate::theme as th;
use crate::ui::kit::{self, Hover as _, label};
use crate::ui::np::icons as ni;

pub(super) fn base_opacity(m: &MiniState) -> f32 {
    m.opacity.clamp(0.65, 1.0)
}

pub(super) fn surface_rgb(m: &MiniState) -> Color {
    let [r, g, b] = m.tint;
    if m.light {
        th::srgb([(0.955 + r * 0.035).min(1.0), (0.955 + g * 0.035).min(1.0), (0.965 + b * 0.035).min(1.0)])
    } else {
        th::srgb([(0.058 + r * 0.12).min(0.18), (0.060 + g * 0.12).min(0.18), (0.074 + b * 0.12).min(0.20)])
    }
}

pub(super) fn surface_bg(m: &MiniState) -> Color {
    surface_rgb(m).alpha(base_opacity(m))
}

pub(super) fn ink1(m: &MiniState) -> Color {
    if m.light { th::rgb(0x141418) } else { th::rgb(0xf5f5f7) }
}

pub(super) fn ink2(m: &MiniState) -> Color {
    if m.light { th::rgba(0x141418, 0.66) } else { th::rgba(0xf5f5f7, 0.72) }
}

pub(super) fn ink3(m: &MiniState) -> Color {
    if m.light { th::rgba(0x141418, 0.42) } else { th::rgba(0xf5f5f7, 0.46) }
}

pub(super) fn veil_c(m: &MiniState, a: f32) -> Color {
    if m.light { th::rgba(0x000000, a * 0.72) } else { th::rgba(0xffffff, a) }
}

/// Layered top/bottom specular glass sheen and crisp 0.5pt hairline giving the transparent
/// mini-player sub-window the same Liquid Glass v2 edge reflections as the main app.
pub(super) fn glass_rim_overlay(radius: f32, dark: bool) -> El {
    let top_glint = if dark { th::rgba(0xffffff, 0.16) } else { th::rgba(0xffffff, 0.72) };
    let bot_glint = if dark { th::rgba(0xffffff, 0.065) } else { th::rgba(0x111118, 0.04) };
    let rim_col = if dark { th::rgba(0xffffff, 0.16) } else { th::rgba(0x111118, 0.11) };
    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .continuous_corners()
        .border(0.5, rim_col)
        .linear_gradient(std::f32::consts::PI, [(0.0, top_glint), (0.16, top_glint.alpha(0.0)), (0.86, bot_glint.alpha(0.0)), (1.0, bot_glint)])
        .transition(Transition::none())
}

pub(super) fn ambient_wash(m: &MiniState, w: f32, h: f32, corner: f32) -> El {
    let a = base_opacity(m);
    let glow = th::srgb(m.tint2);
    let mut layer = el().absolute(0.0, 0.0).w(w).h(h).radius(corner).continuous_corners().transition(Transition::none());
    if let Some(px) = &m.soft_cover {
        let strength = if m.light { 0.18 } else { 0.42 };
        layer = layer.child(el().absolute(0.0, 0.0).w(w).h(h).radius(corner).continuous_corners().opacity(strength * a).pixels_fit(px, SurfaceFit::Fill));
    }
    let wash = surface_rgb(m);
    let top_a = (if m.light { 0.56 } else { 0.48 }) * a;
    let bot_a = (if m.light { 0.84 } else { 0.78 }) * a;
    layer
        .child(el().absolute(0.0, 0.0).w(w).h(h).radius(corner).continuous_corners().linear_gradient(std::f32::consts::PI, [(0.0, wash.alpha(top_a)), (1.0, wash.alpha(bot_a))]))
        .child(el().absolute(0.0, 0.0).w(w).h(h).radius(corner).continuous_corners().radial_gradient(
            [0.14, 0.22],
            w.max(h) * 0.78,
            [(0.0, glow.alpha((if m.light { 0.16 } else { 0.26 }) * a)), (1.0, glow.alpha(0.0))],
        ))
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
        .hov(veil_c(m, 0.10))
        .press(veil_c(m, 0.18))
        .child(icon(ic, glyph).color(color))
}

pub(super) fn mini_mode_btn(m: &MiniState, key: &'static str, ic: &'static Icon, active: bool, over_art: bool, tip: &str) -> El {
    let (glyph, size) = if over_art { (14.5, 28.0) } else { (14.0, 26.0) };
    let col = if active {
        if over_art { th::rgb(0xffffff) } else { ink1(m) }
    } else if over_art {
        th::rgba(0xffffff, 0.56)
    } else {
        ink3(m)
    };
    let hov = if over_art { th::rgba(0xffffff, 0.12) } else { veil_c(m, 0.10) };
    let prs = if over_art { th::rgba(0xffffff, 0.22) } else { veil_c(m, 0.18) };
    let mut b = row()
        .key(key)
        .role("button")
        .label(tip)
        .help(tip)
        .checked(active)
        .w(size)
        .h(size)
        .radius(size * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov(hov)
        .press(prs)
        .child(icon(ic, glyph).color(col));
    if active {
        let dot_col = if over_art { th::rgba(0xffffff, 0.92) } else { ink1(m).alpha(0.88) };
        b = b.child(el().key(format!("{key}-dot")).absolute((size - 3.5) * 0.5, size - 4.0).w(3.5).h(3.5).radius(1.75).fill(dot_col));
    }
    b
}

/// Frosted circular Liquid Glass v2 Play/Pause button matching the main app's dark glass
/// aesthetic and seamless rounded Play/Pause geometry (never a stark solid white circle).
pub(super) fn mini_play_btn(m: &MiniState, size: f32, glyph: f32, over_art: bool) -> El {
    let tip = if m.playing { S::Pause.get(m.lang) } else { S::Play.get(m.lang) };
    let dark = over_art || !m.light;
    let r = size * 0.5;
    let bg = if dark { th::rgba(0xffffff, if over_art { 0.16 } else { 0.12 }) } else { th::rgba(0x111118, 0.08) };
    let hov = if dark { th::rgba(0xffffff, if over_art { 0.24 } else { 0.19 }) } else { th::rgba(0x111118, 0.14) };
    let press = if dark { th::rgba(0xffffff, if over_art { 0.30 } else { 0.25 }) } else { th::rgba(0x111118, 0.20) };
    let fg = if dark { th::rgb(0xffffff) } else { th::rgb(0x141418) };
    row()
        .key("mini-play")
        .role("button")
        .label(tip)
        .help(tip)
        .w(size)
        .h(size)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .fill(bg)
        .hov(hov)
        .press(press)
        .shadow(2.0, 10.0, th::rgba(0x000000, if dark { 0.28 } else { 0.08 }))
        .on_press(|m: &mut MiniState| {
            m.playing = !m.playing;
            m.send(State::toggle_pause);
        })
        .child(glass_rim_overlay(r, dark))
        .child(kit::play_pause_morph(if m.playing { 1.0 } else { 0.0 }, glyph, fg))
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
        .continuous_corners()
        .fill(veil_c(m, 0.08))
        .shadow(3.0, 12.0, th::rgba(0x000000, if m.light { 0.10 } else { 0.34 }))
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov_group()
        .on_press(|m: &mut MiniState| m.send(State::expand_mini_player));
    if let Some(px) = &m.cover {
        box_el = box_el.child(el().w_full().h_full().radius(radius).continuous_corners().pixels_fit(px, SurfaceFit::Fill));
    } else {
        box_el = box_el.child(row().w_full().h_full().center().child(icon(&ni::NOTE, (side * 0.42).clamp(16.0, 42.0)).color(ink3(m))));
    }
    box_el.child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().border(0.5, veil_c(m, 0.16))).child(
        row()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius)
            .continuous_corners()
            .center()
            .fill(th::rgba(0x0c0e14, 0.50))
            .gop(0.0, 1.0)
            .child(icon(&ni::EXPAND, (side * 0.34).clamp(14.0, 18.0)).color(th::rgb(0xffffff))),
    )
}

pub(super) fn mini_seek_bar(m: &MiniState, w: f32, show_times: bool, dark_art: bool) -> El {
    let frac = if m.dur_ms > 0 { (m.pos_ms as f32 / m.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let fill_w = if frac > 0.002 { (w * frac).max(3.5) } else { 0.0 };
    let thumb_x = (w * frac - 5.0).clamp(0.0, (w - 10.0).max(0.0));
    let track_bg = if dark_art { th::rgba(0xffffff, 0.18) } else { veil_c(m, 0.14) };
    let fill_col = if dark_art { th::rgba(0xffffff, 0.94) } else { ink1(m).alpha(0.90) };
    let thumb_col = if dark_art { th::rgb(0xffffff) } else { ink1(m) };
    let time_col = if dark_art { th::rgba(0xffffff, 0.62) } else { ink3(m) };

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
        .child(el().absolute(0.0, 5.25).w(w).h(3.5).radius(1.75).fill(track_bg))
        .child(el().absolute(0.0, 5.25).w(fill_w).h(3.5).radius(1.75).fill(fill_col))
        .child(el().absolute(thumb_x, 2.0).w(10.0).h(10.0).radius(5.0).fill(thumb_col).shadow(1.5, 4.0, th::rgba(0x000000, 0.32)).gop(0.0, 1.0));
    if !show_times {
        return track;
    }
    let cur_str = fmt_time(m.pos_ms);
    let rem_str = format!("-{}", fmt_time(m.dur_ms.saturating_sub(m.pos_ms)));
    col().w(w).gap(1.5).child(track).child(row().w(w).justify_between().items_center().child(label(cur_str, MINI_TIME, time_col)).child(label(rem_str, MINI_TIME, time_col)))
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
    let mute_btn = mini_ibtn(m, "mini-mute", ic, 14.5, 24.0, ink2(m), S::Mute.get(m.lang)).on_press(|m: &mut MiniState| {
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
        .child(el().absolute(0.0, 7.5).w(w).h(3.0).radius(1.5).fill(veil_c(m, 0.14)))
        .child(el().absolute(0.0, 7.5).w(fill_w).h(3.0).radius(1.5).fill(ink2(m)))
        .child(el().absolute(thumb_x, 5.0).w(8.0).h(8.0).radius(4.0).fill(ink1(m)).gop(0.0, 1.0));
    row().gap(3.0).items_center().child(mute_btn).child(bar)
}

pub(super) fn chrome_pill(m: &MiniState, over_art: bool) -> El {
    let lang = m.lang;
    let dark = over_art || !m.light;
    let (pill_bg, ic_idle, hov_col) = if over_art {
        (th::rgba(0x0c0e14, 0.66), th::rgba(0xffffff, 0.86), th::rgba(0xffffff, 0.16))
    } else if m.light {
        (th::rgba(0xffffff, 0.82), th::rgba(0x141418, 0.68), th::rgba(0x000000, 0.08))
    } else {
        (th::rgba(0x16171d, 0.78), th::rgba(0xffffff, 0.76), th::rgba(0xffffff, 0.12))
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
        .continuous_corners()
        .items_center()
        .fill(pill_bg)
        .no_window_drag()
        .gop(0.0, 1.0)
        .child(glass_rim_overlay(13.0, dark))
        .child(pin)
        .child(style_btn)
        .child(expand)
        .child(close)
}
