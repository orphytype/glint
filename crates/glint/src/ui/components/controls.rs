use rune::{Color, Cursor, El, Icon, Shape, TextStyle, Transition, canvas, el, icon, row, text};

use super::{GlowPress as _, Hover as _, label};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::theme::{self as th, veil};
use crate::ui::icons;
use crate::ui::np::icons as np_icons;

pub const BTN_H: f32 = 38.0;
pub const FIELD_R: f32 = 19.0;
pub const MENU_ROW: f32 = 36.0;

pub fn btn_h() -> f32 {
    crate::ui::design::btn_h()
}

pub fn menu_row_h() -> f32 {
    if super::is_mobile() { 48.0 } else { MENU_ROW }
}

fn btn_style() -> TextStyle {
    if super::is_mobile() { TextStyle::new(15.5, 560.0).family(th::SANS).lh(21.0) } else { th::BTN }
}
const MENU_GLYPH: f32 = 16.0;
const TAB_SPRING: rune::Spring = rune::Spring::new(0.26, 0.08);
const TAB_PILL_H: f32 = 30.0;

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
    row().key(key).role("button").label(name).help(name).disabled(true).w(size).h(size).center().child(icon(ic, glyph).color(veil(0.16)))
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

fn rounded_quad(pts: [[f32; 2]; 4], radii: [f32; 4]) -> Vec<[f32; 2]> {
    const SEG: usize = 5;
    let mut out = Vec::with_capacity(4 * (SEG + 1));
    for i in 0..4 {
        let prev = pts[(i + 3) % 4];
        let curr = pts[i];
        let next = pts[(i + 1) % 4];
        let (dx1, dy1) = (prev[0] - curr[0], prev[1] - curr[1]);
        let (dx2, dy2) = (next[0] - curr[0], next[1] - curr[1]);
        let len1 = dx1.hypot(dy1).max(0.0001);
        let len2 = dx2.hypot(dy2).max(0.0001);
        let r = radii[i].min(len1 * 0.48).min(len2 * 0.48);
        if r <= 0.02 {
            out.push(curr);
            continue;
        }
        let p0 = [curr[0] + dx1 / len1 * r, curr[1] + dy1 / len1 * r];
        let p2 = [curr[0] + dx2 / len2 * r, curr[1] + dy2 / len2 * r];
        for s in 0..=SEG {
            let t = s as f32 / SEG as f32;
            let u = 1.0 - t;
            out.push([u * u * p0[0] + 2.0 * u * t * curr[0] + t * t * p2[0], u * u * p0[1] + 2.0 * u * t * curr[1] + t * t * p2[1]]);
        }
    }
    out
}

/// Morphs smoothly between the Play triangle (`p = 0`) and two Pause bars (`p = 1`) in a 24x24 viewBox.
pub fn play_pause_morph(p: f32, size: f32, color: Color) -> El {
    let p = p.clamp(0.0, 1.0);
    if p <= 0.004 {
        return icon(&np_icons::PLAY, size).color(color);
    }
    if p >= 0.996 {
        return icon(&np_icons::PAUSE, size).color(color);
    }
    let lerp = |a: f32, b: f32| a + (b - a) * p;
    let lerp4 = |a: [[f32; 2]; 4], b: [[f32; 2]; 4]| -> [[f32; 2]; 4] {
        [
            [lerp(a[0][0], b[0][0]), lerp(a[0][1], b[0][1])],
            [lerp(a[1][0], b[1][0]), lerp(a[1][1], b[1][1])],
            [lerp(a[2][0], b[2][0]), lerp(a[2][1], b[2][1])],
            [lerp(a[3][0], b[3][0]), lerp(a[3][1], b[3][1])],
        ]
    };
    let left_play = [[8.1, 4.7], [14.0, 8.2], [14.0, 15.8], [8.1, 19.3]];
    let left_pause = [[6.7, 5.1], [10.5, 5.1], [10.5, 18.9], [6.7, 18.9]];
    let right_play = [[13.7, 8.0], [19.6, 11.45], [19.6, 12.55], [13.7, 16.0]];
    let right_pause = [[13.5, 5.1], [17.3, 5.1], [17.3, 18.9], [13.5, 18.9]];

    let left_r = [lerp(1.4, 1.9), lerp(0.0, 1.9), lerp(0.0, 1.9), lerp(1.4, 1.9)];
    let right_r = [lerp(0.0, 1.9), lerp(1.1, 1.9), lerp(1.1, 1.9), lerp(0.0, 1.9)];

    let left_pts = rounded_quad(lerp4(left_play, left_pause), left_r);
    let right_pts = rounded_quad(lerp4(right_play, right_pause), right_r);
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
    let ink = th::on_solid();
    let g = row().key(format!("play-{}-morph", size as u32)).absolute(0.0, 0.0).w(size).h(size).center().transition(Transition::none()).child(play_load_morph(
        s.play_morph.t,
        s.load_morph.t,
        glyph,
        ink,
    ));
    let label_str = if s.player.playing { S::Pause.get(s.lang) } else { S::Play.get(s.lang) };
    row()
        .key(format!("play-{}", size as u32))
        .role("button")
        .label(label_str)
        .help(label_str)
        .w(size)
        .h(size)
        .radius(size * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .fill(th::solid())
        .hov(th::solid().alpha(0.88))
        .glow_press_solid(size * 0.5)
        .on_press(|s: &mut State| s.toggle_pause())
        .child(g)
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
    base.radius(FIELD_R).continuous_corners().fill(th::glass_fill()).hov(th::glass_hover())
}

pub fn search_field(key: impl Into<String>, h: f32, input: El, clear: Option<El>) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = if mobile { h.max(44.0) } else { h };
    let big = h > BTN_H;
    let r = ctl_radius(h);
    field_surface(row())
        .key(key)
        .h(h)
        .pl(if big { 15.0 } else { 11.0 })
        .pr(6.0)
        .gap(if big { 10.0 } else { 8.0 })
        .radius(r)
        .clip_rounded(r)
        .items_center()
        .child(
            icon(
                &icons::SEARCH,
                if mobile {
                    19.0
                } else if big {
                    18.0
                } else {
                    16.0
                },
            )
            .color(th::text3()),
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
    let r = ctl_radius(h);
    let glyph = if super::is_mobile() { 20.0 } else { 18.0 };
    field_surface(row()).key(key).role("button").label(name).help(name).w(h).h(h).radius(r).center().cursor(Cursor::Pointer).glow_press(r).child(icon(ic, glyph).color(th::text()))
}

fn surface_pill(base: El, w: f32, h: f32) -> El {
    let radius = ctl_radius(h);
    let b = base.w(w).h(h).radius(radius).continuous_corners().cursor(Cursor::Pointer).hov_group();
    let plate = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(th::glass_fill());
    let lift = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(th::glass_hover()).gop(0.0, 1.0);
    b.child(plate).child(lift).glow_press(radius)
}

pub fn button_width(name: &str, glyph: bool) -> f32 {
    let mobile = super::is_mobile();
    let style = btn_style();
    let tw = super::measure_w(name, style).ceil();
    let ic_w = if mobile { 17.5 } else { 15.0 };
    let (pl, pr) = if mobile { (16.0, 20.0) } else { (12.0, 16.0) };
    (if glyph { pl + ic_w + 8.0 + 1.0 + tw + pr } else { pr + tw + pr }) + 2.0
}

pub fn bone_fill() -> Color {
    veil(0.055)
}

pub fn skeleton_transition() -> Transition {
    Transition::opacity().springs(rune::SpringPair::new(rune::Spring::new(0.18, 0.0), rune::Spring::new(0.22, 0.0)))
}

pub fn bone_surface(e: El) -> El {
    e.continuous_corners().linear_gradient(2.25, [(0.0, veil(0.042)), (0.5, veil(0.072)), (1.0, veil(0.036))])
}

pub fn bone_box(w: f32, h: f32, r: f32) -> El {
    bone_surface(el().w(w).h(h).radius(r))
}

pub fn bone_hero_fade(w: f32, h: f32) -> El {
    el().absolute(0.0, 0.0).w(w).h(h).linear_gradient(std::f32::consts::PI, [(0.0, veil(0.060)), (0.36, veil(0.044)), (0.68, veil(0.018)), (0.88, veil(0.004)), (1.0, veil(0.0))])
}

pub fn text_bone(key: impl Into<String>, line: f32, ink: f32, w: f32) -> El {
    let key: String = key.into();
    row().key(key).w_full().max_w(w).h(line).items_center().transition(skeleton_transition()).child(bone_surface(el().grow(1.0).h(ink).radius(ink * 0.5)))
}

pub fn button_bone(key: impl Into<String>, w: f32) -> El {
    let key: String = key.into();
    bone_box(w, BTN_H, ctl_radius(BTN_H)).key(key).transition(skeleton_transition())
}

fn modal_pill(key: impl Into<String>, name: &str, bg: Color, hov: Color, press: Color, ink: Color, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let mobile = super::is_mobile();
    let h = if mobile { 46.0 } else { 42.0 };
    let r = h * 0.5;
    let st = TextStyle::new(if mobile { 15.0 } else { 14.5 }, 600.0).family(th::SANS).lh(20.0);
    let mut b = row()
        .key(key)
        .role("button")
        .label(name)
        .w_full()
        .min_w(0.0)
        .h(h)
        .px(16.0)
        .gap(8.0)
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(bg)
        .hov(hov)
        .press(press)
        .glow_press(r);
    if let Some(i) = ic {
        b = b.child(icon(i, 16.0).color(ink));
    }
    b.child(text(name.to_owned()).font(st).color(ink).truncate())
}

pub fn btn_modal_cancel(key: impl Into<String>, name: &str) -> El {
    modal_pill(key, name, th::glass_fill(), th::glass_hover(), th::glass_press(), th::text(), None)
}

pub fn btn_modal_primary(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let bg = th::solid();
    let hov = th::solid().alpha(0.88);
    let press = th::solid().alpha(0.76);
    modal_pill(key, name, bg, hov, press, th::on_solid(), ic)
}

pub fn btn_modal_danger(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let bg = th::rgb(0xe5484d);
    let hov = th::rgb(0xee595e);
    let press = th::rgb(0xcf383d);
    modal_pill(key, name, bg, hov, press, th::rgb(0xffffff), ic)
}

pub fn btn_small(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    let pad = if crate::ui::design::is_touch() { 14.0 } else { 12.0 };
    let tw = super::measure_w(name, st).ceil();
    let w = if ic.is_some() { (pad - 2.0) + 15.0 + 7.0 + tw + pad } else { pad + tw + pad };
    let mut r = surface_pill(row().key(key).role("button").label(name).gap(7.0).center(), w + 2.0, h);
    r = if ic.is_some() { r.pl(pad - 2.0).pr(pad) } else { r.px(pad) };
    if let Some(i) = ic {
        r = r.child(icon(i, 15.0).color(th::text()));
    }
    r.child(text(name.to_owned()).font(st).color(th::text()))
}

pub fn btn_small_primary(key: impl Into<String>, name: &str, ic: Option<&'static Icon>) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    let pad = if crate::ui::design::is_touch() { 14.0 } else { 12.0 };
    let tw = super::measure_w(name, st).ceil();
    let w = if ic.is_some() { (pad - 2.0) + 15.0 + 7.0 + tw + pad } else { pad + tw + pad };
    let radius = ctl_radius(h);
    let ink = th::on_solid();
    let bg = th::solid();
    let mut r = row()
        .key(key)
        .role("button")
        .label(name)
        .w(w + 2.0)
        .h(h)
        .gap(7.0)
        .center()
        .radius(radius)
        .continuous_corners()
        .cursor(Cursor::Pointer)
        .fill(bg)
        .hov(bg.alpha(0.88))
        .press(bg.alpha(0.76));
    r = if ic.is_some() { r.pl(pad - 2.0).pr(pad) } else { r.px(pad) };
    if let Some(i) = ic {
        r = r.child(icon(i, 15.0).color(ink));
    }
    r.child(text(name.to_owned()).font(st).color(ink))
}

pub fn btn_select(key: impl Into<String>, current: &str, w: f32, open: bool) -> El {
    let key: String = key.into();
    let h = crate::ui::design::btn_sm_h();
    let st = crate::ui::design::btn_sm_text();
    surface_pill(row().key(key).role("button").label(current).pl(12.0).pr(9.0).gap(8.0).items_center(), w, h)
        .child(text(current.to_owned()).font(st).color(th::text()).truncate().grow(1.0).min_w(0.0))
        .child(super::chevron(15.0, open, th::text3()).gcol(th::text2()).motion(th::FLIGHT))
}

pub fn sort_button_sm(key: &str, s: &State, now: Option<&str>, open: bool) -> El {
    const H: f32 = 32.0;
    const GLYPH: f32 = 15.0;
    const GAP: f32 = 6.0;
    const PAD: f32 = 11.0;
    let name = S::SortBy.get(s.lang);
    let w = match now {
        None => H,
        Some(n) => PAD * 2.0 + GLYPH + GAP + text::measure(n, &[], th::SMALL, None).0.ceil(),
    };
    let r = ctl_radius(H);
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .label(name)
        .help(name)
        .checked(open)
        .w(w)
        .h(H)
        .gap(GAP)
        .radius(r)
        .center()
        .fill(if open { veil(0.13) } else { th::glass_fill() })
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .glow_press(r)
        .hov_group()
        .child(icon(&icons::SORT, GLYPH).color(if now.is_some() || open { th::text() } else { th::text2() }).gcol(th::text()));
    if let Some(n) = now {
        b = b.child(label(n.to_owned(), th::SMALL, th::text2()).gcol(th::text()));
    }
    b
}

pub fn sort_button(key: &str, s: &State, now: Option<&str>, open: bool) -> El {
    let name = S::SortBy.get(s.lang);
    let h = btn_h();
    let glyph = if crate::ui::design::is_touch() { 18.0 } else { SORT_GLYPH };
    let mut b = surface_pill(row().key(key.to_owned()).role("button").label(name).help(name).checked(open).gap(SORT_GAP).center(), sort_button_w(now), h)
        .child(icon(&icons::SORT, glyph).color(if now.is_some() || open { th::text() } else { th::text2() }).gcol(th::text()));
    if open {
        b = b.fill(veil(0.11));
    }
    if let Some(n) = now {
        b = b.child(label(n.to_owned(), crate::ui::design::btn_sm_text(), th::text2()).gcol(th::text()));
    }
    b
}

const SORT_GLYPH: f32 = 17.0;
const SORT_GAP: f32 = 6.0;
const SORT_PAD: f32 = 12.0;

pub fn sort_button_w(now: Option<&str>) -> f32 {
    let h = btn_h();
    match now {
        None => h,
        Some(n) => SORT_PAD * 2.0 + SORT_GLYPH + SORT_GAP + text::measure(n, &[], crate::ui::design::btn_sm_text(), None).0.ceil(),
    }
}

pub fn more_link(key: impl Into<String>, name: &str) -> El {
    let key: String = key.into();
    row()
        .key(key)
        .role("link")
        .label(name)
        .h(32.0)
        .pl(12.0)
        .pr(8.0)
        .gap(3.0)
        .radius(16.0)
        .continuous_corners()
        .items_center()
        .fill(th::glass_fill())
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .press(th::glass_press())
        .glow_press(16.0)
        .hov_group()
        .child(label(name.to_owned(), th::SMALL, th::text2()).gcol(th::text()))
        .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(th::text3()).gcol(th::text2()))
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
    let style = if mobile { TextStyle::new(13.0, 520.0).family(th::SANS).lh(17.0) } else { th::BODY_M };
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
        .center()
        .cursor(Cursor::Pointer)
        .hov(veil(if on { 0.0 } else { 0.055 }))
        .glow_press(r)
        .transition(Transition::none())
        .child(label(name.to_owned(), style, ink));
    if let Some(n) = count {
        r_el = r_el.child(label(n.to_string(), th::SMALL, ink.alpha(0.55)));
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
    let x = 4.0 + tabs[..at].iter().map(|(_, w)| w + 2.0).sum::<f32>();
    let pw = tabs.get(at).map_or(0.0, |(_, w)| *w);
    let total = 8.0 + tabs.iter().map(|(_, w)| *w).sum::<f32>() + 2.0 * tabs.len().saturating_sub(1) as f32;
    let track_h = TAB_PILL_H + 8.0;
    let plate = el()
        .key(format!("{key}-plate"))
        .absolute(x, 4.0)
        .w(pw)
        .h(TAB_PILL_H)
        .radius(TAB_PILL_H * 0.5)
        .fill(if th::light() { th::rgb(0xffffff) } else { th::rgba(0xffffff, 0.14) })
        .motion(TAB_SPRING);
    let items = row().absolute(0.0, 0.0).h(track_h).px(4.0).gap(2.0).items_center().transition(Transition::none()).children(tabs.into_iter().map(|(e, _)| e));
    el().key(key).w(total).h(track_h).radius(track_h * 0.5).fill(th::glass_fill()).transition(Transition::none()).child(plate).child(items)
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
