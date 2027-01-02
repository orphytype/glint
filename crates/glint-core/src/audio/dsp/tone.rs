use rustfft::num_complex::Complex;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub chroma: [f32; 12],
    pub pitch: f32,
    pub clarity: f32,
    pub centroid: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ChromaLut {
    rate_bits: u32,
    fft_size: usize,
    bins_len: usize,
    c0: usize,
    entries: Vec<(u8, u8, f32, f32)>,
}

impl ChromaLut {
    pub fn prepare(&mut self, rate: f32, fft_size: usize, bins_len: usize) {
        let rate_bits = rate.to_bits();
        if self.rate_bits == rate_bits && self.fft_size == fft_size && self.bins_len == bins_len {
            return;
        }
        self.rate_bits = rate_bits;
        self.fft_size = fft_size;
        self.bins_len = bins_len;
        self.entries.clear();
        if bins_len < 8 || rate <= 0.0 || fft_size == 0 {
            self.c0 = 1;
            return;
        }
        let bin_hz = rate / fft_size as f32;
        let c0 = ((CHROMA_LO / bin_hz).ceil() as usize).max(1);
        let c1 = ((CHROMA_HI / bin_hz) as usize).min(bins_len - 1);
        self.c0 = c0;
        if c1 >= c0 {
            self.entries.reserve(c1 - c0 + 1);
            for k in c0..=c1 {
                let note = midi(k as f32 * bin_hz);
                let lo = note.floor();
                let w = note - lo;
                let pc0 = (lo as i32).rem_euclid(12) as u8;
                let pc1 = ((lo + 1.0) as i32).rem_euclid(12) as u8;
                self.entries.push((pc0, pc1, 1.0 - w, w));
            }
        }
    }
}

pub fn midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

const MELODY_LO: f32 = 98.0;
const MELODY_HI: f32 = 1050.0;
const CHROMA_LO: f32 = 60.0;
const CHROMA_HI: f32 = 4200.0;
const INV_LOG2_100: f32 = 1.0 / 6.643_856;

#[allow(dead_code)]
pub fn read_into(bins: &[Complex<f32>], rate: f32, fft_size: usize, mag: &mut Vec<f32>) -> Tone {
    mag.clear();
    mag.extend(bins.iter().map(|c| c.norm()));
    read_from_mag(mag, rate, fft_size)
}

#[allow(dead_code)]
pub fn read_from_mag(mag: &[f32], rate: f32, fft_size: usize) -> Tone {
    let mut lut = ChromaLut::default();
    read_from_mag_lut(mag, rate, fft_size, &mut lut)
}

pub fn read_from_mag_lut(mag: &[f32], rate: f32, fft_size: usize, lut: &mut ChromaLut) -> Tone {
    let bin_hz = rate / fft_size as f32;
    let n = mag.len();
    let mut t = Tone::default();
    let total: f32 = mag.iter().sum();
    if n < 8 || total <= 1e-6 {
        return t;
    }

    lut.prepare(rate, fft_size, n);
    let c0 = lut.c0;
    for (&m, &(pc0, pc1, w0, w1)) in mag[c0..].iter().zip(lut.entries.iter()) {
        let p = m * m;
        t.chroma[pc0 as usize] += p * w0;
        t.chroma[pc1 as usize] += p * w1;
    }
    let top = t.chroma.iter().copied().fold(0.0f32, f32::max);
    if top > 0.0 {
        let inv_top = 1.0 / top;
        for c in &mut t.chroma {
            *c = (*c * inv_top).sqrt();
        }
    }

    let (m0, m1) = (((MELODY_LO / bin_hz).floor() as usize).max(1), ((MELODY_HI / bin_hz).ceil() as usize).min((n - 1) / 3));
    if m1 > m0 + 2 {
        let (mut best, mut peak, mut sum) = (m0, 0.0f32, 0.0f32);
        for k in m0..=m1 {
            let v = mag[k] * (mag[2 * k] + 1e-9).sqrt() * (mag[3 * k] + 1e-9).cbrt();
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

    let (s0, s1) = (((100.0 / bin_hz) as usize).max(1), ((10_000.0 / bin_hz) as usize).min(n - 1));
    let (mut num, mut den) = (0.0f32, 0.0f32);
    for (k, &m) in mag.iter().enumerate().take(s1 + 1).skip(s0) {
        num += k as f32 * m;
        den += m;
    }
    if den > 0.0 {
        t.centroid = ((num * bin_hz / den * 0.01).log2() * INV_LOG2_100).clamp(0.0, 1.0);
    }
    t
}
