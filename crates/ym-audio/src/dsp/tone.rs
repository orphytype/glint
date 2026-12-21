use rustfft::num_complex::Complex;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub chroma: [f32; 12],
    pub pitch: f32,
    pub clarity: f32,
    pub centroid: f32,
}

pub fn midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

const MELODY_LO: f32 = 98.0;
const MELODY_HI: f32 = 1050.0;
const CHROMA_LO: f32 = 60.0;
const CHROMA_HI: f32 = 4200.0;

pub fn read_into(bins: &[Complex<f32>], rate: f32, fft_size: usize, mag: &mut Vec<f32>) -> Tone {
    let bin_hz = rate / fft_size as f32;
    mag.clear();
    mag.extend(bins.iter().map(|c| c.norm()));
    let n = mag.len();
    let mut t = Tone::default();
    let total: f32 = mag.iter().sum();
    if n < 8 || total <= 1e-6 {
        return t;
    }

    let (c0, c1) = (((CHROMA_LO / bin_hz).ceil() as usize).max(1), ((CHROMA_HI / bin_hz) as usize).min(n - 1));
    for (k, m) in mag.iter().enumerate().take(c1 + 1).skip(c0) {
        let note = midi(k as f32 * bin_hz);
        let lo = note.floor();
        let w = note - lo;
        let p = m * m;
        let pc = |x: f32| (x as i32).rem_euclid(12) as usize;
        t.chroma[pc(lo)] += p * (1.0 - w);
        t.chroma[pc(lo + 1.0)] += p * w;
    }
    let top = t.chroma.iter().copied().fold(0.0f32, f32::max);
    if top > 0.0 {
        for c in &mut t.chroma {
            *c = (*c / top).sqrt();
        }
    }

    let (m0, m1) = (((MELODY_LO / bin_hz).floor() as usize).max(1), ((MELODY_HI / bin_hz).ceil() as usize).min((n - 1) / 3));
    if m1 > m0 + 2 {
        let hps = |k: usize| mag[k] * (mag[2 * k] + 1e-9).sqrt() * (mag[3 * k] + 1e-9).cbrt();
        let (mut best, mut peak, mut sum) = (m0, 0.0f32, 0.0f32);
        for k in m0..=m1 {
            let v = hps(k);
            sum += v;
            if v > peak {
                peak = v;
                best = k;
            }
        }
        let mean = sum / (m1 - m0 + 1) as f32;
        if peak > 0.0 {
            let k = best;
            let (a, b, c) = (mag[k - 1], mag[k], mag[k + 1]);
            let den = a - 2.0 * b + c;
            let off = if den.abs() > 1e-9 { (0.5 * (a - c) / den).clamp(-0.5, 0.5) } else { 0.0 };
            t.pitch = midi((k as f32 + off) * bin_hz);
            t.clarity = (1.0 - mean / peak).clamp(0.0, 1.0).powi(2);
        }
    }

    let (s0, s1) = ((100.0 / bin_hz) as usize, ((10_000.0 / bin_hz) as usize).min(n - 1));
    let (mut num, mut den) = (0.0, 0.0);
    for (k, m) in mag.iter().enumerate().take(s1 + 1).skip(s0.max(1)) {
        num += k as f32 * bin_hz * m;
        den += m;
    }
    if den > 0.0 {
        t.centroid = ((num / den / 100.0).log2() / 100f32.log2()).clamp(0.0, 1.0);
    }
    t
}
