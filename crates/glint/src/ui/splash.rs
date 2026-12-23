use rune::{Color, El, LineCap, Shape, Transition, el};

use crate::app::{Load, Page, Session, State};
use crate::theme as th;
use crate::{brand_mark as mark, fx, wordmark};

const INK: u32 = 0x121212;
const HOLIDAY_INK: u32 = 0x0c1018;
const PAPER: u32 = 0xf4f2ee;

const CAP: f32 = 46.0;
const MARK_H: f32 = 1.5;
const GAP: f32 = 0.6;
const BASELINE: f32 = 0.5;

const APPEAR: f64 = 0.08;
const MOVE_AT: f64 = 0.01;
const MOVE: f64 = 0.16;
const HOLD: f64 = 0.12;
const SETTLE: f64 = 0.01;
const GIVE_UP: f64 = 10.0;
const FADE: f64 = 0.13;

#[derive(Clone, Copy, Debug, Default)]
pub struct Launch {
    armed_at: Option<f64>,
    start: Option<f64>,
    ready: Option<f64>,
    leave: Option<f64>,
}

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

fn window_shown(s: &State) -> bool {
    s.headless || s.app.as_ref().is_none_or(rune::AppHandle::is_visible)
}

pub fn waiting(s: &State) -> bool {
    s.launch.is_some_and(|l| l.start.is_none()) && !window_shown(s)
}

pub fn awaiting_gpu(s: &State) -> bool {
    s.launch.is_some() && !s.headless && !fx::gpu_up() && window_shown(s)
}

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

use crate::ui::shell::pine::{self, Pt, circle_pts};

fn draw_hanging_bauble(mut shape: Shape, anchor: Pt, cord_len: f32, r: f32, color: Color, sway_rad: f32) -> Shape {
    let bx = anchor[0] + cord_len * sway_rad.sin();
    let by = anchor[1] + cord_len * sway_rad.cos();
    let cap = [bx, by - r * 0.95];
    shape = shape.line(anchor, cap, 1.1, LineCap::Round, th::rgba(0xe8c97a, 0.55));
    shape = shape.fill(circle_pts([bx, by], r * 1.9, 14), color.alpha(0.11));
    shape = shape.fill(vec![[bx - r * 0.28, by - r * 1.16], [bx + r * 0.28, by - r * 1.16], [bx + r * 0.24, by - r * 0.82], [bx - r * 0.24, by - r * 0.82]], th::rgb(0xebd083));
    shape = shape.fill(circle_pts([bx, by], r, 18), color);
    shape = shape.fill(circle_pts([bx - r * 0.30, by - r * 0.30], r * 0.28, 10), th::rgba(0xffffff, 0.68));
    shape = shape.fill(circle_pts([bx + r * 0.26, by + r * 0.30], r * 0.14, 8), th::rgba(0xffffff, 0.22));
    shape
}

fn holiday_backdrop_shape(w: f32, h: f32, t: f32, reduce_motion: bool) -> Shape {
    let mut shape = Shape::new();
    let anim_t = if reduce_motion { 0.4 } else { t };
    let compact = w < 640.0;
    let sc = if compact { 0.78 } else { 1.0 };

    let flake_count = if compact { 16 } else { 26 };
    for i in 0..flake_count {
        let fi = i as f32;
        let seed_x = ((fi * 73.13 + 17.0).sin() * 0.5 + 0.5).clamp(0.03, 0.97);
        let seed_y = ((fi * 41.7 + 9.0).cos() * 0.5 + 0.5).clamp(0.0, 1.0);
        let speed = 14.0 + (i % 5) as f32 * 6.0;
        let x = seed_x * w + (anim_t * 0.7 + fi * 1.1).sin() * 12.0;
        let y = (seed_y * h + anim_t * speed).rem_euclid(h + 20.0) - 10.0;
        let dx = (x - w * 0.5) / (w * 0.26).max(1.0);
        let dy = (y - h * 0.5) / (h * 0.18).max(1.0);
        let center_fade = ((dx * dx + dy * dy) * 0.65).clamp(0.20, 1.0);
        let r = (1.3 + (i % 3) as f32 * 0.85) * sc;
        let alpha = (0.14 + (i % 4) as f32 * 0.06) * center_fade;
        shape = shape.fill(circle_pts([x, y], r, 8), th::rgba(0xeaf5ff, alpha));
    }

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
        let steps = 20;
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
            shape = shape.line([bx, by - 5.5], [bx, by - 2.5], 2.0, LineCap::Round, th::rgba(0x3a4356, 0.90));
            shape = shape.fill(circle_pts([bx, by], 16.0 * sc, 10), col.alpha(0.08 * tw));
            shape = shape.fill(circle_pts([bx, by], 8.5 * sc, 10), col.alpha(0.20 * tw));
            shape = shape.fill(circle_pts([bx, by], 3.7 * sc, 8), col.alpha(0.75 + 0.25 * tw));
            shape = shape.fill(circle_pts([bx - 1.0 * sc, by - 1.1 * sc], 1.15 * sc, 6), th::rgba(0xffffff, 0.85 * tw));
        }
    }

    shape = pine::viewport_pine_frame(shape, w, h, anim_t, sc, true);

    let sway_a = (anim_t * 1.35).sin() * 0.045;
    let sway_b = (anim_t * 1.10 + 1.4).sin() * 0.038;
    shape = draw_hanging_bauble(shape, [74.0 * sc, 36.0 * sc], 42.0 * sc, 10.0 * sc, th::rgb(0xe8485a), sway_a);
    shape = draw_hanging_bauble(shape, [38.0 * sc, 58.0 * sc], 54.0 * sc, 7.8 * sc, th::rgb(0xf4c95d), sway_b);
    shape = draw_hanging_bauble(shape, [w - 74.0 * sc, 36.0 * sc], 44.0 * sc, 10.0 * sc, th::rgb(0xf4c95d), -sway_a);
    shape = draw_hanging_bauble(shape, [w - 38.0 * sc, 58.0 * sc], 56.0 * sc, 7.8 * sc, th::rgb(0x6ecbff), -sway_b);

    shape
}

pub fn view(s: &State) -> Option<El> {
    let l = s.launch?;
    let t = l.start.map_or(0.0, |start| s.now - start);
    let reduce = s.settings.reduce_motion;
    let holiday = s.winter_active();
    let appear = if s.headless { ease_out_cubic(t / APPEAR) } else { 1.0 };
    let moved = if reduce { 1.0 } else { ease_out_back((t - MOVE_AT) / MOVE) };
    let gone = l.leave.map_or(0.0, |at| ease_in_out((t - at) / FADE));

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

fn ease_out_back(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    let (c1, c3) = (1.2, 2.2);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn ease_in_out(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}
