use std::f32::consts::TAU;

use rune::{Color, LineCap, Shape};

use crate::theme as th;

pub type Pt = [f32; 2];

pub fn circle_pts(c: Pt, r: f32, segs: usize) -> Vec<Pt> {
    (0..segs)
        .map(|i| {
            let a = TAU * i as f32 / segs as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn hash_f(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x & 0xffff) as f32 / 65535.0
}

fn quad_pt(p0: Pt, p1: Pt, p2: Pt, t: f32) -> Pt {
    let mt = 1.0 - t;
    [mt * mt * p0[0] + 2.0 * mt * t * p1[0] + t * t * p2[0], mt * mt * p0[1] + 2.0 * mt * t * p1[1] + t * t * p2[1]]
}

fn quad_tangent(p0: Pt, p1: Pt, p2: Pt, t: f32) -> Pt {
    let dx = 2.0 * (1.0 - t) * (p1[0] - p0[0]) + 2.0 * t * (p2[0] - p1[0]);
    let dy = 2.0 * (1.0 - t) * (p1[1] - p0[1]) + 2.0 * t * (p2[1] - p1[1]);
    let l = dx.hypot(dy).max(1e-4);
    [dx / l, dy / l]
}

#[allow(clippy::too_many_arguments)]
fn draw_twig(mut shape: Shape, origin: Pt, angle: f32, length: f32, curve: f32, scale: f32, depth: f32, seed: u32) -> Shape {
    let dir = [angle.cos(), angle.sin()];
    let perp = [-dir[1], dir[0]];
    let end = [origin[0] + dir[0] * length, origin[1] + dir[1] * length];
    let ctrl = [origin[0] + dir[0] * (length * 0.52) + perp[0] * (length * curve), origin[1] + dir[1] * (length * 0.52) + perp[1] * (length * curve)];

    let a_mul = (0.72 + 0.28 * depth).clamp(0.45, 1.0);
    let dark_pine = th::rgba(0x0b2518, 0.96 * a_mul);
    let deep_pine = th::rgba(0x113825, 0.96 * a_mul);
    let mid_pine = th::rgba(0x1b5438, 0.95 * a_mul);
    let sage_pine = th::rgba(0x2d7751, 0.92 * a_mul);
    let hi_pine = th::rgba(0x439669, 0.84 * a_mul);
    let frost_tip = th::rgba(0xd9f0ff, 0.44 * a_mul);
    let stem_col = th::rgba(0x362419, 0.92 * a_mul);

    let pairs = ((length / (7.4 * scale.max(0.55))).round() as usize).clamp(7, 22);

    for i in 1..=pairs {
        let f = i as f32 / (pairs as f32 + 0.5);
        let base = quad_pt(origin, ctrl, end, f);
        let tan = quad_tangent(origin, ctrl, end, f);
        let nrm = [-tan[1], tan[0]];
        let taper = (1.0 - (f - 0.30).abs() * 0.85).clamp(0.32, 1.0);
        for (si, &side) in [-1.0f32, 1.0f32].iter().enumerate() {
            let h = hash_f(seed.wrapping_add((i * 19 + si * 7) as u32));
            let nlen = (16.0 + 7.0 * h) * scale * taper;
            let spread = 0.72 + 0.22 * h;
            let fwd = 0.50 + 0.16 * hash_f(seed.wrapping_add((i * 31 + si * 11) as u32));
            let tip = [base[0] + (tan[0] * fwd + nrm[0] * side * spread) * nlen, base[1] + (tan[1] * fwd + nrm[1] * side * spread) * nlen];
            shape = shape.line(base, tip, 2.05 * scale, LineCap::Round, if (i + si).is_multiple_of(2) { dark_pine } else { deep_pine });
        }
    }

    let stem_pts = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| quad_pt(origin, ctrl, end, t)).to_vec();
    shape = shape.stroke_with(stem_pts, false, (2.4 * scale).max(1.2), LineCap::Round, stem_col);

    for i in 1..=pairs {
        let f = i as f32 / (pairs as f32 + 0.3);
        let base = quad_pt(origin, ctrl, end, f);
        let tan = quad_tangent(origin, ctrl, end, f);
        let nrm = [-tan[1], tan[0]];
        let taper = (1.0 - (f - 0.34).abs() * 0.90).clamp(0.30, 1.0);
        for (si, &side) in [-1.0f32, 1.0f32].iter().enumerate() {
            let h1 = hash_f(seed.wrapping_add((i * 43 + si * 13 + 3) as u32));
            let h2 = hash_f(seed.wrapping_add((i * 61 + si * 17 + 9) as u32));
            let nlen = (14.5 + 8.5 * h1) * scale * taper;
            let spread = 0.44 + 0.28 * h2;
            let fwd = 0.70 + 0.20 * h1;
            let tip = [base[0] + (tan[0] * fwd + nrm[0] * side * spread) * nlen, base[1] + (tan[1] * fwd + nrm[1] * side * spread) * nlen];
            let col = if h2 > 0.74 {
                hi_pine
            } else if h2 > 0.38 {
                sage_pine
            } else {
                mid_pine
            };
            shape = shape.line(base, tip, (1.55 * scale).max(0.95), LineCap::Round, col);
            if h1 > 0.66 && depth > 0.55 {
                let fs = [base[0] + (tip[0] - base[0]) * 0.62, base[1] + (tip[1] - base[1]) * 0.62];
                shape = shape.line(fs, tip, (1.05 * scale).max(0.7), LineCap::Round, frost_tip);
            }
        }
    }

    let end_tan = quad_tangent(origin, ctrl, end, 1.0);
    let end_nrm = [-end_tan[1], end_tan[0]];
    for (k, &fan) in [-0.55f32, -0.24, 0.0, 0.24, 0.55].iter().enumerate() {
        let flen = (9.5 - fan.abs() * 3.5) * scale;
        let tip = [end[0] + (end_tan[0] * 0.94 + end_nrm[0] * fan) * flen, end[1] + (end_tan[1] * 0.94 + end_nrm[1] * fan) * flen];
        shape = shape.line(end, tip, (1.35 * scale).max(0.85), LineCap::Round, if k == 2 { hi_pine } else { sage_pine });
    }

    shape
}

pub fn draw_pinecone(mut shape: Shape, center: Pt, angle: f32, scale: f32) -> Shape {
    let dir = [angle.cos(), angle.sin()];
    let perp = [-dir[1], dir[0]];
    let dark = th::rgba(0x3a2315, 0.96);
    let mid = th::rgba(0x5b3822, 0.95);
    let hi = th::rgba(0x805437, 0.90);
    let frost = th::rgba(0xdaf0ff, 0.48);

    for row in 0..4 {
        let f = row as f32 / 3.0;
        let along = (f - 0.5) * 12.0 * scale;
        let width = (1.0 - (f - 0.42).abs() * 1.15).clamp(0.35, 1.0) * 5.2 * scale;
        let base = [center[0] + dir[0] * along, center[1] + dir[1] * along];
        shape = shape.fill(circle_pts(base, width * 0.72, 8), dark);
        for &side in &[-1.0f32, 1.0f32] {
            let p = [base[0] + perp[0] * side * width * 0.45, base[1] + perp[1] * side * width * 0.45];
            shape = shape.fill(circle_pts(p, width * 0.48, 8), if row % 2 == 0 { mid } else { hi });
        }
        if row <= 1 {
            let snow_p = [base[0] - perp[0] * width * 0.15, base[1] - 1.2 * scale];
            shape = shape.fill(circle_pts(snow_p, width * 0.28, 6), frost);
        }
    }
    shape
}

pub fn draw_berries(mut shape: Shape, center: Pt, scale: f32) -> Shape {
    let berry = th::rgb(0xd93c4c);
    let dark = th::rgba(0x5c111b, 0.42);
    let spec = th::rgba(0xffffff, 0.68);
    for (ox, oy, r) in [(-3.4, 1.8, 3.1), (3.0, 2.2, 2.8), (0.2, -2.6, 2.9)] {
        let c = [center[0] + ox * scale, center[1] + oy * scale];
        let rr = r * scale;
        shape = shape
            .fill(circle_pts([c[0], c[1] + 0.9 * scale], rr, 8), dark)
            .fill(circle_pts(c, rr, 10), berry)
            .fill(circle_pts([c[0] - rr * 0.30, c[1] - rr * 0.30], rr * 0.28, 6), spec);
    }
    shape
}

#[allow(clippy::too_many_arguments)]
pub fn draw_spruce_bough(mut shape: Shape, origin: Pt, angle_rad: f32, length: f32, curve: f32, scale: f32, depth: f32, seed: u32) -> Shape {
    let dir = [angle_rad.cos(), angle_rad.sin()];
    let perp = [-dir[1], dir[0]];
    let end = [origin[0] + dir[0] * length, origin[1] + dir[1] * length];
    let ctrl = [origin[0] + dir[0] * (length * 0.52) + perp[0] * (length * curve), origin[1] + dir[1] * (length * 0.52) + perp[1] * (length * curve)];

    let sub_specs: [(f32, f32, f32); 4] = [(0.24, 1.0, 0.52), (0.38, -1.0, 0.48), (0.58, 1.0, 0.40), (0.72, -1.0, 0.32)];
    for (idx, (frac, side, len_mul)) in sub_specs.iter().enumerate() {
        let sub_len = length * len_mul;
        if sub_len < 22.0 * scale {
            continue;
        }
        let base = quad_pt(origin, ctrl, end, *frac);
        let tan = quad_tangent(origin, ctrl, end, *frac);
        let base_ang = tan[1].atan2(tan[0]);
        let h = hash_f(seed.wrapping_add((idx * 97 + 15) as u32));
        let fork = (0.46 + 0.16 * h) * side;
        shape = draw_twig(shape, base, base_ang + fork, sub_len, curve * 0.65 - side * 0.06, scale * 0.86, depth * 0.92, seed.wrapping_add((idx as u32 + 1) * 131));
    }

    draw_twig(shape, origin, angle_rad, length, curve, scale, depth, seed)
}

pub fn viewport_pine_frame(mut shape: Shape, w: f32, h: f32, t: f32, sc: f32, show_side_sprigs: bool) -> Shape {
    let sway = |phase: f32, amp: f32| (t * 0.82 + phase).sin() * amp;

    shape = draw_spruce_bough(shape, [-18.0, -10.0], 0.34 + sway(0.2, 0.022), 186.0 * sc, 0.10, sc * 1.08, 0.62, 11);
    shape = draw_spruce_bough(shape, [-12.0, 26.0], 0.78 + sway(1.1, 0.025), 156.0 * sc, 0.08, sc * 0.98, 0.86, 23);
    shape = draw_spruce_bough(shape, [42.0 * sc, -16.0], 1.18 + sway(2.3, 0.020), 118.0 * sc, -0.07, sc * 0.88, 1.0, 37);
    shape = draw_pinecone(shape, [52.0 * sc, 34.0 * sc], 0.62, sc * 1.05);
    shape = draw_berries(shape, [22.0 * sc, 54.0 * sc], sc * 0.95);

    shape = draw_spruce_bough(shape, [w + 18.0, -10.0], std::f32::consts::PI - 0.34 + sway(0.7, 0.022), 186.0 * sc, -0.10, sc * 1.08, 0.62, 47);
    shape = draw_spruce_bough(shape, [w + 12.0, 26.0], std::f32::consts::PI - 0.78 + sway(1.9, 0.025), 156.0 * sc, -0.08, sc * 0.98, 0.86, 59);
    shape = draw_spruce_bough(shape, [w - 42.0 * sc, -16.0], std::f32::consts::PI - 1.18 + sway(2.9, 0.020), 118.0 * sc, 0.07, sc * 0.88, 1.0, 71);
    shape = draw_pinecone(shape, [w - 52.0 * sc, 34.0 * sc], std::f32::consts::PI - 0.62, sc * 1.05);
    shape = draw_berries(shape, [w - 22.0 * sc, 54.0 * sc], sc * 0.95);

    shape = draw_spruce_bough(shape, [-18.0, h + 14.0], -0.36 + sway(0.5, 0.020), 192.0 * sc, -0.09, sc * 1.10, 0.64, 83);
    shape = draw_spruce_bough(shape, [-14.0, h - 24.0], -0.86 + sway(1.6, 0.024), 152.0 * sc, -0.07, sc * 0.98, 0.88, 97);
    shape = draw_spruce_bough(shape, [46.0 * sc, h + 16.0], -1.24 + sway(2.5, 0.018), 116.0 * sc, 0.08, sc * 0.88, 1.0, 109);
    shape = draw_pinecone(shape, [58.0 * sc, h - 32.0 * sc], -0.58, sc * 1.05);
    shape = draw_berries(shape, [24.0 * sc, h - 54.0 * sc], sc * 0.95);

    shape = draw_spruce_bough(shape, [w + 18.0, h + 14.0], -std::f32::consts::PI + 0.36 + sway(1.2, 0.020), 192.0 * sc, 0.09, sc * 1.10, 0.64, 127);
    shape = draw_spruce_bough(shape, [w + 14.0, h - 24.0], -std::f32::consts::PI + 0.86 + sway(2.2, 0.024), 152.0 * sc, 0.07, sc * 0.98, 0.88, 139);
    shape = draw_spruce_bough(shape, [w - 46.0 * sc, h + 16.0], -std::f32::consts::PI + 1.24 + sway(3.1, 0.018), 116.0 * sc, -0.08, sc * 0.88, 1.0, 149);
    shape = draw_pinecone(shape, [w - 58.0 * sc, h - 32.0 * sc], -std::f32::consts::PI + 0.58, sc * 1.05);
    shape = draw_berries(shape, [w - 24.0 * sc, h - 54.0 * sc], sc * 0.95);

    if show_side_sprigs && w >= 720.0 {
        shape = draw_spruce_bough(shape, [-16.0, h * 0.44], 0.16 + sway(0.9, 0.024), 112.0 * sc, 0.09, sc * 0.88, 0.72, 163);
        shape = draw_spruce_bough(shape, [-14.0, h * 0.60], -0.24 + sway(2.1, 0.022), 96.0 * sc, -0.08, sc * 0.82, 0.84, 173);

        shape = draw_spruce_bough(shape, [w + 16.0, h * 0.42], std::f32::consts::PI - 0.18 + sway(1.4, 0.024), 112.0 * sc, -0.09, sc * 0.88, 0.72, 181);
        shape = draw_spruce_bough(shape, [w + 14.0, h * 0.58], std::f32::consts::PI + 0.22 + sway(2.7, 0.022), 96.0 * sc, 0.08, sc * 0.82, 0.84, 193);

        shape = draw_spruce_bough(shape, [w * 0.34, -14.0], 1.28 + sway(0.4, 0.020), 78.0 * sc, 0.08, sc * 0.78, 0.76, 199);
        shape = draw_spruce_bough(shape, [w * 0.66, -14.0], std::f32::consts::PI - 1.28 + sway(1.7, 0.020), 78.0 * sc, -0.08, sc * 0.78, 0.76, 211);
        shape = draw_spruce_bough(shape, [w * 0.32, h + 14.0], -1.25 + sway(2.0, 0.020), 82.0 * sc, -0.08, sc * 0.80, 0.76, 223);
        shape = draw_spruce_bough(shape, [w * 0.68, h + 14.0], -std::f32::consts::PI + 1.25 + sway(3.3, 0.020), 82.0 * sc, 0.08, sc * 0.80, 0.76, 229);
    }

    shape
}

#[allow(clippy::too_many_arguments)]
pub fn draw_card_sprig(mut shape: Shape, origin: Pt, angle_rad: f32, length: f32, curve: f32, scale: f32, seed: u32, ornament: Option<(f32, Color)>) -> Shape {
    shape = draw_twig(shape, origin, angle_rad, length, curve, scale * 0.82, 0.96, seed);
    if let Some((at_frac, ball_col)) = ornament {
        let dir = [angle_rad.cos(), angle_rad.sin()];
        let perp = [-dir[1], dir[0]];
        let c = [origin[0] + dir[0] * (length * at_frac) + perp[0] * 5.0 * curve.signum(), origin[1] + dir[1] * (length * at_frac) + perp[1] * 5.0 * curve.signum()];
        let r = 6.4 * scale;
        shape = shape
            .fill(circle_pts([c[0], c[1] + 1.4], r + 1.0, 12), th::rgba(0x000000, 0.30))
            .fill(circle_pts(c, r, 14), ball_col)
            .fill(circle_pts([c[0] - r * 0.30, c[1] - r * 0.32], r * 0.30, 8), th::rgba(0xffffff, 0.64))
            .fill(circle_pts([c[0], c[1] - r - 0.7], 1.7 * scale, 8), th::rgb(0xd4eafc));
    }
    shape
}
