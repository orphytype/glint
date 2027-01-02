use rune::{Color, Cursor, El, Icon, Shape, TextStyle, Transition, canvas, el, icon, row, text};

use super::{GlowPress as _, Hover as _, label};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::theme::{self as th, veil};
use crate::ui::icons;

const BTN_H: f32 = 40.0;
pub const MENU_ROW: f32 = 40.0;

pub fn btn_h() -> f32 {
    crate::ui::design::btn_h()
}

pub fn menu_row_h() -> f32 {
    if super::is_mobile() { 48.0 } else { MENU_ROW }
}

const MENU_GLYPH: f32 = 17.5;
const TAB_SPRING: rune::Spring = rune::Spring::new(0.26, 0.08);
const TAB_PILL_H: f32 = 34.0;

pub fn ctl_radius(h: f32) -> f32 {
    crate::ui::design::pill_r(h)
}

pub fn ibtn(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, color: Color, name: &str) -> El {
    ibtn_with(key, ic, glyph, size, color, name, false)
}

pub fn ibtn_gop(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, color: Color, name: &str) -> El {
    ibtn_with(key, ic, glyph, size, color, name, true)
}

fn ibtn_with(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, color: Color, name: &str, hover_only: bool) -> El {
    let key: String = key.into();
    let mut g = icon(ic, glyph).color(color);
    let r = ctl_radius(size);
    let mut b = row().key(key).role("button").label(name).help(name).w(size).h(size).radius(r).center().cursor(Cursor::Pointer).glow_press(r);
    if hover_only {
        g = g.gop(0.0, 1.0);
        b = b.child(el().key("hov").absolute(0.0, 0.0).w_full().h_full().radius(r).hov(th::glass_hover()));
    } else {
        b = b.hov(th::glass_hover());
    }
    b.child(g)
}

pub(super) fn quiet_halo(size: f32) -> El {
    el().absolute(0.0, 0.0).w(size).h(size).radius(size * 0.5).fill(th::glass_hover()).gop(0.0, 1.0)
}

pub fn quiet_btn(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, color: Color, name: &str) -> El {
    let key: String = key.into();
    row()
        .key(key)
        .role("button")
        .label(name)
        .help(name)
        .w(size)
        .h(size)
        .radius(size * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .glow_press(size * 0.5)
        .child(quiet_halo(size))
        .child(icon(ic, glyph).color(color).gcol(th::text()))
}

pub fn quiet_toggle(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, on: bool, name: &str) -> El {
    quiet_btn(key, ic, glyph, size, if on { th::text() } else { th::text3() }, name).checked(on)
}

pub fn quiet_off(key: impl Into<String>, ic: &'static Icon, glyph: f32, size: f32, name: &str) -> El {
    let key: String = key.into();
    row().key(key).role("button").label(name).help(name).disabled(true).w(size).h(size).center().child(icon(ic, glyph).color(th::text().alpha(0.26)))
}

pub fn skip_btn(s: &State, forward: bool, key: &str, ic: &'static Icon, glyph: f32, size: f32, color: Color) -> El {
    let name = if forward { S::Next } else { S::Previous }.get(s.lang);
    let on = if forward { s.can_next() } else { s.can_prev() };
    if !on {
        return quiet_off(key.to_owned(), ic, glyph, size, name);
    }
    quiet_btn(key.to_owned(), ic, glyph, size, color, name).on_press(move |s: &mut State| if forward { s.next() } else { s.prev() })
}

pub fn swap_glyph(key: String, g: El, box_size: f32, _glyph_size: f32, pops: bool) -> El {
    let pop = rune::SpringPair::new(rune::Spring::new(0.28, 0.25), rune::Spring::new(0.10, 0.0));
    let trans = if pops {
        Transition::asymmetric(Transition::scale(0.72).allow_small_scale().combined(Transition::opacity()), Transition::opacity()).springs(pop)
    } else {
        Transition::none()
    };
    row().key(key).absolute(0.0, 0.0).w(box_size).h(box_size).center().transition(trans).child(g)
}

/// Optically centers single-line Onest text inside buttons, pills, tabs, and selects.
/// Onest reserves extra descender room below the baseline, so geometric vertical centering
/// places cap-height ~1px above adjacent icons and pill borders.
pub fn btn_text(s: impl Into<String>, style: TextStyle, color: Color) -> El {
    let s: String = s.into();
    text(s).font(style).color(color).offset(0.0, 1.0)
}

fn rounded_morph_half(pts: [[f32; 2]; 4], radii: [f32; 4], tip_blend: f32) -> Vec<[f32; 2]> {
    const SEG: usize = 10;
    let mut out = Vec::with_capacity(4 * (SEG + 1));
    let quad_arc = |out: &mut Vec<[f32; 2]>, p0: [f32; 2], ctrl: [f32; 2], p2: [f32; 2]| {
        for s in 0..=SEG {
            let t = s as f32 / SEG as f32;
            let u = 1.0 - t;
            out.push([u * u * p0[0] + 2.0 * u * t * ctrl[0] + t * t * p2[0], u * u * p0[1] + 2.0 * u * t * ctrl[1] + t * t * p2[1]]);
        }
    };
    for i in 0..4 {
        // When morphing the right half of the Play triangle, fuse corners 1 and 2 into a
        // single continuous rounded nose arc as the right edge collapses toward the apex.
        if tip_blend > 0.001 && i == 1 {
            let tl = pts[0];
            let tr = pts[1];
            let br = pts[2];
            let bl = pts[3];
            let (dx_t, dy_t) = (tl[0] - tr[0], tl[1] - tr[1]);
            let (dx_b, dy_b) = (bl[0] - br[0], bl[1] - br[1]);
            let len_t = dx_t.hypot(dy_t).max(0.0001);
            let len_b = dx_b.hypot(dy_b).max(0.0001);
            let edge_v = (br[1] - tr[1]).abs();
            let r_tip = radii[1].min(len_t * 0.45).min(len_b * 0.45);
            if edge_v < r_tip * 1.9 {
                let p0 = [tr[0] + dx_t / len_t * r_tip, tr[1] + dy_t / len_t * r_tip];
                let p2 = [br[0] + dx_b / len_b * r_tip, br[1] + dy_b / len_b * r_tip];
                let ctrl = [(tr[0] + br[0]) * 0.5 + tip_blend * 0.35, (tr[1] + br[1]) * 0.5];
                quad_arc(&mut out, p0, ctrl, p2);
                continue;
            }
        }
        if tip_blend > 0.001 && i == 2 {
            let tl = pts[0];
            let tr = pts[1];
            let br = pts[2];
            let bl = pts[3];
            let len_t = (tl[0] - tr[0]).hypot(tl[1] - tr[1]).max(0.0001);
            let len_b = (bl[0] - br[0]).hypot(bl[1] - br[1]).max(0.0001);
            let edge_v = (br[1] - tr[1]).abs();
            let r_tip = radii[1].min(len_t * 0.45).min(len_b * 0.45);
            if edge_v < r_tip * 1.9 {
                continue;
            }
        }
        let prev = pts[(i + 3) % 4];
        let curr = pts[i];
        let next = pts[(i + 1) % 4];
        let (dx1, dy1) = (prev[0] - curr[0], prev[1] - curr[1]);
        let (dx2, dy2) = (next[0] - curr[0], next[1] - curr[1]);
        let len1 = dx1.hypot(dy1).max(0.0001);
        let len2 = dx2.hypot(dy2).max(0.0001);
        let r = radii[i].min(len1 * 0.49).min(len2 * 0.49);
        if r <= 0.02 {
            out.push(curr);
            continue;
        }
        let p0 = [curr[0] + dx1 / len1 * r, curr[1] + dy1 / len1 * r];
        let p2 = [curr[0] + dx2 / len2 * r, curr[1] + dy2 / len2 * r];
        quad_arc(&mut out, p0, curr, p2);
    }
    out
}

/// Morphs seamlessly between a modern plump rounded Play triangle (`p = 0`) and two sleek
/// pill-rounded Pause bars (`p = 1`) in a 24x24 viewBox with zero endpoint snap or seam crack.
pub fn play_pause_morph(p: f32, size: f32, color: Color) -> El {
    let p = p.clamp(0.0, 1.0);
    // Subtle S-curve shaping keeps the mid-split fluid while preserving spring responsiveness.
    let e = p * p * (3.0 - 2.0 * p);
    let lerp = |a: f32, b: f32| a + (b - a) * e;
    let lerp4 = |a: [[f32; 2]; 4], b: [[f32; 2]; 4]| -> [[f32; 2]; 4] {
        [
            [lerp(a[0][0], b[0][0]), lerp(a[0][1], b[0][1])],
            [lerp(a[1][0], b[1][0]), lerp(a[1][1], b[1][1])],
            [lerp(a[2][0], b[2][0]), lerp(a[2][1], b[2][1])],
            [lerp(a[3][0], b[3][0]), lerp(a[3][1], b[3][1])],
        ]
    };

    // Exact collinear Play triangle (apex = 19.8,12.0; base x = 7.4, y = 4.9..19.1) with 0.55u
    // interior overlap at p = 0 so anti-aliasing never shows a hairline crack.
    let left_play = [[7.4, 4.9], [14.1, 8.73], [14.1, 15.27], [7.4, 19.1]];
    let right_play = [[13.55, 8.42], [19.65, 11.91], [19.65, 12.09], [13.55, 15.58]];

    // Two sleek symmetrical pill-rounded Pause bars (3.6 x 13.6, rx = 1.8, 3.4u gap).
    let left_pause = [[6.7, 5.2], [10.3, 5.2], [10.3, 18.8], [6.7, 18.8]];
    let right_pause = [[13.7, 5.2], [17.3, 5.2], [17.3, 18.8], [13.7, 18.8]];

    // Inner seam corners stay sharp while joined, then round out smoothly once the split opens.
    let seam_r = ((e - 0.14) / 0.86).clamp(0.0, 1.0) * 1.8;
    let left_r = [lerp(2.2, 1.8), seam_r, seam_r, lerp(2.2, 1.8)];
    let right_r = [seam_r, lerp(2.35, 1.8), lerp(2.35, 1.8), seam_r];
    let tip_blend = (1.0 - e * 2.4).clamp(0.0, 1.0);

    let left_pts = rounded_morph_half(lerp4(left_play, left_pause), left_r, 0.0);
    let right_pts = rounded_morph_half(lerp4(right_play, right_pause), right_r, tip_blend);
    canvas(Shape::new().fill(left_pts, color).fill(right_pts, color).view_box(24.0, 24.0)).w(size).h(size).transition(Transition::none())
}

/// Morphs smoothly between the Play/Pause icon (`load_t = 0`) and the loading spinner (`load_t = 1`).
pub fn play_load_morph(play_t: f32, load_t: f32, size: f32, color: Color) -> El {
    let load_t = load_t.clamp(0.0, 1.0);
    let side = ((size * 0.82).round() * 0.5).round().max(6.0) * 2.0;
    if load_t <= 0.005 {
        return play_pause_morph(play_t, size, color);
    }
    if load_t >= 0.995 {
        return super::spin(icon(&icons::SPINNER, side).color(color));
    }
    let play_alpha = (1.0 - load_t * 1.35).clamp(0.0, 1.0);
    let play_size = (size * (1.0 - 0.36 * load_t)).max(4.0);
    let spin_alpha = ((load_t - 0.14) / 0.86).clamp(0.0, 1.0);
    let spin_size = (side * (0.62 + 0.38 * load_t)).max(4.0);
    let mut stack = el().w(size).h(size).transition(Transition::none());
    if play_alpha > 0.01 {
        stack = stack.child(row().absolute(0.0, 0.0).w(size).h(size).center().transition(Transition::none()).child(play_pause_morph(
            play_t,
            play_size,
            color.alpha(color.a * play_alpha),
        )));
    }
    if spin_alpha > 0.01 {
        stack = stack.child(
            row()
                .absolute(0.0, 0.0)
                .w(size)
                .h(size)
                .center()
                .transition(Transition::none())
                .child(super::spin(icon(&icons::SPINNER, spin_size).color(color.alpha(color.a * spin_alpha)))),
        );
    }
    stack
}

pub fn np_play_btn_quiet(s: &State, size: f32, glyph: f32) -> El {
    play_btn_with(s, size, glyph, "np-play", true, false)
}

pub fn bar_play_btn(s: &State, size: f32, glyph: f32) -> El {
    let r = size * 0.5;
    let g = row().key(format!("play-{}-morph", size as u32)).absolute(0.0, 0.0).w(size).h(size).center().transition(Transition::none()).child(play_load_morph(
        s.play_morph.t,
        s.load_morph.t,
        glyph,
        th::text(),
    ));
    let label_str = if s.player.playing { S::Pause.get(s.lang) } else { S::Play.get(s.lang) };
    let mut b = row().key(format!("play-{}", size as u32)).role("button").label(label_str).help(label_str).w(size).h(size).radius(r).center().cursor(Cursor::Pointer);
    if th::light() {
        b = b.shadow(2.0, 8.0, th::rgba(0x111118, 0.08));
    }
    b.child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::FrostedActive, r, 0.25, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .on_press(|s: &mut State| s.toggle_pause())
        .child(g)
}

/// Unified compact circular Liquid Glass v2 Play/Pause button used consistently
/// across all page headers, cards, top results, and download bars.
pub fn play_circle_btn(key: impl Into<String>, playing: bool, size: f32, frosted: bool, label: &str) -> El {
    let key: String = key.into();
    let r = size * 0.5;
    let glyph = (size * 0.44).round();
    let kind = if frosted { crate::fx::SurfaceGlass::FrostedActive } else { crate::fx::SurfaceGlass::ControlActive };
    let ic = if playing { &icons::PAUSE } else { &icons::PLAY };
    let mut b = row().key(key).role("button").label(label).help(label).w(size).h(size).radius(r).center().cursor(Cursor::Pointer);
    if th::light() {
        b = b.shadow(2.0, 8.0, th::rgba(0x111118, 0.08));
    }
    b.child(crate::ui::design::surface_glass_layer(kind, r, 0.22, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .child(icon(ic, glyph).color(th::text()))
}

fn play_btn_with(s: &State, size: f32, glyph: f32, key: &str, quiet: bool, obsidian: bool) -> El {
    let g = row().key(format!("{key}-{}-morph", size as u32)).absolute(0.0, 0.0).w(size).h(size).center().transition(Transition::none()).child(play_load_morph(
        s.play_morph.t,
        s.load_morph.t,
        glyph,
        th::text(),
    ));
    let label_str = if s.player.playing { S::Pause.get(s.lang) } else { S::Play.get(s.lang) };
    let b = row().key(format!("{key}-{}", size as u32)).role("button").label(label_str).help(label_str).w(size).h(size).radius(size * 0.5).center().cursor(Cursor::Pointer);
    let b = if obsidian {
        let fill = if th::light() { th::rgba(0x14151a, 0.10) } else { th::rgba(0xffffff, 0.15) };
        let hov = if th::light() { th::rgba(0x14151a, 0.17) } else { th::rgba(0xffffff, 0.24) };
        b.fill(fill).hov(hov)
    } else if quiet {
        b.hov_group().child(quiet_halo(size))
    } else {
        b.hov(th::glass_hover())
    };
    b.on_press(|s: &mut State| s.toggle_pause()).child(g).glow_press(size * 0.5)
}

pub fn field_surface(base: El) -> El {
    let r = 12.0;
    base.radius(r)
        .continuous_corners()
        .hov_group()
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.16, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hov(th::glass_hover()))
}

pub fn search_field(key: impl Into<String>, h: f32, input: El, clear: Option<El>) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = if mobile { h.max(42.0) } else { h };
    let big = h > BTN_H + 2.0;
    let r = if mobile { 15.0 } else { (h * 0.36).clamp(11.0, 14.0).round() };
    let light = th::light();
    let sheen = el()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(r)
        .continuous_corners()
        .linear_gradient(
            std::f32::consts::PI,
            [(0.0, th::rgba(0xffffff, if light { 0.42 } else { 0.075 })), (0.42, Color::TRANSPARENT), (1.0, th::rgba(0xffffff, if light { 0.08 } else { 0.03 }))],
        )
        .transition(Transition::none());
    row()
        .key(key)
        .h(h)
        .pl(if big { 14.0 } else { 12.0 })
        .pr(6.0)
        .gap(9.0)
        .radius(r)
        .continuous_corners()
        .hov_group()
        .items_center()
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.22, false))
        .child(sheen)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hov(th::glass_hover()))
        .child(
            icon(
                &icons::SEARCH,
                if mobile {
                    18.0
                } else if big {
                    16.5
                } else {
                    15.5
                },
            )
            .color(th::text2())
            .gcol(th::text()),
        )
        .child(row().grow(1.0).min_w(0.0).h_full().items_center().clip_rounded(0.0).child(input))
        .children(clear)
}

pub fn search_clear(key: impl Into<String>, lang: Lang) -> El {
    ibtn(key, &icons::CLOSE, 14.0, 28.0, th::text2(), S::ClearSearch.get(lang))
}

pub fn field_icon_btn(key: impl Into<String>, ic: &'static Icon, name: &str) -> El {
    let key: String = key.into();
    let h = btn_h();
    let r = h * 0.5;
    let glyph = if super::is_mobile() { 19.0 } else { 17.0 };
    let mut b = row().key(key).role("button").label(name).help(name).w(h).h(h).radius(r).center().cursor(Cursor::Pointer).hov_group();
    if th::light() {
        b = b.shadow(2.0, 7.0, th::rgba(0x111118, 0.06));
    }
    b.child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.0, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .child(icon(ic, glyph).color(th::text2()).gcol(th::text()))
}

fn surface_pill_kind(base: El, w: f32, h: f32, kind: crate::fx::SurfaceGlass, boost: f32) -> El {
    let radius = if (w - h).abs() < 1.5 { h * 0.5 } else { crate::ui::design::squircle_r(h) };
    let mut b = base.w(w).h(h).radius(radius).continuous_corners().cursor(Cursor::Pointer).hov_group();
    if th::light() {
        b = b.shadow(2.0, 8.0, th::rgba(0x111118, 0.06));
    }
    b.child(crate::ui::design::surface_glass_layer(kind, radius, boost, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(radius)
}

fn surface_pill(base: El, w: f32, h: f32) -> El {
    surface_pill_kind(base, w, h, crate::fx::SurfaceGlass::Control, 0.0)
}

pub fn bone_fill() -> Color {
    veil(0.065)
}

pub fn skeleton_transition() -> Transition {
    Transition::opacity().springs(rune::SpringPair::new(rune::Spring::new(0.16, 0.0), rune::Spring::new(0.18, 0.0)))
}

pub fn bone_surface_phase(e: El, phase: f64) -> El {
    let stops = if th::light() { [(0.0, veil(0.052)), (0.5, veil(0.095)), (1.0, veil(0.044))] } else { [(0.0, veil(0.055)), (0.5, veil(0.105)), (1.0, veil(0.048))] };
    e.continuous_corners().linear_gradient(2.25, stops).looping(rune::LoopSpec::opacity(1.45, phase, 0.42, 1.0))
}

pub fn bone_surface(e: El) -> El {
    bone_surface_phase(e, 0.0)
}

pub fn bone_box(w: f32, h: f32, r: f32) -> El {
    bone_surface_phase(el().w(w).h(h).radius(r), 0.0)
}

pub fn bone_box_phase(w: f32, h: f32, r: f32, phase: f64) -> El {
    bone_surface_phase(el().w(w).h(h).radius(r), phase)
}

pub fn bone_hero_fade(w: f32, h: f32) -> El {
    el().absolute(0.0, 0.0).w(w).h(h).linear_gradient(std::f32::consts::PI, [(0.0, veil(0.060)), (0.36, veil(0.044)), (0.68, veil(0.018)), (0.88, veil(0.004)), (1.0, veil(0.0))])
}

pub fn text_bone(key: impl Into<String>, line: f32, ink: f32, w: f32) -> El {
    let key: String = key.into();
    row().key(key).w_full().max_w(w).h(line).items_center().transition(skeleton_transition()).child(bone_surface(el().grow(1.0).h(ink).radius(ink * 0.5)))
}

fn modal_pill(key: impl Into<String>, name: &str, bg: Option<Color>, hov: Color, press: Color, ink: Color, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = if mobile { 46.0 } else { 40.0 };
    let r = if mobile { 14.0 } else { 12.0 };
    let st = TextStyle::new(if mobile { 15.0 } else { 13.5 }, 600.0).family(th::SANS).lh(18.0);
    let mut b = row().key(key).role("button").label(name).grow(1.0).min_w(0.0).h(h).px(16.0).gap(7.0).radius(r).continuous_corners().center().cursor(Cursor::Pointer);
    if mobile {
        b = b.w_full();
    }
    if let Some(fill) = bg {
        b = b.fill(fill).hov(hov).press(press);
    } else {
        if th::light() {
            b = b.shadow(2.0, 8.0, th::rgba(0x111118, 0.06));
        }
        b = b
            .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.0, false))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hov(hov).press(press));
    }
    b = b.glow_press(r);
    if let Some(i) = ic {
        b = b.child(icon(i, 15.5).color(ink));
    }
    b.child(btn_text(name.to_owned(), st, ink).truncate())
}

pub fn btn_modal_cancel(key: impl Into<String>, name: &str) -> El {
    modal_pill(key, name, None, th::glass_hover(), th::glass_press(), th::text(), None)
}

pub fn btn_modal_primary(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    btn_modal_primary_enabled(key, name, ic, true)
}

pub fn btn_modal_primary_enabled(key: impl Into<String>, name: &str, ic: Option<&'static Icon>, enabled: bool) -> El {
    if !enabled {
        let key: String = key.into();
        let mobile = super::is_mobile();
        let h = if mobile { 46.0 } else { 40.0 };
        let r = if mobile { 14.0 } else { 12.0 };
        let st = TextStyle::new(if mobile { 15.0 } else { 13.5 }, 600.0).family(th::SANS).lh(18.0);
        let fill = if th::light() { th::rgba(0x111118, 0.045) } else { th::rgba(0xffffff, 0.042) };
        let border = if th::light() { th::rgba(0x111118, 0.08) } else { th::rgba(0xffffff, 0.08) };
        let mut b = row()
            .key(key)
            .role("button")
            .label(name)
            .disabled(true)
            .grow(1.0)
            .min_w(0.0)
            .h(h)
            .px(16.0)
            .gap(7.0)
            .radius(r)
            .continuous_corners()
            .center()
            .fill(fill)
            .border(0.5, border);
        if mobile {
            b = b.w_full();
        }
        if let Some(i) = ic {
            b = b.child(icon(i, 15.5).color(th::text3()));
        }
        return b.child(btn_text(name.to_owned(), st, th::text3()).truncate());
    }
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = if mobile { 46.0 } else { 40.0 };
    let r = if mobile { 14.0 } else { 12.0 };
    let st = TextStyle::new(if mobile { 15.0 } else { 13.5 }, 650.0).family(th::SANS).lh(18.0);
    let mut b = row().key(key).role("button").label(name).grow(1.0).min_w(0.0).h(h).px(16.0).gap(7.0).radius(r).continuous_corners().center().cursor(Cursor::Pointer);
    if mobile {
        b = b.w_full();
    }
    if th::light() {
        b = b.shadow(2.0, 9.0, th::rgba(0x111118, 0.09));
    }
    b = b
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::ControlActive, r, 0.30, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r);
    if let Some(i) = ic {
        b = b.child(icon(i, 15.5).color(th::text()));
    }
    b.child(btn_text(name.to_owned(), st, th::text()).truncate())
}

pub fn btn_modal_danger(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let bg = th::rgb(0xe5484d);
    let hov = th::rgb(0xee595e);
    let press = th::rgb(0xcf383d);
    modal_pill(key, name, Some(bg), hov, press, th::rgb(0xffffff), ic)
}

pub fn btn_small(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    let pad = if crate::ui::design::is_touch() { 15.0 } else { 13.0 };
    let tw = super::measure_w(name, st).ceil();
    let w = if ic.is_some() { (pad - 3.0) + 15.0 + 7.0 + tw + pad } else { pad + tw + pad };
    let mut r = surface_pill(row().key(key).role("button").label(name).gap(7.0).center(), w + 2.0, h);
    r = if ic.is_some() { r.pl(pad - 3.0).pr(pad) } else { r.px(pad) };
    if let Some(i) = ic {
        r = r.child(icon(i, 15.0).color(th::text2()).gcol(th::text()));
    }
    r.child(btn_text(name.to_owned(), st, th::text()))
}

pub fn btn_small_primary(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    let pad = if crate::ui::design::is_touch() { 15.0 } else { 13.0 };
    let tw = super::measure_w(name, st).ceil();
    let w = if ic.is_some() { (pad - 3.0) + 15.0 + 7.0 + tw + pad } else { pad + tw + pad };
    let mut r = surface_pill_kind(row().key(key).role("button").label(name).gap(7.0).center(), w + 2.0, h, crate::fx::SurfaceGlass::ControlActive, 0.30);
    r = if ic.is_some() { r.pl(pad - 3.0).pr(pad) } else { r.px(pad) };
    if let Some(i) = ic {
        r = r.child(icon(i, 15.0).color(th::text()));
    }
    r.child(btn_text(name.to_owned(), st, th::text()))
}

pub fn btn_select(key: impl Into<String>, current: &str, w: f32, open: bool) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    let kind = if open { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
    surface_pill_kind(row().key(key).role("button").label(current).pl(12.0).pr(9.0).gap(8.0).items_center(), w, h, kind, if open { 0.28 } else { 0.0 })
        .child(btn_text(current.to_owned(), st, th::text()).truncate().grow(1.0).min_w(0.0))
        .child(super::chevron(14.5, open, th::text3()).gcol(th::text2()).motion(th::FLIGHT))
}

pub fn sort_button_sm(key: &str, s: &State, now: Option<&str>, open: bool) -> El {
    const H: f32 = 32.0;
    const GLYPH: f32 = 15.0;
    const GAP: f32 = 6.0;
    const PAD: f32 = 12.0;
    let name = S::SortBy.get(s.lang);
    let w = match now {
        None => H,
        Some(n) => (PAD - 2.0) + GLYPH + GAP + super::measure_w(n, th::SMALL).ceil() + PAD,
    };
    let kind = if open { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
    let mut b = surface_pill_kind(row().key(key.to_owned()).role("button").label(name).help(name).checked(open).gap(GAP).center(), w, H, kind, if open { 0.28 } else { 0.0 })
        .child(icon(&icons::SORT, GLYPH).color(if now.is_some() || open { th::text() } else { th::text2() }).gcol(th::text()));
    if let Some(n) = now {
        b = b.child(btn_text(n.to_owned(), th::SMALL, th::text2()).gcol(th::text()));
    }
    b
}

pub fn sort_button(key: &str, s: &State, now: Option<&str>, open: bool) -> El {
    let name = S::SortBy.get(s.lang);
    let h = btn_h();
    let glyph = if crate::ui::design::is_touch() { 17.5 } else { SORT_GLYPH };
    let kind = if open { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
    let mut b = surface_pill_kind(
        row().key(key.to_owned()).role("button").label(name).help(name).checked(open).gap(SORT_GAP).center(),
        sort_button_w(now),
        h,
        kind,
        if open { 0.28 } else { 0.0 },
    )
    .child(icon(&icons::SORT, glyph).color(if now.is_some() || open { th::text() } else { th::text2() }).gcol(th::text()));
    if let Some(n) = now {
        b = b.child(btn_text(n.to_owned(), crate::ui::design::btn_sm_text(), th::text2()).gcol(th::text()));
    }
    b
}

const SORT_GLYPH: f32 = 16.5;
const SORT_GAP: f32 = 6.0;
const SORT_PAD: f32 = 13.0;

pub fn sort_button_w(now: Option<&str>) -> f32 {
    let h = btn_h();
    match now {
        None => h,
        Some(n) => (SORT_PAD - 2.0) + SORT_GLYPH + SORT_GAP + super::measure_w(n, crate::ui::design::btn_sm_text()).ceil() + SORT_PAD,
    }
}

pub fn more_link(key: impl Into<String>, name: &str) -> El {
    let key: String = key.into();
    let r = 16.0;
    let mut b = row().key(key).role("link").label(name).h(32.0).pl(13.0).pr(9.0).gap(4.0).radius(r).continuous_corners().items_center().cursor(Cursor::Pointer).hov_group();
    if th::light() {
        b = b.shadow(2.0, 7.0, th::rgba(0x111118, 0.05));
    }
    b.child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.0, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .child(btn_text(name.to_owned(), th::SMALL, th::text2()).gcol(th::text()))
        .child(icon(&icons::CHEVRON_RIGHT, 13.5).color(th::text3()).gcol(th::text2()))
}

pub fn tab_body(key: impl Into<String>, body: El) -> El {
    let key: String = key.into();
    el().key(key).w_full().transition(Transition::none()).child(body)
}

pub fn tab_pill_w(name: &str, count: Option<usize>) -> f32 {
    let mobile = super::is_mobile();
    let pad = if mobile { 18.0 } else { 24.0 };
    let style = if mobile { TextStyle::new(13.0, 520.0).family(th::SANS).lh(17.0) } else { th::BODY_M };
    let mut w = pad + super::measure_w(name, style).ceil();
    if let Some(n) = count {
        w += 5.0 + super::measure_w(&n.to_string(), th::SMALL).ceil();
    }
    w
}

pub fn tab_pill_with_w(key: impl Into<String>, name: &str, count: Option<usize>, on: bool, width: f32) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let ink = if on { th::text() } else { th::text2() };
    let style = if mobile { TextStyle::new(13.0, 540.0).family(th::SANS).lh(17.0) } else { th::BODY_M };
    let r = TAB_PILL_H * 0.5;
    let mut r_el = row()
        .key(key)
        .role("tab")
        .label(name)
        .checked(on)
        .w(width)
        .h(TAB_PILL_H)
        .px(if mobile { 9.0 } else { 12.0 })
        .gap(5.0)
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .hov(veil(if on { 0.0 } else { 0.05 }))
        .glow_press(r)
        .transition(Transition::none())
        .child(btn_text(name.to_owned(), style, ink));
    if let Some(n) = count {
        r_el = r_el.child(btn_text(n.to_string(), th::SMALL, ink.alpha(0.55)));
    }
    r_el
}

pub fn tab_strip(key: impl Into<String>, tabs: Vec<(El, f32)>, at: usize) -> El {
    let key: String = key.into();
    let track = tab_track(key.clone(), tabs, at);
    super::wheel_to_page(row().key(format!("{key}-strip")).w_full().min_w(0.0).scroll_x().scroll_edge_fade(22.0).child(track))
}

pub fn tab_track(key: impl Into<String>, tabs: Vec<(El, f32)>, at: usize) -> El {
    let key: String = key.into();
    let at = at.min(tabs.len().saturating_sub(1));
    let x = 3.0 + tabs[..at].iter().map(|(_, w)| w + 2.0).sum::<f32>();
    let pw = tabs.get(at).map_or(0.0, |(_, w)| *w);
    let total = 6.0 + tabs.iter().map(|(_, w)| *w).sum::<f32>() + 2.0 * tabs.len().saturating_sub(1) as f32;
    let track_h = TAB_PILL_H + 6.0;
    let inner_r = TAB_PILL_H * 0.5;
    let outer_r = track_h * 0.5;
    let track_fill = if th::light() { th::rgba(0x111118, 0.075) } else { th::rgba(0xffffff, 0.048) };
    let plate = el()
        .key(format!("{key}-plate"))
        .absolute(x, 3.0)
        .w(pw)
        .h(TAB_PILL_H)
        .radius(inner_r)
        .continuous_corners()
        .motion(TAB_SPRING)
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::ControlActive, inner_r, 0.10, false));
    let items = row().absolute(0.0, 0.0).h(track_h).px(3.0).gap(2.0).items_center().transition(Transition::none()).children(tabs.into_iter().map(|(e, _)| e));
    el().key(key).w(total).h(track_h).radius(outer_r).continuous_corners().fill(track_fill).transition(Transition::none()).child(plate).child(items)
}

pub fn segmented_glass(key: impl Into<String>, names: &[&str], current: usize, pick: impl Fn(&mut State, usize) + Clone + 'static) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let at = current.min(names.len().saturating_sub(1));
    let tabs: Vec<(El, f32)> = names
        .iter()
        .enumerate()
        .map(|(idx, &name)| {
            let tw = tab_pill_w(name, None);
            let pick = pick.clone();
            let pill = tab_pill_with_w(format!("{key}-i{idx}"), name, None, idx == at, tw).on_press(move |s: &mut State| {
                glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Select);
                pick(s, idx);
            });
            (pill, tw)
        })
        .collect();
    let track = tab_track(key.clone(), tabs, at);
    if mobile && names.len() >= 4 {
        return super::wheel_to_page(row().key(format!("{key}-scroll")).w_full().min_w(0.0).scroll_x().scroll_edge_fade(18.0).child(track));
    }
    track
}

pub fn menu_row(key: impl Into<String>, ic: &'static Icon, text: &str, on: bool) -> El {
    menu_row_trailing(key, ic, text, on, None)
}

pub fn menu_row_trailing(key: impl Into<String>, ic: &'static Icon, text: &str, on: bool, trailing: Option<(&'static Icon, f32, Color)>) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = menu_row_h();
    let r = crate::ui::design::row_r();
    let glyph = if mobile { 20.0 } else { MENU_GLYPH };
    let style = if mobile { TextStyle::new(15.5, 480.0).family(th::SANS).lh(21.0) } else { th::BODY };
    if !mobile {
        let trail_w = trailing.map_or(0.0, |(_, sz, _)| 10.0 + sz);
        super::note_menu_w(14.0 + 22.0 + MENU_GLYPH + 10.0 + super::measure_w(text, th::BODY).ceil() + trail_w + 18.0);
    }
    let mut lbl = label(text.to_owned(), style, th::text()).truncate().min_w(0.0);
    if trailing.is_some() {
        lbl = lbl.grow(1.0);
    }
    row()
        .key(key)
        .role("button")
        .label(text)
        .w_full()
        .h(h)
        .px(if mobile { 15.0 } else { 11.0 })
        .gap(if mobile { 14.0 } else { 10.0 })
        .items_center()
        .radius(r)
        .continuous_corners()
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .fill(if on { th::glass_hover() } else { Color::TRANSPARENT })
        .hov(th::glass_hover())
        .glow_press(r)
        .child(icon(ic, glyph).color(if on { th::text() } else { th::text2() }))
        .child(lbl)
        .children(trailing.map(|(tr_ic, tr_sz, tr_col)| icon(tr_ic, tr_sz).color(tr_col)))
}
