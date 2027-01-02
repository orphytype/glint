include!(concat!(env!("OUT_DIR"), "/srgb_lut.rs"));

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn linear_to_oklab(r: f32, g: f32, b: f32) -> [f32; 3] {
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s]
}

pub fn rgb_to_oklab(c: [f32; 3]) -> [f32; 3] {
    linear_to_oklab(to_linear(c[0]), to_linear(c[1]), to_linear(c[2]))
}

#[inline]
fn rgb8_to_oklab4(r: u8, g: u8, b: u8) -> [f32; 4] {
    let lab = linear_to_oklab(SRGB_TO_LIN[usize::from(r)], SRGB_TO_LIN[usize::from(g)], SRGB_TO_LIN[usize::from(b)]);
    [lab[0], lab[1], lab[2], 0.0]
}

fn oklab_to_linear([ll, a, b]: [f32; 3]) -> [f32; 3] {
    let l = (ll + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (ll - 0.105_561_35 * a - 0.063_854_17 * b).powi(3);
    let s = (ll - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_93 * s, -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s, -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s]
}

pub fn oklch_to_srgb(l: f32, c: f32, h_deg: f32) -> [f32; 3] {
    let h = h_deg.to_radians();
    let in_gamut = |c: f32| {
        let lin = oklab_to_linear([l, c * h.cos(), c * h.sin()]);
        lin.iter().all(|v| (-0.0005..=1.0005).contains(v))
    };
    let mut c = c.max(0.0);
    if !in_gamut(c) {
        let (mut lo, mut hi) = (0.0, c);
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            if in_gamut(mid) { lo = mid } else { hi = mid }
        }
        c = lo;
    }
    let lin = oklab_to_linear([l, c * h.cos(), c * h.sin()]);
    [to_srgb(lin[0]), to_srgb(lin[1]), to_srgb(lin[2])]
}

fn lch(lab: [f32; 3]) -> (f32, f32, f32) {
    (lab[0], lab[1].hypot(lab[2]), lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub colors: [[f32; 3]; 5],
    pub accent: [f32; 3],
    pub vibrance: f32,
    pub wave: [f32; 3],
}

fn hsl_hue(c: [f32; 3]) -> f32 {
    let (r, g, b) = (c[0], c[1], c[2]);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    if d < 1e-4 {
        return 0.0;
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h * 60.0
}

impl Palette {
    pub fn from_hue(hue: f32) -> Palette {
        let c = |l: f32, ch: f32, dh: f32| oklch_to_srgb(l, ch, hue + dh);
        let accent = c(0.72, 0.17, 0.0);
        Palette {
            colors: [c(0.22, 0.07, -18.0), c(0.38, 0.14, -8.0), c(0.58, 0.19, 0.0), c(0.70, 0.17, 38.0), c(0.82, 0.10, 62.0)],
            accent,
            vibrance: 0.7,
            wave: [hsl_hue(accent), 0.75, 0.55],
        }
    }

    pub fn idle() -> Palette {
        Palette::from_hue(292.0)
    }

    pub fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Palette {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || rgba.len() < w * h * 4 {
            return Palette::idle();
        }
        let step = (((w * h) as f32 / 1024.0).sqrt().ceil() as usize).max(1);
        let mut points: Vec<[f32; 4]> = Vec::with_capacity(1100);
        for y in (0..h).step_by(step) {
            let row = y * w;
            for x in (0..w).step_by(step) {
                let i = (row + x) * 4;
                if rgba[i + 3] < 128 {
                    continue;
                }
                points.push(rgb8_to_oklab4(rgba[i], rgba[i + 1], rgba[i + 2]));
            }
        }
        if points.len() < 8 {
            return Palette::idle();
        }
        let clusters = kmeans(&points, 6);
        Palette::from_clusters(&clusters)
    }

    fn from_clusters(clusters: &[([f32; 3], f32)]) -> Palette {
        let lchw: Vec<(f32, f32, f32, f32)> = clusters
            .iter()
            .map(|(c, w)| {
                let (l, ch, h) = lch(*c);
                (l, ch, h, *w)
            })
            .collect();
        let vibrance = (lchw.iter().map(|(_, c, _, w)| c * w).sum::<f32>() / 0.16).clamp(0.0, 1.0);

        let best = lchw
            .iter()
            .filter(|(l, _, _, _)| (0.2..0.95).contains(l))
            .max_by(|a, b| {
                let score = |(l, c, _, w): &(f32, f32, f32, f32)| c * (0.35 + w.sqrt()) * (1.0 - (l - 0.65).abs());
                score(a).total_cmp(&score(b))
            })
            .copied();
        let accent = match best {
            Some((_, c, h, _)) if c > 0.035 => oklch_to_srgb(0.74, (c * 1.25).clamp(0.10, 0.20), h),
            _ => oklch_to_srgb(0.86, 0.0, 0.0),
        };

        let mut by_light: Vec<_> = lchw.iter().copied().filter(|t| t.3 >= 0.07).collect();
        if by_light.is_empty() {
            by_light = lchw.clone();
        }
        by_light.sort_by(|a, b| a.0.total_cmp(&b.0));
        let share = |t: &(f32, f32, f32, f32)| t.3 * (0.15 + 6.0 * t.1);
        let total: f32 = by_light.iter().map(share).sum::<f32>().max(1e-6);
        let mut run = 0.0;
        let spans: Vec<f32> = by_light
            .iter()
            .map(|t| {
                let mid = (run + share(t) * 0.5) / total;
                run += share(t);
                mid
            })
            .collect();
        const AT: [f32; 5] = [0.06, 0.27, 0.50, 0.73, 0.94];
        const LEAN: [f32; 5] = [0.20, 0.36, 0.52, 0.67, 0.80];
        let colors = std::array::from_fn(|i| {
            let k = (0..spans.len()).min_by(|&a, &b| (spans[a] - AT[i]).abs().total_cmp(&(spans[b] - AT[i]).abs())).unwrap_or(0);
            let (l, c, h, _) = by_light[k];
            let l = 0.5 * (0.16 + 0.70 * l) + 0.5 * LEAN[i];
            oklch_to_srgb(l, (c * 1.15).min(0.20), h)
        });
        let main = lchw
            .iter()
            .filter(|t| t.3 >= 0.04)
            .max_by(|a, b| {
                let score = |t: &(f32, f32, f32, f32)| t.1 * t.3.powf(0.75);
                score(a).total_cmp(&score(b))
            })
            .copied();
        let wave = match main {
            Some((l, c, h, _)) => {
                let sat = ((c - 0.018) / 0.12).clamp(0.0, 1.0) * (0.4 + 0.6 * (vibrance * 2.0).min(1.0));
                [hsl_hue(oklch_to_srgb(0.65, c.max(0.05), h)), sat, l.clamp(0.0, 1.0)]
            }
            None => [0.0, 0.0, 0.6],
        };
        Palette { colors, accent, vibrance, wave }
    }
}

#[inline]
fn dist2_4(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let d0 = a[0] - b[0];
    let d1 = a[1] - b[1];
    let d2 = a[2] - b[2];
    d0 * d0 + d1 * d1 + d2 * d2
}

fn assign_nearest(points: &[[f32; 4]], centres: &[[f32; 4]], out_idx: &mut [u32]) {
    crate::zerolang_dsp::kmeans_assign(points, centres, out_idx);
}

fn kmeans(points: &[[f32; 4]], k: usize) -> Vec<([f32; 3], f32)> {
    let n = points.len();
    let k = k.min(6);
    if n == 0 || k == 0 {
        return Vec::new();
    }
    let inv_n = 1.0 / n as f32;
    let mut sum_m = [0.0f32; 3];
    for p in points {
        sum_m[0] += p[0];
        sum_m[1] += p[1];
        sum_m[2] += p[2];
    }
    let mean = [sum_m[0] * inv_n, sum_m[1] * inv_n, sum_m[2] * inv_n, 0.0];
    let first = points.iter().min_by(|a, b| dist2_4(a, &mean).total_cmp(&dist2_4(b, &mean))).copied().unwrap_or(mean);

    let mut centres = [[0.0f32; 4]; 6];
    centres[0] = first;
    let mut kc = 1usize;
    let mut min_d = vec![f32::MAX; n];
    for (d, p) in min_d.iter_mut().zip(points.iter()) {
        *d = dist2_4(p, &first);
    }
    while kc < k {
        let mut best_idx = 0usize;
        let mut best_val = -1.0f32;
        for (i, &d) in min_d.iter().enumerate() {
            if d > best_val {
                best_val = d;
                best_idx = i;
            }
        }
        let far = points[best_idx];
        if best_val < 1e-6 {
            break;
        }
        centres[kc] = far;
        kc += 1;
        for (d, p) in min_d.iter_mut().zip(points.iter()) {
            let nd = dist2_4(p, &far);
            if nd < *d {
                *d = nd;
            }
        }
    }

    let mut out_idx = vec![0u32; n];
    let mut counts = [0usize; 6];
    for _ in 0..12 {
        let mut sums = [[0.0f32; 3]; 6];
        counts[..kc].fill(0);
        assign_nearest(points, &centres[..kc], &mut out_idx);
        for (&ci, p) in out_idx.iter().zip(points.iter()) {
            let i = ci as usize;
            if i < kc {
                sums[i][0] += p[0];
                sums[i][1] += p[1];
                sums[i][2] += p[2];
                counts[i] += 1;
            }
        }
        for i in 0..kc {
            if counts[i] > 0 {
                let inv = 1.0 / counts[i] as f32;
                centres[i] = [sums[i][0] * inv, sums[i][1] * inv, sums[i][2] * inv, 0.0];
            }
        }
    }
    let mut out = Vec::with_capacity(kc);
    for i in 0..kc {
        if counts[i] > 0 {
            out.push(([centres[i][0], centres[i][1], centres[i][2]], counts[i] as f32 * inv_n));
        }
    }
    out
}
