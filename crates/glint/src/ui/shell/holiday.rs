use std::f32::consts::TAU;

use rune::{Align, Color, Cursor, El, LineCap, Shape, TextStyle, Transition, canvas, col, el, row};

use crate::app::State;
use crate::fx::{self, Glass, Slot as _};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

type Pt = [f32; 2];

fn smooth_curve(ctrl: &[Pt], steps_per_seg: usize) -> Vec<Pt> {
    if ctrl.len() < 2 {
        return ctrl.to_vec();
    }
    if ctrl.len() == 2 {
        let mut out = Vec::with_capacity(steps_per_seg + 1);
        for i in 0..=steps_per_seg {
            let t = i as f32 / steps_per_seg as f32;
            out.push([ctrl[0][0] + (ctrl[1][0] - ctrl[0][0]) * t, ctrl[0][1] + (ctrl[1][1] - ctrl[0][1]) * t]);
        }
        return out;
    }
    let mut out = Vec::with_capacity((ctrl.len() - 1) * steps_per_seg + 1);
    let n = ctrl.len();
    for i in 0..(n - 1) {
        let p0 = if i == 0 { ctrl[0] } else { ctrl[i - 1] };
        let p1 = ctrl[i];
        let p2 = ctrl[i + 1];
        let p3 = if i + 2 < n { ctrl[i + 2] } else { ctrl[n - 1] };
        let steps = steps_per_seg.max(4);
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let x = 0.5 * ((2.0 * p1[0]) + (-p0[0] + p2[0]) * t + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2 + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3);
            let y = 0.5 * ((2.0 * p1[1]) + (-p0[1] + p2[1]) * t + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2 + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3);
            out.push([x, y]);
        }
    }
    out.push(ctrl[n - 1]);
    out
}

fn circle_pts(c: Pt, r: f32, segs: usize) -> Vec<Pt> {
    (0..segs)
        .map(|i| {
            let a = TAU * i as f32 / segs as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn shift_strokes(raw: &[&[Pt]], dx: f32, dy: f32) -> Vec<Vec<Pt>> {
    transform_strokes(raw, dx, dy, 1.0)
}

fn transform_strokes(raw: &[&[Pt]], dx: f32, dy: f32, s: f32) -> Vec<Vec<Pt>> {
    raw.iter().map(|c| smooth_curve(&c.iter().map(|p| [p[0] * s + dx, p[1] * s + dy]).collect::<Vec<_>>(), 8)).collect()
}

fn digit_strokes(ch: char, ox: f32, oy: f32, s: f32) -> Vec<Vec<Pt>> {
    let raw: &[&[Pt]] = match ch {
        '0' => &[&[[16.0, 4.0], [9.0, 4.0], [4.0, 14.0], [3.0, 28.0], [8.0, 35.0], [16.0, 32.0], [20.0, 20.0], [19.0, 8.0], [13.0, 4.0]]],
        '1' => &[&[[6.0, 12.0], [14.0, 4.0], [10.0, 20.0], [7.0, 35.0]], &[[3.0, 35.0], [12.0, 35.0]]],
        '2' => &[&[[5.0, 11.0], [9.0, 4.0], [17.0, 4.0], [20.0, 11.0], [14.0, 21.0], [3.0, 34.0], [11.0, 33.0], [21.0, 35.0]]],
        '3' => &[&[[5.0, 9.0], [12.0, 4.0], [19.0, 7.0], [17.0, 15.0], [10.0, 19.0], [18.0, 22.0], [19.0, 30.0], [11.0, 35.0], [4.0, 32.0]]],
        '4' => &[&[[13.0, 4.0], [4.0, 23.0], [21.0, 23.0]], &[[17.0, 12.0], [12.0, 35.0]]],
        '5' => &[&[[20.0, 5.0], [9.0, 5.0], [6.0, 17.0], [14.0, 16.0], [20.0, 22.0], [17.0, 32.0], [9.0, 35.0], [3.0, 32.0]]],
        '6' => &[&[[18.0, 5.0], [10.0, 9.0], [4.0, 21.0], [5.0, 32.0], [13.0, 35.0], [19.0, 29.0], [16.0, 21.0], [8.0, 21.0], [4.0, 26.0]]],
        '7' => &[&[[4.0, 7.0], [13.0, 5.0], [21.0, 5.0], [15.0, 19.0], [9.0, 35.0]], &[[8.0, 20.0], [18.0, 19.0]]],
        '8' => &[&[[13.0, 18.0], [7.0, 13.0], [8.0, 5.0], [16.0, 5.0], [19.0, 11.0], [12.0, 19.0], [4.0, 26.0], [6.0, 34.0], [14.0, 35.0], [19.0, 28.0], [13.0, 19.0]]],
        '9' => &[&[[19.0, 13.0], [16.0, 5.0], [8.0, 6.0], [5.0, 14.0], [9.0, 20.0], [17.0, 17.0], [19.0, 11.0], [14.0, 26.0], [8.0, 35.0], [4.0, 34.0]]],
        _ => &[],
    };
    raw.iter().map(|c| smooth_curve(&c.iter().map(|p| [ox + p[0] * s, oy + p[1] * s]).collect::<Vec<_>>(), 8)).collect()
}

fn year_strokes(year: u16, start_x: f32, oy: f32, scale: f32, step: f32) -> Vec<Vec<Pt>> {
    let text = year.to_string();
    let mut out = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        out.extend(digit_strokes(ch, start_x + i as f32 * step, oy, scale));
    }
    out
}

fn strokes_ru(year: u16, arrived: bool) -> Vec<Vec<Pt>> {
    let line1: &[&[Pt]] = &[
        &[[33.0, 21.0], [30.0, 14.0], [21.0, 13.0], [13.0, 21.0], [10.0, 34.0], [14.0, 45.0], [23.0, 47.0], [32.0, 41.0]],
        &[[54.0, 14.0], [49.0, 31.0], [45.0, 47.0], [41.0, 47.0]],
        &[[48.0, 31.0], [56.0, 29.0], [64.0, 30.0]],
        &[[68.0, 14.0], [64.0, 31.0], [60.0, 45.0], [65.0, 47.0], [70.0, 41.0]],
        &[[86.0, 31.0], [78.0, 30.0], [74.0, 39.0], [78.0, 46.0], [85.0, 42.0], [87.0, 31.0], [86.0, 46.0], [91.0, 43.0]],
        &[[107.0, 33.0], [101.0, 30.0], [95.0, 35.0], [94.0, 43.0], [99.0, 47.0], [107.0, 44.0]],
        &[[111.0, 31.0], [120.0, 30.0], [129.0, 31.0]],
        &[[121.0, 31.0], [118.0, 41.0], [116.0, 47.0], [122.0, 45.0]],
        &[[132.0, 31.0], [133.0, 44.0], [139.0, 43.0], [145.0, 31.0], [140.0, 52.0], [134.0, 60.0], [129.0, 57.0], [135.0, 51.0]],
        &[[150.0, 46.0], [154.0, 31.0], [161.0, 30.0], [166.0, 33.0], [163.0, 46.0], [168.0, 46.0], [171.0, 42.0]],
        &[[186.0, 31.0], [178.0, 30.0], [174.0, 39.0], [178.0, 46.0], [185.0, 42.0], [187.0, 31.0], [186.0, 46.0], [191.0, 43.0]],
        &[[197.0, 31.0], [194.0, 46.0]],
        &[[195.0, 39.0], [204.0, 38.0]],
        &[[215.0, 31.0], [207.0, 33.0], [204.0, 41.0], [208.0, 47.0], [217.0, 45.0], [220.0, 36.0], [215.0, 31.0]],
        &[[227.0, 31.0], [225.0, 45.0], [231.0, 46.0], [238.0, 31.0], [236.0, 45.0], [242.0, 46.0], [249.0, 31.0], [247.0, 45.0], [254.0, 46.0], [258.0, 42.0]],
        &[[255.0, 45.0], [255.0, 55.0], [251.0, 58.0], [248.0, 54.0]],
        &[[264.0, 31.0], [262.0, 45.0], [268.0, 46.0], [275.0, 31.0], [273.0, 45.0], [278.0, 46.0], [282.0, 42.0]],
        &[[285.0, 46.0], [290.0, 32.0], [294.0, 45.0], [299.0, 46.0], [304.0, 32.0], [308.0, 45.0], [313.0, 46.0], [317.0, 41.0]],
    ];
    let novym: &[&[Pt]] = &[
        &[[20.0, 14.0], [15.0, 31.0], [11.0, 47.0], [7.0, 47.0]],
        &[[14.0, 31.0], [22.0, 29.0], [30.0, 30.0]],
        &[[34.0, 14.0], [30.0, 31.0], [26.0, 45.0], [31.0, 47.0], [36.0, 41.0]],
        &[[48.0, 31.0], [40.0, 33.0], [37.0, 41.0], [41.0, 47.0], [49.0, 45.0], [52.0, 36.0], [48.0, 31.0]],
        &[[54.0, 42.0], [62.0, 29.0], [68.0, 16.0], [64.0, 13.0], [59.0, 23.0], [55.0, 42.0], [61.0, 47.0], [68.0, 44.0], [68.0, 37.0], [61.0, 36.0]],
        &[[76.0, 31.0], [73.0, 46.0], [80.0, 47.0], [84.0, 42.0], [82.0, 37.0], [76.0, 38.0]],
        &[[91.0, 31.0], [88.0, 45.0], [92.0, 47.0], [96.0, 42.0]],
        &[[98.0, 46.0], [103.0, 32.0], [107.0, 45.0], [112.0, 46.0], [117.0, 32.0], [121.0, 45.0], [126.0, 46.0], [130.0, 41.0]],
    ];
    let godom: &[&[Pt]] = &[
        &[[0.0, 35.0], [5.0, 30.0], [11.0, 31.0], [7.0, 41.0], [8.0, 47.0], [15.0, 45.0]],
        &[[29.0, 31.0], [21.0, 33.0], [18.0, 41.0], [22.0, 47.0], [30.0, 45.0], [33.0, 36.0], [29.0, 31.0]],
        &[[49.0, 32.0], [41.0, 32.0], [37.0, 40.0], [41.0, 47.0], [49.0, 43.0], [52.0, 32.0], [47.0, 53.0], [42.0, 62.0], [36.0, 60.0], [41.0, 51.0], [53.0, 43.0]],
        &[[67.0, 31.0], [59.0, 33.0], [56.0, 41.0], [60.0, 47.0], [68.0, 45.0], [71.0, 36.0], [67.0, 31.0]],
        &[[74.0, 46.0], [79.0, 32.0], [83.0, 45.0], [88.0, 46.0], [93.0, 32.0], [97.0, 45.0], [102.0, 46.0], [106.0, 41.0]],
    ];

    let line1_arrived: &[&[Pt]] = &[
        &[[33.0, 21.0], [30.0, 14.0], [21.0, 13.0], [13.0, 21.0], [10.0, 34.0], [14.0, 45.0], [23.0, 47.0], [32.0, 41.0]],
        &[[54.0, 14.0], [49.0, 31.0], [45.0, 47.0], [41.0, 47.0]],
        &[[48.0, 31.0], [56.0, 29.0], [64.0, 30.0]],
        &[[68.0, 14.0], [64.0, 31.0], [60.0, 45.0], [65.0, 47.0], [70.0, 41.0]],
        &[[86.0, 31.0], [78.0, 30.0], [74.0, 39.0], [78.0, 46.0], [85.0, 42.0], [87.0, 31.0], [86.0, 46.0], [91.0, 43.0]],
        &[[107.0, 33.0], [101.0, 30.0], [95.0, 35.0], [94.0, 43.0], [99.0, 47.0], [107.0, 44.0]],
        &[[111.0, 31.0], [120.0, 30.0], [129.0, 31.0]],
        &[[121.0, 31.0], [118.0, 41.0], [116.0, 47.0], [122.0, 45.0]],
        &[[132.0, 31.0], [133.0, 44.0], [139.0, 43.0], [145.0, 31.0], [140.0, 52.0], [134.0, 60.0], [129.0, 57.0], [135.0, 51.0]],
        &[[150.0, 46.0], [154.0, 31.0], [161.0, 30.0], [166.0, 33.0], [163.0, 46.0], [168.0, 46.0], [171.0, 42.0]],
        &[[174.0, 31.0], [172.0, 45.0], [178.0, 46.0], [185.0, 31.0], [183.0, 45.0], [188.0, 46.0], [192.0, 42.0]],
        &[[193.0, 42.0], [201.0, 29.0], [207.0, 16.0], [203.0, 13.0], [198.0, 23.0], [194.0, 42.0], [200.0, 47.0], [207.0, 44.0], [207.0, 37.0], [200.0, 36.0]],
        &[[214.0, 31.0], [212.0, 45.0], [218.0, 46.0], [225.0, 31.0], [223.0, 45.0], [229.0, 46.0], [236.0, 31.0], [234.0, 45.0], [240.0, 46.0], [244.0, 42.0]],
        &[[248.0, 31.0], [246.0, 45.0], [252.0, 46.0], [259.0, 31.0], [257.0, 45.0], [262.0, 46.0], [266.0, 42.0]],
        &[[269.0, 46.0], [274.0, 32.0], [278.0, 45.0], [283.0, 46.0], [288.0, 32.0], [292.0, 45.0], [297.0, 46.0], [301.0, 41.0]],
    ];
    let mut out = if arrived { transform_strokes(line1_arrived, 26.0, -4.0, 1.0) } else { transform_strokes(line1, 18.0, -4.0, 1.0) };
    out.extend(transform_strokes(novym, 16.0, 46.0, 0.90));
    out.extend(year_strokes(year, 145.0, 59.0, 0.86, 21.5));
    out.extend(transform_strokes(godom, 242.0, 46.0, 0.90));
    out.push(smooth_curve(&[[36.0, 110.0], [140.0, 107.0], [244.0, 109.0], [324.0, 106.0]], 8));
    out
}

fn strokes_en(year: u16) -> Vec<Vec<Pt>> {
    let line1: &[&[Pt]] = &[
        &[[22.0, 14.0], [18.0, 32.0], [14.0, 50.0]],
        &[[17.0, 32.0], [26.0, 30.0], [34.0, 31.0]],
        &[[37.0, 14.0], [33.0, 32.0], [30.0, 49.0], [36.0, 48.0]],
        &[[52.0, 34.0], [44.0, 33.0], [40.0, 42.0], [44.0, 49.0], [51.0, 45.0], [53.0, 34.0], [52.0, 49.0], [57.0, 46.0]],
        &[[62.0, 33.0], [57.0, 63.0]],
        &[[62.0, 36.0], [69.0, 32.0], [74.0, 38.0], [71.0, 47.0], [63.0, 48.0]],
        &[[80.0, 33.0], [75.0, 63.0]],
        &[[80.0, 36.0], [87.0, 32.0], [92.0, 38.0], [89.0, 47.0], [81.0, 48.0]],
        &[[98.0, 33.0], [99.0, 47.0], [105.0, 46.0], [111.0, 33.0], [106.0, 56.0], [100.0, 65.0], [95.0, 62.0]],
        &[[128.0, 49.0], [134.0, 16.0], [145.0, 48.0], [151.0, 16.0]],
        &[[155.0, 42.0], [164.0, 39.0], [166.0, 33.0], [159.0, 32.0], [155.0, 41.0], [159.0, 49.0], [168.0, 47.0]],
        &[[173.0, 33.0], [176.0, 48.0], [183.0, 37.0], [188.0, 48.0], [195.0, 33.0]],
        &[[213.0, 16.0], [220.0, 33.0], [231.0, 16.0], [220.0, 35.0], [216.0, 50.0]],
        &[[232.0, 42.0], [241.0, 39.0], [243.0, 33.0], [236.0, 32.0], [232.0, 41.0], [236.0, 49.0], [245.0, 47.0]],
        &[[261.0, 34.0], [253.0, 33.0], [249.0, 42.0], [253.0, 49.0], [260.0, 45.0], [262.0, 34.0], [261.0, 49.0], [266.0, 46.0]],
        &[[271.0, 49.0], [274.0, 33.0], [276.0, 36.0], [283.0, 32.0], [287.0, 35.0]],
    ];
    let bang: &[&[Pt]] = &[&[[244.0, 62.0], [241.0, 78.0], [239.0, 89.0]], &[[237.5, 96.5], [239.0, 96.5]]];

    let mut out = shift_strokes(line1, 30.0, -4.0);
    out.extend(year_strokes(year, 120.0, 60.0, 1.06, 28.0));
    out.extend(shift_strokes(bang, 0.0, 0.0));
    out.push(smooth_curve(&[[112.0, 108.0], [176.0, 105.0], [244.0, 106.0]], 8));
    out
}

fn poly_len(pts: &[Pt]) -> f32 {
    pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
}

#[allow(clippy::too_many_arguments)]
fn handwritten_shape(lang: Lang, year: u16, arrived: bool, w: f32, h: f32, prog: f32, ink: Color, glow_col: Color, light: bool) -> Shape {
    let strokes = match lang {
        Lang::Ru => strokes_ru(year, arrived),
        Lang::En => strokes_en(year),
    };
    let sx = w / 360.0;
    let sy = h / 116.0;
    let total: f32 = strokes.iter().map(|s| poly_len(s).max(1.0)).sum();
    let target = (prog.clamp(0.0, 1.0)) * total;

    let mut shape = Shape::new();
    let mut acc = 0.0f32;
    let mut pen_tip: Option<Pt> = None;

    for (idx, stroke) in strokes.iter().enumerate() {
        let len = poly_len(stroke).max(1.0);
        let is_flourish = idx + 1 == strokes.len();
        let sw = if is_flourish { 1.75 } else { 2.95 } * sx.min(sy).clamp(0.75, 1.35);

        if acc >= target {
            break;
        }
        let take = (target - acc).min(len);
        let mut drawn: Vec<Pt> = Vec::with_capacity(stroke.len());
        let mut walked = 0.0f32;
        drawn.push([stroke[0][0] * sx, stroke[0][1] * sy]);
        for seg in stroke.windows(2) {
            let d = (seg[1][0] - seg[0][0]).hypot(seg[1][1] - seg[0][1]);
            if walked + d <= take || d < 1e-4 {
                drawn.push([seg[1][0] * sx, seg[1][1] * sy]);
                walked += d;
            } else {
                let f = ((take - walked) / d).clamp(0.0, 1.0);
                let px = (seg[0][0] + (seg[1][0] - seg[0][0]) * f) * sx;
                let py = (seg[0][1] + (seg[1][1] - seg[0][1]) * f) * sy;
                drawn.push([px, py]);
                pen_tip = Some([px, py]);
                break;
            }
        }
        if drawn.len() >= 2 {
            let ao_wide: Vec<Pt> = drawn.iter().map(|p| [p[0], p[1] + 3.0]).collect();
            let ao_tight: Vec<Pt> = drawn.iter().map(|p| [p[0], p[1] + 1.3]).collect();
            let rim: Vec<Pt> = drawn.iter().map(|p| [p[0] - 0.35, p[1] - 0.55]).collect();
            let ao_col_w = if light { th::rgba(0x0b2240, 0.14) } else { th::rgba(0x020814, 0.36) };
            let ao_col_t = if light { th::rgba(0x0b2240, 0.22) } else { th::rgba(0x040d1e, 0.52) };
            let rim_col = if light { th::rgba(0xffffff, 0.55) } else { th::rgba(0xffffff, 0.72) };
            shape = shape
                .stroke_with(ao_wide, false, sw * 2.15, LineCap::Round, ao_col_w)
                .stroke_with(ao_tight, false, sw * 1.32, LineCap::Round, ao_col_t)
                .stroke_with(drawn.clone(), false, sw * 1.85, LineCap::Round, glow_col)
                .stroke_with(drawn, false, sw, LineCap::Round, ink)
                .stroke_with(rim, false, sw * 0.42, LineCap::Round, rim_col);
        }
        acc += len;
    }

    if prog > 0.01
        && prog < 0.995
        && let Some(tip) = pen_tip
    {
        shape = shape.fill(circle_pts(tip, 7.5, 16), th::rgba(0x9ed8ff, 0.28)).fill(circle_pts(tip, 3.4, 12), th::rgba(0xf4fbff, 0.92));
    }
    shape
}

fn draw_pine_bough(mut shape: Shape, origin: Pt, angle: f32, length: f32, flip: f32, ornament: Option<(f32, Color)>) -> Shape {
    let dir = [angle.cos(), angle.sin()];
    let perp = [-dir[1], dir[0]];
    let end = [origin[0] + dir[0] * length, origin[1] + dir[1] * length];

    let dark_pine = th::rgb(0x143b28);
    let mid_pine = th::rgb(0x1f5c3e);
    let tip_pine = th::rgb(0x3a845d);
    let frost_tip = th::rgba(0xc8ecff, 0.52);

    shape = shape.line(origin, end, 2.6, LineCap::Round, th::rgb(0x3d2b1f));

    let pairs = 13;
    for i in 1..=pairs {
        let f = i as f32 / pairs as f32;
        let base = [origin[0] + dir[0] * (length * f), origin[1] + dir[1] * (length * f)];
        let taper = (1.0 - (f - 0.35).abs() * 0.9).clamp(0.35, 1.0);
        let nlen = length * 0.34 * taper;
        for &side in &[-1.0f32, 1.0f32] {
            let s = side * flip;
            let spread = 0.58 + 0.14 * ((i as f32 * 1.7).sin());
            let tip = [base[0] + (dir[0] * 0.68 + perp[0] * s * spread) * nlen, base[1] + (dir[1] * 0.68 + perp[1] * s * spread) * nlen];
            let col = if i % 3 == 0 {
                tip_pine
            } else if i % 2 == 0 {
                mid_pine
            } else {
                dark_pine
            };
            shape = shape.line(base, tip, 1.75, LineCap::Round, col);
            if i % 4 == 0 {
                let frost_start = [base[0] + (tip[0] - base[0]) * 0.62, base[1] + (tip[1] - base[1]) * 0.62];
                shape = shape.line(frost_start, tip, 1.15, LineCap::Round, frost_tip);
            }
        }
    }

    if let Some((at_frac, ball_col)) = ornament {
        let c = [origin[0] + dir[0] * (length * at_frac) + perp[0] * flip * 7.0, origin[1] + dir[1] * (length * at_frac) + perp[1] * flip * 7.0];
        let r = 7.2;
        shape = shape
            .fill(circle_pts([c[0], c[1] + 1.5], r + 1.2, 18), th::rgba(0x000000, 0.32))
            .fill(circle_pts(c, r, 20), ball_col)
            .fill(circle_pts([c[0] - r * 0.30, c[1] - r * 0.32], r * 0.32, 12), th::rgba(0xffffff, 0.62))
            .fill(circle_pts([c[0], c[1] - r - 0.8], 2.0, 10), th::rgb(0xd4eafc));
    }

    shape
}

fn festive_decor_shape(w: f32, h: f32, pad_x: f32, pad_y: f32, t: f32, scale: f32) -> Shape {
    let mut shape = Shape::new();
    let card_l = pad_x;
    let card_r = w - pad_x;
    let card_t = pad_y;
    let card_b = h - pad_y;
    let card_w = card_r - card_l;

    let wire_col = th::rgba(0x1f3629, 0.85);
    let mid_x = card_l + card_w * 0.5;
    let left_arc = smooth_curve(&[[card_l + 18.0, card_t + 6.0], [card_l + card_w * 0.25, card_t + 26.0], [mid_x, card_t + 7.0]], 12);
    let right_arc = smooth_curve(&[[mid_x, card_t + 7.0], [card_l + card_w * 0.75, card_t + 26.0], [card_r - 18.0, card_t + 6.0]], 12);
    shape = shape.stroke_with(left_arc.clone(), false, 1.5, LineCap::Round, wire_col).stroke_with(right_arc.clone(), false, 1.5, LineCap::Round, wire_col);

    let bulb_colors = [th::rgb(0xeaf6ff), th::rgb(0x7cd4ff), th::rgb(0x66eee8), th::rgb(0xb8a0ff), th::rgb(0xc8e4ff)];

    let mut all_arc = left_arc;
    all_arc.extend(right_arc.into_iter().skip(1));
    let bulbs = 11usize;
    for b in 0..bulbs {
        let frac = (b as f32 + 0.5) / bulbs as f32;
        let idx = ((frac * (all_arc.len() - 1) as f32).round() as usize).min(all_arc.len() - 1);
        let p = all_arc[idx];
        let bc = bulb_colors[b % bulb_colors.len()];
        let twinkle = 0.62 + 0.38 * (t * 2.6 + b as f32 * 1.15).sin();
        let bulb_c = [p[0], p[1] + 4.5];
        shape = shape
            .line(p, [p[0], p[1] + 2.5], 1.6, LineCap::Round, th::rgb(0x2d4a3a))
            .fill(circle_pts(bulb_c, 11.5 * twinkle, 16), th::fade(bc, 0.16 * twinkle))
            .fill(circle_pts(bulb_c, 6.2 * twinkle, 14), th::fade(bc, 0.38 * twinkle))
            .fill(circle_pts(bulb_c, 3.3, 12), bc)
            .fill(circle_pts([bulb_c[0] - 0.8, bulb_c[1] - 0.9], 1.2, 8), th::rgba(0xffffff, 0.82 * twinkle));
    }

    shape = draw_pine_bough(shape, [card_l + 6.0 * scale, card_t + 8.0 * scale], 0.36, 62.0 * scale, 1.0, Some((0.52, th::rgb(0xe04856))));
    shape = draw_pine_bough(shape, [card_l + 2.0 * scale, card_t + 16.0 * scale], 1.18, 52.0 * scale, -1.0, None);
    shape = draw_pine_bough(shape, [card_r - 6.0 * scale, card_t + 8.0 * scale], std::f32::consts::PI - 0.38, 60.0 * scale, -1.0, Some((0.50, th::rgb(0xd8f0ff))));
    shape = draw_pine_bough(shape, [card_r - 2.0 * scale, card_t + 18.0 * scale], std::f32::consts::PI - 1.20, 48.0 * scale, 1.0, None);
    shape = draw_pine_bough(shape, [card_r - 4.0 * scale, card_b - 10.0 * scale], -std::f32::consts::PI + 0.42, 62.0 * scale, 1.0, Some((0.46, th::rgb(0x63c2ff))));
    shape = draw_pine_bough(shape, [card_r - 12.0 * scale, card_b - 4.0 * scale], -std::f32::consts::FRAC_PI_2 - 0.35, 44.0 * scale, -1.0, None);
    shape = draw_pine_bough(shape, [card_l + 6.0 * scale, card_b - 8.0 * scale], -0.42, 48.0 * scale, -1.0, None);
    let berry_col = th::rgb(0xe64855);
    shape = shape
        .fill(circle_pts([card_l + 18.0, card_b - 12.0], 3.1, 10), berry_col)
        .fill(circle_pts([card_l + 24.0, card_b - 9.0], 2.8, 10), berry_col)
        .fill(circle_pts([card_l + 21.0, card_b - 16.0], 2.7, 10), berry_col);

    shape
}

pub(super) fn view(s: &State, w: f32, h: f32) -> El {
    let p = s.new_year_pop.t;
    let alpha = p.clamp(0.0, 1.0);
    if alpha <= 0.002 {
        return el().key("ny-host").absolute(0.0, 0.0).size(0.0, 0.0);
    }
    let lang = s.lang;
    let light = th::light();
    let mobile = kit::is_mobile();
    let year = if s.new_year_year > 0 { s.new_year_year } else { crate::core::calendar::upcoming_new_year() };
    let card_w = if mobile { (w - 36.0).clamp(260.0, 368.0) } else { (w - 72.0).clamp(360.0, 492.0) };
    let card_h = if mobile { (h - kit::safe_top() - kit::safe_bottom() - 80.0).clamp(296.0, 344.0) } else { 328.0 };
    let pad_x = if mobile { 14.0 } else { 26.0 };
    let pad_y = if mobile { 16.0 } else { 22.0 };
    let decor_scale = if mobile { 0.78 } else { 1.0 };
    let stage_w = card_w + pad_x * 2.0;
    let stage_h = card_h + pad_y * 2.0;
    let r = 24.0;
    let scale = (0.90 + 0.10 * p).clamp(0.88, 1.03);
    let dy = (1.0 - p) * 18.0;

    let elapsed = (s.now - s.new_year_born).max(0.0) as f32;
    let write_prog = if s.settings.reduce_motion {
        1.0
    } else {
        let raw = ((elapsed - 0.10) / 2.45).clamp(0.0, 1.0);
        1.0 - (1.0 - raw).powf(1.65)
    };
    let twinkle_t = if s.settings.reduce_motion { 0.8 } else { elapsed };

    let script_col = if light { th::rgb(0x163b63) } else { th::rgb(0xeef8ff) };
    let script_glow = if light { th::rgba(0x4ea3e0, 0.18) } else { th::rgba(0x9cd8ff, 0.22) };
    let ice = if light { th::rgb(0x2e7fc2) } else { th::rgb(0x9bd6ff) };

    let card_bg = if fx::glass_enabled() {
        kit::glass_alpha(Glass::Card, r, alpha).fx_data([1.0 - alpha, 0.0, 0.0, 1.0])
    } else {
        el().key("ny-card-bg")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(r)
            .continuous_corners()
            .linear_gradient(
                2.2,
                if light {
                    [(0.0, th::rgba(0xe3f3ff, 0.96)), (0.5, th::rgba(0xf4faff, 0.96)), (1.0, th::rgba(0xd4ecff, 0.96))]
                } else {
                    [(0.0, th::rgba(0x13243b, 0.95)), (0.5, th::rgba(0x0f1a2b, 0.95)), (1.0, th::rgba(0x172b45, 0.95))]
                },
            )
            .transition(Transition::none())
            .motion(rune::Spring::NONE)
    };

    let hw_w = (card_w - 44.0).clamp(220.0, 386.0);
    let hw_h = hw_w * (116.0 / 360.0);
    let handwritten = canvas(handwritten_shape(lang, year, s.new_year_arrived, hw_w, hw_h, write_prog, script_col, script_glow, light)).key("ny-handwritten").w(hw_w).h(hw_h);

    let body_px = if mobile { 40.0 } else { 56.0 };
    let body = label(S::NewYearBody.get(lang), TextStyle::new(13.8, 430.0).family(th::SANS).lh(20.5), if light { th::rgba(0x12263f, 0.86) } else { th::rgba(0xdeeeff, 0.86) })
        .wrap()
        .align(Align::Center)
        .w(card_w - body_px);

    let cheers = if s.new_year_arrived { S::NewYearCheers.get(lang) } else { S::NewYearCheersUpcoming.get(lang) };
    let ice_btn_sheen = el().absolute(14.0, 1.0).w_full().h(1.2).fill(th::rgba(0xffffff, if light { 0.42 } else { 0.50 }));
    let btn = row()
        .key("ny-dismiss")
        .role("button")
        .label(cheers)
        .h(44.0)
        .px(30.0)
        .radius(22.0)
        .continuous_corners()
        .clip_rounded(22.0)
        .center()
        .cursor(Cursor::Pointer)
        .linear_gradient(
            2.35,
            if light {
                [(0.0, th::rgba(0x2467a8, 0.90)), (0.5, th::rgba(0x174d82, 0.94)), (1.0, th::rgba(0x1f5c96, 0.90))]
            } else {
                [(0.0, th::rgba(0xdcf3ff, 0.30)), (0.48, th::rgba(0x9bd6ff, 0.19)), (1.0, th::rgba(0x78c2ff, 0.28))]
            },
        )
        .border(1.2, th::rgba(if light { 0x9cd4ff } else { 0xe4f5ff }, if light { 0.48 } else { 0.58 }))
        .shadow(0.0, 10.0, th::rgba(0x020a18, if light { 0.22 } else { 0.46 }))
        .hov(th::rgba(0xdaf2ff, if light { 0.20 } else { 0.36 }))
        .glow_press(22.0)
        .on_press(|s: &mut State| s.enter_new_year())
        .child(ice_btn_sheen)
        .child(label(cheers, TextStyle::new(14.2, 620.0).family(th::SANS).lh(16.0), th::rgb(0xf4fbff)));

    let sig = label("by orphytype", TextStyle::new(11.5, 500.0).family(th::SANS).lh(15.0).tracking(0.06), th::fade(th::text3(), 0.82));

    let content = col()
        .w_full()
        .h_full()
        .px(if mobile { 20.0 } else { 28.0 })
        .pt(if mobile { 32.0 } else { 36.0 })
        .pb(18.0)
        .gap(10.0)
        .items_center()
        .child(handwritten)
        .child(body.mt(4.0))
        .child(el().grow(1.0))
        .child(btn)
        .child(sig.mt(2.0));

    let card = el()
        .key("ny-card")
        .absolute(pad_x, pad_y)
        .w(card_w)
        .h(card_h)
        .radius(r)
        .continuous_corners()
        .clip_rounded(r)
        .border(1.2, th::fade(ice, if light { 0.48 } else { 0.36 }))
        .shadow(18.0, 46.0, th::rgba(0x000000, 0.56 * alpha))
        .on_press(|_s: &mut State| {})
        .child(card_bg)
        .child(content);

    let decor = canvas(festive_decor_shape(stage_w, stage_h, pad_x, pad_y, twinkle_t, decor_scale)).key("ny-decor").absolute(0.0, 0.0).w(stage_w).h(stage_h);

    let stage =
        el().key("ny-stage").w(stage_w).h(stage_h).offset(0.0, dy).scale(scale).opacity(alpha).transition(Transition::none()).motion(rune::Spring::NONE).child(card).child(decor);

    let snap = kit::snapshot().key("ny-snap");
    let blur_scrim = fx::veil_slot(el().key("ny-blur").absolute(0.0, 0.0).w(w).h(h).transition(Transition::none()).motion(rune::Spring::NONE), [-alpha, 0.0, 72.0, 0.50]);
    let scrim = el().key("ny-scrim").absolute(0.0, 0.0).w(w).h(h).fill(th::rgba(0x03060f, 0.44 * alpha)).on_press(|s: &mut State| s.dismiss_new_year_greeting());

    let fireworks = kit::snow_overlay(s, alpha, if s.winter_active() { 1.0 } else { 0.85 });

    el().key("ny-host")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .child(snap)
        .child(blur_scrim)
        .child(scrim)
        .child(fireworks)
        .child(row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(stage))
}
