use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub const BANDS: usize = 10;
pub const BAND_HZ: [f32; BANDS] = [31.5, 63.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0];
pub const MAX_GAIN_DB: f32 = 12.0;
const Q: f64 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqSettings {
    pub enabled: bool,
    pub preamp_db: f32,
    pub gains_db: [f32; BANDS],
}

impl Default for EqSettings {
    fn default() -> Self {
        EqSettings { enabled: true, preamp_db: 0.0, gains_db: [0.0; BANDS] }
    }
}

pub const PRESETS: &[(&str, [f32; BANDS])] = &[
    ("flat", [0.0; BANDS]),
    ("bass", [6.0, 5.0, 4.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("treble", [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 6.0]),
    ("vocal", [-2.0, -2.0, -1.0, 1.0, 3.0, 4.0, 3.0, 1.0, 0.0, -1.0]),
    ("rock", [4.0, 3.0, 2.0, -1.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0]),
    ("pop", [-1.0, 1.0, 3.0, 4.0, 2.0, 0.0, -1.0, -1.0, 1.0, 2.0]),
    ("electronic", [5.0, 4.0, 1.0, 0.0, -2.0, 1.0, 0.0, 1.0, 4.0, 5.0]),
    ("acoustic", [3.0, 3.0, 2.0, 1.0, 2.0, 2.0, 3.0, 3.0, 2.0, 1.0]),
    ("classical", [3.0, 2.0, 1.0, 1.0, 0.0, 0.0, -1.0, -1.0, -2.0, -2.0]),
    ("loudness", [5.0, 3.0, 0.0, 0.0, -1.0, 0.0, 0.0, 2.0, 4.0, 3.0]),
];

impl EqSettings {
    pub fn preset(name: &str) -> Option<EqSettings> {
        PRESETS.iter().find(|(n, _)| *n == name).map(|(_, g)| EqSettings { gains_db: *g, ..EqSettings::default() })
    }

    pub fn preset_name(&self) -> Option<&'static str> {
        PRESETS.iter().find(|(_, g)| g.iter().zip(&self.gains_db).all(|(a, b)| (a - b).abs() < 0.05)).map(|(n, _)| *n)
    }

    pub fn sanitized(mut self) -> EqSettings {
        fn fix(v: f32) -> f32 {
            if v.is_finite() { v.clamp(-MAX_GAIN_DB, MAX_GAIN_DB) } else { 0.0 }
        }
        self.preamp_db = fix(self.preamp_db);
        self.gains_db = self.gains_db.map(fix);
        self
    }

    pub fn auto_preamp_db(&self) -> f32 {
        -0.6 * self.gains_db.iter().copied().fold(0.0, f32::max)
    }
}

#[derive(Debug)]
pub struct EqShared {
    version: AtomicU32,
    enabled: AtomicBool,
    preamp: AtomicU32,
    gains: [AtomicU32; BANDS],
}

impl Default for EqShared {
    fn default() -> Self {
        EqShared {
            version: AtomicU32::new(1),
            enabled: AtomicBool::new(true),
            preamp: AtomicU32::new(0f32.to_bits()),
            gains: std::array::from_fn(|_| AtomicU32::new(0f32.to_bits())),
        }
    }
}

impl EqShared {
    pub fn set(&self, settings: &EqSettings) {
        let s = settings.sanitized();
        self.enabled.store(s.enabled, Ordering::Relaxed);
        self.preamp.store(s.preamp_db.to_bits(), Ordering::Relaxed);
        for (slot, g) in self.gains.iter().zip(s.gains_db) {
            slot.store(g.to_bits(), Ordering::Relaxed);
        }
        self.version.fetch_add(1, Ordering::Release);
    }

    pub fn get(&self) -> EqSettings {
        EqSettings {
            enabled: self.enabled.load(Ordering::Relaxed),
            preamp_db: f32::from_bits(self.preamp.load(Ordering::Relaxed)),
            gains_db: std::array::from_fn(|i| f32::from_bits(self.gains[i].load(Ordering::Relaxed))),
        }
    }

    fn version(&self) -> u32 {
        self.version.load(Ordering::Acquire)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Coef {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

fn peaking(fs: f64, f0: f64, q: f64, gain_db: f64) -> Coef {
    let a = 10f64.powf(gain_db / 40.0);
    let w0 = 2.0 * PI * f0 / fs;
    let (sin, cos) = w0.sin_cos();
    let alpha = sin / (2.0 * q);
    let a0 = 1.0 + alpha / a;
    Coef { b0: (1.0 + alpha * a) / a0, b1: -2.0 * cos / a0, b2: (1.0 - alpha * a) / a0, a1: -2.0 * cos / a0, a2: (1.0 - alpha / a) / a0 }
}

#[derive(Debug)]
pub struct EqFilter {
    rate: f64,
    seen: u32,
    bypass: bool,
    preamp: f64,
    coefs: [Coef; BANDS],
    coefs_raw: [[f64; 5]; BANDS],
    active: usize,
    state: Vec<[[f64; 2]; BANDS]>,
    state_stereo: [[f64; 4]; BANDS],
}

impl EqFilter {
    pub fn new(channels: usize, rate: u32) -> EqFilter {
        EqFilter {
            rate: f64::from(rate.max(1)),
            seen: 0,
            bypass: true,
            preamp: 1.0,
            coefs: [Coef::default(); BANDS],
            coefs_raw: [[0.0; 5]; BANDS],
            active: 0,
            state: vec![[[0.0; 2]; BANDS]; channels.max(1)],
            state_stereo: [[0.0; 4]; BANDS],
        }
    }

    pub fn refresh(&mut self, shared: &EqShared) {
        let version = shared.version();
        if version == self.seen {
            return;
        }
        self.seen = version;
        let s = shared.get();
        let mut active = 0;
        let before = self.active;
        for (hz, gain) in BAND_HZ.iter().zip(s.gains_db) {
            if gain.abs() >= 0.05 && f64::from(*hz) < self.rate * 0.45 {
                let c = peaking(self.rate, f64::from(*hz), Q, f64::from(gain));
                self.coefs[active] = c;
                self.coefs_raw[active] = [c.b0, c.b1, c.b2, c.a1, c.a2];
                active += 1;
            }
        }
        self.active = active;
        let total_db = s.preamp_db + s.auto_preamp_db();
        self.preamp = 10f64.powf(f64::from(total_db) / 20.0);
        self.bypass = !s.enabled || (active == 0 && total_db.abs() < 0.01);
        if active != before {
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.state.fill([[0.0; 2]; BANDS]);
        self.state_stereo.fill([0.0; 4]);
    }

    #[inline]
    #[optimize(speed)]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.bypass {
            return (l, r);
        }
        let mut lr = [f64::from(l), f64::from(r)];
        crate::zerolang_dsp::eq_biquad_stereo(&mut lr, self.preamp, &self.coefs_raw, &mut self.state_stereo, self.active);
        (lr[0] as f32, lr[1] as f32)
    }

    #[inline]
    #[optimize(speed)]
    pub fn process(&mut self, ch: usize, x: f32) -> f32 {
        if self.bypass {
            return x;
        }
        let last = self.state.len() - 1;
        let state = &mut self.state[ch.min(last)];
        let mut y = f64::from(x) * self.preamp;
        for (c, z) in self.coefs[..self.active].iter().zip(state.iter_mut()) {
            let out = c.b0 * y + z[0];
            z[0] = c.b1 * y - c.a1 * out + z[1];
            z[1] = c.b2 * y - c.a2 * out;
            y = out;
        }
        y as f32
    }
}
