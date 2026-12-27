use rune::{LineCap, Shape};

use crate::theme as th;

pub fn draw_crystal_star(mut shape: Shape, center: [f32; 2], reach: f32, alpha: f32) -> Shape {
    let [cx, cy] = center;
    let notch = reach * 0.305;
    let crown_r = reach * 0.48;
    let crown_n = notch * 0.56;

    let tips = [[cx, cy - reach], [cx + reach, cy], [cx, cy + reach], [cx - reach, cy]];
    let notches = [[cx + notch, cy - notch], [cx + notch, cy + notch], [cx - notch, cy + notch], [cx - notch, cy - notch]];

    // 8 logical cut-crystal facets around the star
    let facet_cols = [
        th::rgba(0xf6f8fc, alpha),
        th::rgba(0xbac7dc, alpha),
        th::rgba(0xe3eaf5, alpha),
        th::rgba(0x93a3bd, alpha),
        th::rgba(0xc8d2e3, alpha),
        th::rgba(0x7d8da8, alpha),
        th::rgba(0xabb8ce, alpha),
        th::rgba(0xeaeff8, alpha),
    ];
    for i in 0..4 {
        let tip = tips[i];
        let n_prev = notches[(i + 3) % 4];
        let n_next = notches[i];
        shape = shape.fill(vec![center, n_prev, tip], facet_cols[i * 2]).fill(vec![center, tip, n_next], facet_cols[i * 2 + 1]);
    }

    // Subtle vertical fluted-glass ridge glints inside the star envelope
    let flutes = 9;
    let half_w = reach * 0.84;
    for f in 0..flutes {
        let u = (f as f32 / (flutes - 1) as f32) * 2.0 - 1.0;
        let fx = cx + u * half_w;
        let ax = (fx - cx).abs();
        let max_y = if ax <= notch { reach - (reach - notch) * (ax / notch) } else { notch * ((reach - ax) / (reach - notch)).max(0.0) };
        if max_y > reach * 0.08 {
            let stroke = (reach * 0.022).max(0.75);
            shape = shape.line([fx, cy - max_y * 0.92], [fx, cy + max_y * 0.92], stroke, LineCap::Round, th::rgba(0x0b0e16, 0.14 * alpha)).line(
                [fx + stroke * 1.1, cy - max_y * 0.88],
                [fx + stroke * 1.1, cy + max_y * 0.88],
                stroke * 0.85,
                LineCap::Round,
                th::rgba(0xffffff, 0.18 * alpha),
            );
        }
    }

    // Raised luminous inner diamond crown
    let crown = vec![
        [cx, cy - crown_r],
        [cx + crown_n, cy - crown_n],
        [cx + crown_r, cy],
        [cx + crown_n, cy + crown_n],
        [cx, cy + crown_r],
        [cx - crown_n, cy + crown_n],
        [cx - crown_r, cy],
        [cx - crown_n, cy - crown_n],
    ];
    let inner_core = vec![
        [cx, cy - crown_r * 0.56],
        [cx + crown_n * 0.56, cy - crown_n * 0.56],
        [cx + crown_r * 0.56, cy],
        [cx + crown_n * 0.56, cy + crown_n * 0.56],
        [cx, cy + crown_r * 0.56],
        [cx - crown_n * 0.56, cy + crown_n * 0.56],
        [cx - crown_r * 0.56, cy],
        [cx - crown_n * 0.56, cy - crown_n * 0.56],
    ];
    shape = shape.fill(crown, th::rgba(0xeef4ff, 0.48 * alpha)).fill(inner_core, th::rgba(0xffffff, 0.86 * alpha));

    // Delicate specular rim outline
    let outline = vec![tips[0], notches[0], tips[1], notches[1], tips[2], notches[2], tips[3], notches[3]];
    shape.stroke_with(outline, true, (reach * 0.032).max(0.8), LineCap::Round, th::rgba(0xffffff, 0.42 * alpha))
}
