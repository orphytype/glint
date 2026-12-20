//! The launch screen. Over a dark window the mark fades in, then moves left while the word comes
//! out from under it, ending on the lockup from `brand/svg/lockup-reversed.svg`. During the New
//! Year holiday window (Dec 15 – Jan 10, when holiday effects are enabled) it adds a tasteful,
//! lightweight festive frame: draped fairy-light garland, corner evergreen pine boughs with gently
//! swaying hanging baubles, minimalist corner trees, and soft drifting snow.

use std::f32::consts::TAU;

use rune::{Color, El, LineCap, Shape, Transition, el};

use crate::app::{Load, Page, Session, State};
use crate::theme as th;
use crate::{brand_mark as mark, fx, wordmark};

/// The ink and the paper of `brand/brand.json`.
const INK: u32 = 0x121212;
const HOLIDAY_INK: u32 = 0x0c1018;
const PAPER: u32 = 0xf4f2ee;

/// The height of a capital in the word, in points. The rest of the lockup is measured in it.
const CAP: f32 = 46.0;
/// The mark is one and a half capitals tall and sits 0.6 of a capital before the word, with its
/// middle half a capital above the baseline.
const MARK_H: f32 = 1.5;
const GAP: f32 = 0.6;
const BASELINE: f32 = 0.5;

/// Seconds from the launch: the mark fades in over `APPEAR`, the move runs from `MOVE_AT` for
/// `MOVE`, and the screen stays at least `HOLD`. Once the app is ready it waits `SETTLE` more, so
/// what came in under it has finished moving. It goes after `GIVE_UP` whatever happens, and fades
/// out over `FADE`.
const APPEAR: f64 = 0.10;
const MOVE_AT: f64 = 0.02;
const MOVE: f64 = 0.20;
const HOLD: f64 = 0.20;
const SETTLE: f64 = 0.02;
const GIVE_UP: f64 = 10.0;
const FADE: f64 = 0.16;

type Pt = [f32; 2];

/// Where the launch screen is, in the app's clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct Launch {
    /// When the launch screen was armed (for timeout tracking on reopen as well as cold boot).
    armed_at: Option<f64>,
    /// When it first drew after GPU came up.
    start: Option<f64>,
    /// When the app was first ready, from the start.
    ready: Option<f64>,
    /// When it started to fade out, from the start.
    leave: Option<f64>,
}

/// Arms the splash screen before hiding or reopening the main window after releasing GPU resources,
/// so shader warm-up (wave/stage/glass) happens cleanly behind the dark lockup instead of flashing
/// unready fallback frames.
pub fn arm_reopen(s: &mut State) {
    if !s.headless {
        s.launch = Some(Launch { armed_at: Some(s.now), ..Launch::default() });
    }
}

#[cfg(feature = "dev-tools")]
pub fn dev_replay(s: &mut State, holiday: bool) {
    crate::app::set_dev_force_holiday(holiday);
    if holiday && !s.settings.winter_fx {
        s.settings.winter_fx = true;
        s.mark_settings_dirty();
    }
    s.close_settings();
    s.launch = Some(Launch { armed_at: Some(s.now), ..Launch::default() });
}

/// Whether the window can be seen. A start at login with "start in the tray" opens it hidden, and
/// the launch screen waits for it: run while nobody looks, it would be over by the time the tray
/// brings the window up.
fn window_shown(s: &State) -> bool {
    s.headless || s.app.as_ref().is_none_or(rune::AppHandle::is_visible)
}

/// The launch screen is waiting for the window to be shown (the caller checks again soon).
pub fn waiting(s: &State) -> bool {
    s.launch.is_some_and(|l| l.start.is_none()) && !window_shown(s)
}

/// The launch screen holds its static mark while the CPU window waits to hand over to the GPU.
pub fn awaiting_gpu(s: &State) -> bool {
    s.launch.is_some() && !s.headless && !fx::gpu_up() && window_shown(s)
}

/// Moves the launch screen on. Returns whether it is still on screen, so the next frame comes.
pub fn step(s: &mut State) -> bool {
    if !window_shown(s) || s.launch.is_none() {
        return false;
    }
    let need_gpu = !s.headless;
    let gpu_up = !need_gpu || fx::gpu_up();
    let now = s.now;
    if !gpu_up {
        let timed_out = s.launch.as_mut().is_some_and(|l| now - *l.armed_at.get_or_insert(now) >= GIVE_UP);
        if timed_out {
            s.launch = None;
            return true;
        }
        return false;
    }
    // Wait for the active screen's shaders and glass to compile before lifting the splash, so
    // neither Home's wave nor Now Playing's stage nor glass rims pop in late.
    let screen_gpu_ready = if !need_gpu {
        true
    } else if s.np_open && s.current().is_some() {
        fx::stage_settled() && fx::glass_settled()
    } else if s.session == Session::Live && s.page == Page::Home {
        fx::wave_settled() && fx::glass_settled()
    } else {
        fx::glass_settled()
    };
    let steady = screen_gpu_ready && (s.session == Session::LoggedOut || s.page == Page::Home || !matches!(s.home, Load::Loading));
    let Some(l) = s.launch.as_mut() else { return false };
    let t = now - *l.start.get_or_insert(now);
    if steady && l.ready.is_none() {
        l.ready = Some(t);
    }
    if l.leave.is_none() {
        let go = match l.ready {
            Some(r) => (r + SETTLE).max(HOLD),
            None => GIVE_UP,
        };
        if t >= go {
            l.leave = Some(t);
        }
    }
    if l.leave.is_some_and(|at| t >= at + FADE) {
        s.launch = None;
    }
    true
}

fn circle_pts(c: Pt, r: f32, segs: usize) -> Vec<Pt> {
    (0..segs)
        .map(|i| {
            let a = TAU * i as f32 / segs as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn star_pts(c: Pt, outer_r: f32, inner_r: f32) -> Vec<Pt> {
    (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + TAU * i as f32 / 10.0;
            let r = if i % 2 == 0 { outer_r } else { inner_r };
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

/// Draws a layered evergreen pine sprig from `origin` along `angle_deg` with frosted needle tips.
fn draw_pine_bough(mut shape: Shape, origin: Pt, angle_deg: f32, length: f32, scale: f32) -> Shape {
    let rad = angle_deg.to_radians();
    let dir = [rad.cos(), rad.sin()];
    let perp = [-dir[1], dir[0]];
    let end = [origin[0] + dir[0] * length, origin[1] + dir[1] * length];

    let stem = th::rgba(0x163826, 0.96);
    let pine_dark = th::rgba(0x12442c, 0.95);
    let pine_mid = th::rgba(0x1e6b43, 0.94);
    let pine_hi = th::rgba(0x3ba167, 0.86);
    let frost = th::rgba(0xd9f1ff, 0.50);

    shape = shape.line(origin, end, 2.8 * scale, LineCap::Round, stem);
    let steps = 11;
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        let bx = origin[0] + dir[0] * length * u;
        let by = origin[1] + dir[1] * length * u;
        let nlen = (19.0 - 9.0 * u) * scale;
        let col = if i % 3 == 0 {
            pine_hi
        } else if i % 2 == 0 {
            pine_mid
        } else {
            pine_dark
        };
        for side in [-1.0_f32, 1.0_f32] {
            let nx = bx + (dir[0] * 0.56 + perp[0] * 0.82 * side) * nlen;
            let ny = by + (dir[1] * 0.56 + perp[1] * 0.82 * side) * nlen;
            shape = shape.line([bx, by], [nx, ny], 2.1 * scale, LineCap::Round, col);
            if i % 3 == 1 {
                let fx = bx + (nx - bx) * 0.70;
                let fy = by + (ny - by) * 0.70;
                shape = shape.line([fx, fy], [nx, ny], 1.15 * scale, LineCap::Round, frost);
            }
        }
    }
    shape
}

/// Draws a hanging glossy Christmas bauble on a delicate gold cord with subtle pendulum sway.
fn draw_hanging_bauble(mut shape: Shape, anchor: Pt, cord_len: f32, r: f32, color: Color, sway_rad: f32) -> Shape {
    let bx = anchor[0] + cord_len * sway_rad.sin();
    let by = anchor[1] + cord_len * sway_rad.cos();
    let cap = [bx, by - r * 0.95];
    // Gold thread + soft halo
    shape = shape.line(anchor, cap, 1.1, LineCap::Round, th::rgba(0xe8c97a, 0.55));
    shape = shape.fill(circle_pts([bx, by], r * 1.9, 14), color.alpha(0.11));
    // Gold cap ring
    shape = shape.fill(vec![[bx - r * 0.28, by - r * 1.16], [bx + r * 0.28, by - r * 1.16], [bx + r * 0.24, by - r * 0.82], [bx - r * 0.24, by - r * 0.82]], th::rgb(0xebd083));
    // Glossy sphere + highlight
    shape = shape.fill(circle_pts([bx, by], r, 18), color);
    shape = shape.fill(circle_pts([bx - r * 0.30, by - r * 0.30], r * 0.28, 10), th::rgba(0xffffff, 0.68));
    shape = shape.fill(circle_pts([bx + r * 0.26, by + r * 0.30], r * 0.14, 8), th::rgba(0xffffff, 0.22));
    shape
}

/// Draws a minimalist layered pine tree tucked cleanly near a bottom corner, with warm mini lights
/// and a gentle golden star on top.
fn draw_corner_tree(mut shape: Shape, cx: f32, base_y: f32, height: f32, width: f32, t: f32, phase: f32) -> Shape {
    let tiers = 4;
    let tier_colors = [th::rgba(0x103323, 0.88), th::rgba(0x164730, 0.90), th::rgba(0x1c593c, 0.92), th::rgba(0x256d49, 0.92)];
    for (i, &tier_col) in tier_colors.iter().enumerate() {
        let u0 = i as f32 / tiers as f32;
        let u1 = (i + 1) as f32 / tiers as f32;
        let ty_bot = base_y - height * u0 * 0.78;
        let ty_top = base_y - height * (u1 * 0.84 + 0.16);
        let half_w = width * 0.5 * (1.0 - u0 * 0.62);
        let pts = vec![[cx, ty_top], [cx + half_w, ty_bot], [cx - half_w, ty_bot]];
        shape = shape.fill(pts, tier_col);
        // Subtle frosted rim along each tier's outer slope
        shape = shape.line([cx, ty_top], [cx + half_w, ty_bot], 1.1, LineCap::Round, th::rgba(0xc8ebff, 0.18));
        shape = shape.line([cx, ty_top], [cx - half_w, ty_bot], 1.1, LineCap::Round, th::rgba(0xc8ebff, 0.18));
    }
    // Delicate mini-lights on the tree
    let bulb_palette = [th::rgb(0xffdf7a), th::rgb(0xff6b7a), th::rgb(0x88dbff), th::rgb(0xffb85c)];
    let lights: [(f32, f32); 6] = [(-0.16, 0.26), (0.18, 0.34), (-0.22, 0.50), (0.12, 0.58), (-0.09, 0.72), (0.08, 0.82)];
    for (idx, (ox, oy)) in lights.iter().enumerate() {
        let lx = cx + ox * width;
        let ly = base_y - oy * height;
        let tw = 0.55 + 0.45 * (t * 2.4 + phase + idx as f32 * 1.4).sin();
        let col = bulb_palette[idx % bulb_palette.len()];
        shape = shape.fill(circle_pts([lx, ly], 5.5, 10), col.alpha(0.14 * tw));
        shape = shape.fill(circle_pts([lx, ly], 2.2, 8), col.alpha(0.65 + 0.35 * tw));
    }
    // Golden star at the peak
    let tip_y = base_y - height - 2.0;
    let star_tw = 0.72 + 0.28 * (t * 2.0 + phase).sin();
    shape = shape.fill(circle_pts([cx, tip_y], 12.0, 12), th::rgba(0xffdf7a, 0.18 * star_tw));
    shape = shape.fill(star_pts([cx, tip_y], 6.5, 2.8), th::rgba(0xffe58f, 0.92));
    shape
}

/// Full-window festive frame for the holiday splash: top fairy-light garland, corner pine boughs
/// with gently swaying baubles, subtle corner trees, and soft drifting snow motes.
fn holiday_backdrop_shape(w: f32, h: f32, t: f32, reduce_motion: bool) -> Shape {
    let mut shape = Shape::new();
    let anim_t = if reduce_motion { 0.4 } else { t };
    let compact = w < 640.0;
    let sc = if compact { 0.78 } else { 1.0 };

    // 1. Soft drifting snow motes in the background (very light, uncluttered)
    let flake_count = if compact { 16 } else { 26 };
    for i in 0..flake_count {
        let fi = i as f32;
        let seed_x = ((fi * 73.13 + 17.0).sin() * 0.5 + 0.5).clamp(0.03, 0.97);
        let seed_y = ((fi * 41.7 + 9.0).cos() * 0.5 + 0.5).clamp(0.0, 1.0);
        let speed = 14.0 + (i % 5) as f32 * 6.0;
        let x = seed_x * w + (anim_t * 0.7 + fi * 1.1).sin() * 12.0;
        let y = (seed_y * h + anim_t * speed).rem_euclid(h + 20.0) - 10.0;
        // Keep the central lockup band calmer so the logo stays ultra-clean
        let dx = (x - w * 0.5) / (w * 0.26).max(1.0);
        let dy = (y - h * 0.5) / (h * 0.18).max(1.0);
        let center_fade = ((dx * dx + dy * dy) * 0.65).clamp(0.20, 1.0);
        let r = (1.3 + (i % 3) as f32 * 0.85) * sc;
        let alpha = (0.14 + (i % 4) as f32 * 0.06) * center_fade;
        shape = shape.fill(circle_pts([x, y], r, 8), th::rgba(0xeaf5ff, alpha));
    }

    // 2. Minimalist stylized pine trees peeking up cleanly from bottom corners
    let tree_h = (h * 0.24).clamp(110.0, 185.0) * sc;
    let tree_w = tree_h * 0.56;
    shape = draw_corner_tree(shape, tree_w * 0.46, h + 6.0, tree_h, tree_w, anim_t, 0.3);
    shape = draw_corner_tree(shape, tree_w * 0.96, h + 14.0, tree_h * 0.68, tree_w * 0.68, anim_t, 1.8);
    shape = draw_corner_tree(shape, w - tree_w * 0.46, h + 6.0, tree_h * 0.95, tree_w * 0.95, anim_t, 2.7);
    shape = draw_corner_tree(shape, w - tree_w * 0.98, h + 16.0, tree_h * 0.64, tree_w * 0.64, anim_t, 4.1);

    // 3. Top draped fairy-light garland across the full window width (3 graceful festoons)
    let festoons = if compact { 2 } else { 3 };
    let span = w / festoons as f32;
    let wire_col = th::rgba(0x465268, 0.72);
    let palette = [th::rgb(0xffd970), th::rgb(0xff6b7a), th::rgb(0x6ee7b7), th::rgb(0x88d4ff), th::rgb(0xffb454)];
    let mut bulb_idx = 0usize;
    let bulbs_per_span = if compact { 5 } else { 6 };
    for f in 0..festoons {
        let x0 = f as f32 * span;
        let x1 = x0 + span;
        let sag = if compact { 26.0 } else { 34.0 };
        let steps = 24;
        let mut wire = Vec::with_capacity(steps + 1);
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let x = x0 + (x1 - x0) * u;
            let y = 4.0 + sag * (4.0 * u * (1.0 - u));
            wire.push([x, y]);
        }
        shape = shape.stroke_with(wire, false, 1.5, LineCap::Round, wire_col);
        for k in 1..bulbs_per_span {
            let u = k as f32 / bulbs_per_span as f32;
            let bx = x0 + (x1 - x0) * u;
            let by = 4.0 + sag * (4.0 * u * (1.0 - u)) + 5.5;
            let col = palette[bulb_idx % palette.len()];
            let tw = 0.58 + 0.42 * (anim_t * 2.6 + bulb_idx as f32 * 1.15).sin();
            bulb_idx += 1;
            // Socket
            shape = shape.line([bx, by - 5.5], [bx, by - 2.5], 2.0, LineCap::Round, th::rgba(0x3a4356, 0.90));
            // Bokeh halo + globe + highlight
            shape = shape.fill(circle_pts([bx, by], 16.0 * sc, 12), col.alpha(0.08 * tw));
            shape = shape.fill(circle_pts([bx, by], 8.5 * sc, 12), col.alpha(0.20 * tw));
            shape = shape.fill(circle_pts([bx, by], 3.7 * sc, 10), col.alpha(0.75 + 0.25 * tw));
            shape = shape.fill(circle_pts([bx - 1.0 * sc, by - 1.1 * sc], 1.15 * sc, 6), th::rgba(0xffffff, 0.85 * tw));
        }
    }

    // 4. Layered evergreen pine boughs in top-left and top-right corners + gently swaying baubles
    let sway_a = (anim_t * 1.35).sin() * 0.045;
    let sway_b = (anim_t * 1.10 + 1.4).sin() * 0.038;
    // Top-left boughs
    shape = draw_pine_bough(shape, [-6.0, 6.0], 20.0, 124.0 * sc, sc);
    shape = draw_pine_bough(shape, [-4.0, 20.0], 46.0, 96.0 * sc, sc * 0.92);
    shape = draw_pine_bough(shape, [4.0, -4.0], 68.0, 82.0 * sc, sc * 0.85);
    shape = draw_hanging_bauble(shape, [66.0 * sc, 30.0 * sc], 38.0 * sc, 10.5 * sc, th::rgb(0xe8485a), sway_a);
    shape = draw_hanging_bauble(shape, [32.0 * sc, 52.0 * sc], 54.0 * sc, 8.0 * sc, th::rgb(0xf4c95d), sway_b);

    // Top-right boughs
    shape = draw_pine_bough(shape, [w + 6.0, 6.0], 160.0, 124.0 * sc, sc);
    shape = draw_pine_bough(shape, [w + 4.0, 20.0], 134.0, 96.0 * sc, sc * 0.92);
    shape = draw_pine_bough(shape, [w - 4.0, -4.0], 112.0, 82.0 * sc, sc * 0.85);
    shape = draw_hanging_bauble(shape, [w - 66.0 * sc, 30.0 * sc], 42.0 * sc, 10.5 * sc, th::rgb(0xf4c95d), -sway_a);
    shape = draw_hanging_bauble(shape, [w - 32.0 * sc, 52.0 * sc], 58.0 * sc, 8.0 * sc, th::rgb(0x6ecbff), -sway_b);

    // Subtle holly berry accents in the pine boughs
    let berry = th::rgb(0xef4444);
    for pt in [[22.0 * sc, 18.0 * sc], [28.0 * sc, 22.0 * sc], [w - 22.0 * sc, 18.0 * sc], [w - 28.0 * sc, 22.0 * sc]] {
        shape = shape.fill(circle_pts(pt, 3.0 * sc, 8), berry);
        shape = shape.fill(circle_pts([pt[0] - 0.8 * sc, pt[1] - 0.8 * sc], 0.9 * sc, 6), th::rgba(0xffffff, 0.72));
    }

    shape
}

/// The launch screen over the whole window, while there is one.
pub fn view(s: &State) -> Option<El> {
    let l = s.launch?;
    let t = l.start.map_or(0.0, |start| s.now - start);
    let reduce = s.settings.reduce_motion;
    let holiday = s.settings.winter_fx && crate::app::is_holiday_season();
    let appear = if s.headless { ease_out_cubic(t / APPEAR) } else { 1.0 };
    let moved = if reduce { 1.0 } else { ease_out_back((t - MOVE_AT) / MOVE) };
    let gone = l.leave.map_or(0.0, |at| ease_in_out((t - at) / FADE));

    // The lockup in capitals, its middle at 0: the mark's middle ends at `mark_x`, the word's
    // origin at `word_x`. The word starts with its right edge at the mark's middle.
    struct LockupMark {
        pebble: Vec<[f32; 2]>,
        glint: Vec<[f32; 2]>,
        bounds: [f32; 4],
    }
    static LOCKUP_MARK: std::sync::OnceLock<LockupMark> = std::sync::OnceLock::new();
    let lm = LOCKUP_MARK.get_or_init(|| {
        let pebble = mark::pebble(192);
        let (top, bottom) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[1]), b.max(pt[1])));
        let (left, right) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[0]), b.max(pt[0])));
        LockupMark { pebble, glint: mark::glint(192), bounds: [top, bottom, left, right] }
    });
    let (pebble, glint) = (&lm.pebble, &lm.glint);
    let [top, bottom, left, right] = lm.bounds;
    let k = MARK_H / (bottom - top);
    let mark_w = (right - left) * k;
    let width = mark_w + GAP + wordmark::BOX[2];
    let mark_end = -width * 0.5 + mark_w * 0.5;
    let word_end = mark_end + mark_w * 0.5 + GAP;
    let mark_x = mark_end * moved;
    let word_x = -wordmark::BOX[2] + (word_end + wordmark::BOX[2]) * moved;

    // The canvas holds every place the lockup passes through, with room for the overshoot.
    let (cw, ch) = ((width + 1.0) * CAP, 2.6 * CAP);
    let (ox, oy) = (cw * 0.5, ch * 0.5);
    let ink = th::rgb(if holiday { HOLIDAY_INK } else { INK });
    let paper = th::rgb(PAPER);
    let scale = (0.86 + 0.14 * appear) * k * CAP;
    let mid = [(left + right) * 0.5, (top + bottom) * 0.5];
    let place_mark = |pts: &[[f32; 2]]| pts.iter().map(|[x, y]| [ox + mark_x * CAP + (x - mid[0]) * scale, oy + (y - mid[1]) * scale]).collect::<Vec<_>>();
    let place_word = |pts: &[[f32; 2]]| pts.iter().map(|[x, y]| [ox + (word_x + x) * CAP, oy + (BASELINE + y) * CAP]).collect::<Vec<_>>();

    let mut shape = Shape::new();
    for c in wordmark::BODY {
        shape = shape.fill(place_word(c), paper);
    }
    for c in wordmark::HOLES {
        shape = shape.fill(place_word(c), ink);
    }
    // The word comes out from behind the mark: nothing of it shows left of the mark's right edge.
    // A canvas doesn't clip, so the cover reaches as far left as the word ever is. Once the word
    // has emerged, omit the cover so it no longer extends the shape bounds to the left.
    if moved < 0.999 {
        let cut = ox + mark_x * CAP + (right - mid[0]) * scale;
        let far = ox - (wordmark::BOX[2] + width) * CAP;
        shape = shape.fill(vec![[far, 0.0], [cut, 0.0], [cut, ch], [far, ch]], ink);
    }
    let mark_a = paper.alpha(appear);
    shape = shape.fill(place_mark(pebble), mark_a).fill(place_mark(glint), ink);

    let mut host = el().key("launch").absolute(0.0, 0.0).w_full().h_full().center().fill(ink.alpha(1.0 - gone)).transition(Transition::none()).on_press(|_s: &mut State| {});

    if holiday {
        let [ww, wh] = s.win_size.get();
        let (ww, wh) = (ww.max(320.0), wh.max(320.0));
        host = host
            .child(rune::canvas(holiday_backdrop_shape(ww, wh, s.now as f32, reduce)).key("launch-holiday-decor").absolute(0.0, 0.0).w(ww).h(wh).opacity((1.0 - gone) * appear));
    }

    Some(host.child(rune::canvas(shape).w(cw).h(ch).opacity(1.0 - gone)))
}

fn ease_out_cubic(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - t).powi(3)
}

/// Out past the end by about 5% and back.
fn ease_out_back(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    let (c1, c3) = (1.2, 2.2);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn ease_in_out(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}
