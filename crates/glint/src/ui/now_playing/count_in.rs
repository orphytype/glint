use std::sync::OnceLock;

use rune::{El, Shape, Transition, canvas, el};

use crate::app::{Load, State};
use crate::theme as th;

const COUNT_MS: i64 = 3000;
pub(super) const COUNT_W: f32 = 60.0;
const COUNT_H: f32 = 38.0;
const DISSOLVE_MS: i64 = 360;

pub fn count_start(l: &glint_core::api::Lyrics) -> Option<u32> {
    if !l.synced {
        return None;
    }
    let first = l.lines.iter().find(|x| !x.text.trim().is_empty() || !x.words.is_empty())?;
    let ms = first.words.first().map(|w| w.start_ms).or(first.time_ms)?;
    (i64::from(ms) > COUNT_MS).then_some(ms)
}

pub fn counting(s: &State) -> bool {
    let Load::Ready(l) = &s.lyrics.lyrics else { return false };
    let Some(first) = count_start(l) else { return false };
    let left = i64::from(first) - i64::from(s.lyric_ms());
    let tail = if s.settings.reduce_motion { 0 } else { DISSOLVE_MS + 40 };
    s.player.playing && left > -tail
}

pub(super) fn count_note(first: u32, pos: u32, w: f32, align: u8, reduce: bool) -> El {
    let since = COUNT_MS - (i64::from(first) - i64::from(pos));
    let x0 = match align {
        1 => ((w - COUNT_W) * 0.5).floor(),
        2 => (w - COUNT_W).max(0.0),
        _ => 0.0,
    };
    let wrap = el().key("ly-note").w_full().h(COUNT_H).transition(Transition::none());
    let ink = th::text();
    let cy = COUNT_H * 0.5;
    let ring = unit_dot();

    if since >= COUNT_MS {
        if reduce || since >= COUNT_MS + DISSOLVE_MS {
            return wrap;
        }
        let u = ((since - COUNT_MS) as f32 / DISSOLVE_MS as f32).clamp(0.0, 1.0);
        let eased = u * u * (3.0 - 2.0 * u);
        let fade = (1.0 - eased) * (1.0 - eased * 0.35);
        if fade <= 0.008 {
            return wrap;
        }
        let mut shape = Shape::new();
        let mid_x = COUNT_W * 0.5;
        for i in 0..3 {
            let base_x = [12.0, COUNT_W * 0.5, COUNT_W - 12.0][i];
            let bx = base_x + (mid_x - base_x) * (0.12 + 0.24 * eased);
            let by = cy - 6.0 * eased;
            let r = (4.7 * (1.0 - 0.52 * eased)).max(0.8);
            let poly: Vec<[f32; 2]> = ring.iter().map(|&[ux, uy]| [bx + r * ux, by + r * uy]).collect();
            shape = shape.fill(poly, ink.alpha(0.90 * fade));
        }
        return wrap
            .child(canvas(shape.view_box(COUNT_W, COUNT_H)).key("ly-note-fig").absolute(x0, 0.0).w(COUNT_W).h(COUNT_H).transition(Transition::none()).motion(rune::Spring::NONE));
    }

    let mut shape = Shape::new();
    let t_sec = pos as f32 / 1000.0;
    let gather = if since > COUNT_MS - 340 { ((since - (COUNT_MS - 340)) as f32 / 340.0).clamp(0.0, 1.0) } else { 0.0 };
    let gather_e = gather * gather * (3.0 - 2.0 * gather);
    let mid_x = COUNT_W * 0.5;

    for i in 0..3 {
        let base_x = [12.0, COUNT_W * 0.5, COUNT_W - 12.0][i];
        let (r, dy, alpha) = if since < 0 {
            let wave = 0.5 + 0.5 * (t_sec * 2.2 - i as f32 * 0.85).sin();
            (3.5 + 0.95 * wave, -1.6 * wave, 0.28 + 0.32 * wave)
        } else {
            let beat_ms = (since as f32 - i as f32 * 1000.0).max(0.0);
            let u = (beat_ms / 560.0).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - u).powi(3);
            let lift = if u > 0.0 && u < 1.0 { -3.4 * (std::f32::consts::PI * u).sin() * (1.0 - 0.3 * u) } else { 0.0 };
            let r = 3.65 + 1.1 * e + 0.30 * (std::f32::consts::PI * u).sin();
            let a = (0.26 + 0.66 * e + 0.04 * gather_e).min(0.94);
            (r, lift, a)
        };
        let bx = base_x + (mid_x - base_x) * (0.12 * gather_e);
        let by = cy + dy;
        let poly: Vec<[f32; 2]> = ring.iter().map(|&[ux, uy]| [bx + r * ux, by + r * uy]).collect();
        shape = shape.fill(poly, ink.alpha(alpha));
    }

    wrap.child(canvas(shape.view_box(COUNT_W, COUNT_H)).key("ly-note-fig").absolute(x0, 0.0).w(COUNT_W).h(COUNT_H).transition(Transition::none()).motion(rune::Spring::NONE))
}

fn unit_dot() -> &'static [[f32; 2]; 16] {
    static DOT: OnceLock<[[f32; 2]; 16]> = OnceLock::new();
    DOT.get_or_init(|| {
        std::array::from_fn(|k| {
            let ang = std::f32::consts::TAU * k as f32 / 16.0;
            [ang.cos(), ang.sin()]
        })
    })
}
