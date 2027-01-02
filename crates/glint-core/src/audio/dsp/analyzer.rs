use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use crate::audio::drive::{Drive, DriveTracker};
use crate::audio::tone::{self, Tone};

pub const FFT_SIZE: usize = 2048;
const HALF_FFT: usize = FFT_SIZE / 2;
const RING: usize = 8192;
pub(crate) const TAP_BLOCK: usize = 256;
const F_LOW: f32 = 20.0;
const F_HIGH: f32 = 16_000.0;
const DB_FLOOR: f32 = -78.0;
const DB_CEIL: f32 = -14.0;

struct Ring {
    buf: Box<[f32; RING]>,
    write: usize,
}

pub struct TapShared {
    ring: Mutex<Ring>,
    level: AtomicU32,
    rate: AtomicU32,
}

impl Default for TapShared {
    fn default() -> Self {
        TapShared { ring: Mutex::new(Ring { buf: Box::new([0.0; RING]), write: 0 }), level: AtomicU32::new(0), rate: AtomicU32::new(44_100) }
    }
}

impl TapShared {
    pub(crate) fn set_rate(&self, rate: u32) {
        self.rate.store(rate.max(1), Ordering::Relaxed);
    }

    pub(crate) fn push(&self, block: &[f32]) {
        let rms = (block.iter().map(|s| s * s).sum::<f32>() / block.len().max(1) as f32).sqrt();
        self.level.store(rms.to_bits(), Ordering::Relaxed);
        if let Ok(mut ring) = self.ring.try_lock() {
            for &s in block {
                let w = ring.write;
                ring.buf[w] = s;
                ring.write = (w + 1) % RING;
            }
        }
    }

    fn latest(&self, out: &mut [f32]) {
        let ring = self.ring.lock().unwrap_or_else(PoisonError::into_inner);
        let n = out.len().min(RING);
        let start = (ring.write + RING - n) % RING;
        for (i, o) in out.iter_mut().enumerate() {
            *o = ring.buf[(start + i) % RING];
        }
    }

    pub(crate) fn clear(&self) {
        let mut ring = self.ring.lock().unwrap_or_else(PoisonError::into_inner);
        ring.buf.fill(0.0);
        self.level.store(0, Ordering::Relaxed);
    }
}

pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    twiddles: Vec<Complex<f32>>,
    samples: Vec<f32>,
    half_buf: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    bands: Vec<f32>,
    target: Vec<f32>,
    tone_mag: Vec<f32>,
    level: f32,
    tone: Tone,
    drive: DriveTracker,
    scaled: Vec<f32>,
    felt: Drive,
    last: Option<Instant>,
    cached_rate: u32,
    cached_bands: usize,
    band_edges: Vec<(usize, usize, f32)>,
    chroma_lut: tone::ChromaLut,
}

impl Default for Analyzer {
    fn default() -> Self {
        Analyzer::new()
    }
}

impl Analyzer {
    pub fn new() -> Analyzer {
        let fft = FftPlanner::<f32>::new().plan_fft_forward(HALF_FFT);
        let scratch = vec![Complex::new(0.0, 0.0); fft.get_inplace_scratch_len()];
        let window = (0..FFT_SIZE).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT_SIZE as f32).cos()).collect();
        let twiddles = (0..=HALF_FFT / 2)
            .map(|k| {
                let ang = -std::f32::consts::TAU * k as f32 / FFT_SIZE as f32;
                Complex::new(ang.cos(), ang.sin())
            })
            .collect();
        Analyzer {
            fft,
            window,
            twiddles,
            samples: vec![0.0; FFT_SIZE],
            half_buf: vec![Complex::new(0.0, 0.0); HALF_FFT],
            scratch,
            bands: Vec::new(),
            target: Vec::new(),
            tone_mag: vec![0.0; HALF_FFT],
            level: 0.0,
            tone: Tone::default(),
            drive: DriveTracker::default(),
            scaled: Vec::new(),
            felt: Drive::default(),
            last: None,
            cached_rate: 0,
            cached_bands: 0,
            band_edges: Vec::new(),
            chroma_lut: tone::ChromaLut::default(),
        }
    }

    pub fn bands(&mut self, tap: &TapShared, playing: bool, out: &mut [f32]) {
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(1.0 / 60.0, |t| now.duration_since(t).as_secs_f32());
        self.step(tap, playing, out, dt.clamp(0.001, 0.25));
    }

    #[optimize(speed)]
    pub(crate) fn step(&mut self, tap: &TapShared, playing: bool, out: &mut [f32], dt: f32) {
        let n = out.len();
        if n == 0 {
            return;
        }
        if self.bands.len() != n {
            self.bands = vec![0.0; n];
        }
        if self.target.len() != n {
            self.target = vec![0.0; n];
        }
        let rate_u32 = tap.rate.load(Ordering::Relaxed);
        let rate = rate_u32 as f32;

        if playing {
            if self.cached_rate != rate_u32 || self.cached_bands != n {
                rebuild_band_edges(rate, HALF_FFT, n, &mut self.band_edges);
                self.cached_rate = rate_u32;
                self.cached_bands = n;
            }
            tap.latest(&mut self.samples);
            for k in 0..HALF_FFT {
                let re = self.samples[k * 2] * self.window[k * 2];
                let im = self.samples[k * 2 + 1] * self.window[k * 2 + 1];
                self.half_buf[k] = Complex::new(re, im);
            }
            self.fft.process_with_scratch(&mut self.half_buf, &mut self.scratch);
            self.tone_mag.resize(HALF_FFT, 0.0);
            self.tone_mag[0] = (self.half_buf[0].re + self.half_buf[0].im).abs();
            let q = HALF_FFT / 2;
            self.tone_mag[q] = Complex::new(self.half_buf[q].re, -self.half_buf[q].im).norm();
            for k in 1..q {
                let m = HALF_FFT - k;
                let zk = self.half_buf[k];
                let zm = self.half_buf[m].conj();
                let even = (zk + zm) * 0.5;
                let diff = (zk - zm) * 0.5;
                let odd = Complex::new(diff.im, -diff.re);
                let t = self.twiddles[k] * odd;
                self.tone_mag[k] = (even + t).norm();
                self.tone_mag[m] = (even - t).norm();
            }
            band_levels_from_mag(&self.tone_mag, &self.band_edges, &mut self.target);
            self.tone = tone::read_from_mag_lut(&self.tone_mag, rate, FFT_SIZE, &mut self.chroma_lut);
            let norm = 4.0 / FFT_SIZE as f32;
            self.scaled.clear();
            self.scaled.extend(self.tone_mag.iter().map(|m| m * norm));
        } else {
            self.target.fill(0.0);
            self.tone = Tone::default();
        }

        let (rise, fall) = (1.0 - (-dt / 0.035).exp(), 1.0 - (-dt / 0.16).exp());
        for (b, t) in self.bands.iter_mut().zip(&self.target) {
            *b += (t - *b) * if t > b { rise } else { fall };
        }
        out.copy_from_slice(&self.bands);

        let rms = if playing { f32::from_bits(tap.level.load(Ordering::Relaxed)) } else { 0.0 };
        let lvl = ((20.0 * rms.max(1e-6).log10() + 54.0) / 54.0).clamp(0.0, 1.0);
        self.level += (lvl - self.level) * if lvl > self.level { rise } else { fall };
        self.felt = if playing && !self.scaled.is_empty() { self.drive.step(&self.scaled, rate / FFT_SIZE as f32, lvl, dt) } else { self.drive.quiet(dt) };
    }

    pub fn drive(&self) -> Drive {
        self.felt
    }

    pub fn tone(&self) -> Tone {
        self.tone
    }

    pub fn level(&self) -> f32 {
        self.level
    }
}

fn rebuild_band_edges(rate: f32, bins_len: usize, n: usize, out: &mut Vec<(usize, usize, f32)>) {
    out.clear();
    out.reserve(n);
    let nyquist = rate * 0.5;
    let hi = F_HIGH.min(nyquist * 0.95);
    let ratio = hi / F_LOW;
    let bin_hz = rate / FFT_SIZE as f32;
    let inv_n = 1.0 / n as f32;
    let mut prev_f = F_LOW;
    for i in 0..n {
        let f0 = prev_f;
        let f1 = F_LOW * ratio.powf((i + 1) as f32 * inv_n);
        prev_f = f1;
        let lo_bin = (f0 / bin_hz).floor() as usize;
        let hi_bin = ((f1 / bin_hz).ceil() as usize).max(lo_bin + 1).min(bins_len);
        let lo_bin = lo_bin.min(hi_bin.saturating_sub(1));
        let centre = (f0 * f1).sqrt();
        let tilt = 3.0 * (centre * 0.001).log2();
        out.push((lo_bin, hi_bin, tilt));
    }
}

fn band_levels_from_mag(mag: &[f32], edges: &[(usize, usize, f32)], out: &mut [f32]) {
    let norm = 4.0 / FFT_SIZE as f32;
    let inv_range = 1.0 / (DB_CEIL - DB_FLOOR);
    for (&(lo_bin, hi_bin, tilt), o) in edges.iter().zip(out.iter_mut()) {
        let slice = &mag[lo_bin..hi_bin];
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f32;
        for &m in slice {
            if m > peak {
                peak = m;
            }
            sum_sq += m * m;
        }
        let peak_n = peak * norm;
        let energy = (sum_sq / slice.len().max(1) as f32).sqrt() * norm * 1.8;
        let amplitude = peak_n.max(energy);
        let db = 20.0 * amplitude.max(1e-9).log10() + tilt;
        *o = ((db - DB_FLOOR) * inv_range).clamp(0.0, 1.0);
    }
}
