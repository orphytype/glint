#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    pub kick: f32,
    pub snare: f32,
    pub hats: f32,
    pub vocal: f32,
    pub syllable: f32,
    pub energy: f32,
    pub onset: f32,
}

#[derive(Clone, Copy, Default)]
struct Hits {
    mean: f32,
    var: f32,
    held: f32,
    now: f32,
}

impl Hits {
    fn step(&mut self, flux: f32, dt: f32, decay: f32) -> f32 {
        let sd = self.var.max(0.0).sqrt();
        self.now = ((flux - self.mean - 0.4 * sd) / (2.6 * sd + 0.004)).clamp(0.0, 1.0);
        let a = 1.0 - (-dt / 1.5).exp();
        let dev = flux.min(self.mean + 4.0 * sd + 0.02) - self.mean;
        self.mean += dev * a;
        self.var += (dev * dev - self.var) * a;
        self.held = (self.held * (-dt / decay).exp()).max(self.now);
        self.held
    }
}

#[derive(Clone, Copy)]
struct Gain {
    lo: f32,
    hi: f32,
}

impl Gain {
    const NEW: Gain = Gain { lo: 0.0, hi: 0.1 };

    fn read(&mut self, x: f32, dt: f32) -> f32 {
        self.lo = if x < self.lo { x } else { self.lo + (x - self.lo) * (1.0 - (-dt * 0.3).exp()) };
        self.hi = if x > self.hi { x } else { self.hi + (x - self.hi) * (1.0 - (-dt * 0.2).exp()) };
        ((x - self.lo) / (self.hi - self.lo).max(0.08)).clamp(0.0, 1.0)
    }
}

const KICK: (f32, f32) = (35.0, 150.0);
const SNARE: (f32, f32) = (1_500.0, 7_000.0);
const SNARE_BODY: (f32, f32) = (160.0, 320.0);
const HATS: (f32, f32) = (7_000.0, 16_000.0);
const VOICE: (f32, f32) = (220.0, 3_800.0);

pub struct DriveTracker {
    prev: Vec<f32>,
    log: Vec<f32>,
    kick: Hits,
    snare: Hits,
    hats: Hits,
    syllable: Hits,
    voice_gain: Gain,
    energy_gain: Gain,
    out: Drive,
}

impl Default for DriveTracker {
    fn default() -> Self {
        DriveTracker {
            prev: Vec::new(),
            log: Vec::new(),
            kick: Hits::default(),
            snare: Hits::default(),
            hats: Hits::default(),
            syllable: Hits::default(),
            voice_gain: Gain::NEW,
            energy_gain: Gain::NEW,
            out: Drive::default(),
        }
    }
}

impl DriveTracker {
    pub fn step(&mut self, mag: &[f32], bin_hz: f32, level: f32, dt: f32) -> Drive {
        let n = mag.len();
        if n < 8 {
            return self.quiet(dt);
        }
        self.log.clear();
        self.log.extend(mag.iter().map(|m| (1.0 + 200.0 * m).ln()));
        if self.prev.len() != n {
            self.prev = self.log.clone();
        }
        let range = |(lo, hi): (f32, f32)| ((lo / bin_hz).floor() as usize).clamp(1, n.max(2) - 1)..((hi / bin_hz).ceil() as usize).clamp(2, n.max(2));
        let per = 1.0 / (dt * 60.0).clamp(0.25, 4.0);
        let flux = |r: std::ops::Range<usize>, log: &[f32], prev: &[f32]| {
            let len = r.len().max(1) as f32;
            r.map(|k| (log[k] - prev[k]).max(0.0)).sum::<f32>() / len * per
        };
        let f_kick = flux(range(KICK), &self.log, &self.prev);
        let f_snare = flux(range(SNARE), &self.log, &self.prev) + 0.5 * flux(range(SNARE_BODY), &self.log, &self.prev);
        let f_hats = flux(range(HATS), &self.log, &self.prev);
        let voice = range(VOICE);
        let f_voice = flux(voice.clone(), &self.log, &self.prev);
        self.prev.clone_from(&self.log);

        let (mut sum, mut log_sum) = (0.0f32, 0.0f32);
        for &m in &mag[voice.clone()] {
            let p = m * m + 1e-10;
            sum += p;
            log_sum += p.ln();
        }
        let len = voice.len().max(1) as f32;
        let flat = ((log_sum / len).exp() / (sum / len)).clamp(0.0, 1.0);
        let tonal = (1.0 - flat).powf(1.5);
        let db = 10.0 * (sum / len).max(1e-12).log10();
        let present = self.voice_gain.read(((db + 90.0) / 70.0).clamp(0.0, 1.0), dt) * tonal;
        let tau = if present > self.out.vocal { 0.04 } else { 0.32 };
        let vocal = self.out.vocal + (present - self.out.vocal) * (1.0 - (-dt / tau).exp());

        let kick = self.kick.step(f_kick, dt, 0.2);
        let snare = self.snare.step(f_snare, dt, 0.16);
        let hats = self.hats.step(f_hats, dt, 0.09);
        let syllable = self.syllable.step((f_voice - 0.5 * f_snare).max(0.0) * (0.3 + 0.7 * tonal), dt, 0.22);
        let energy = self.energy_gain.read(level, dt);
        let onset = self.kick.now.max(0.8 * self.snare.now);
        self.out = Drive { kick, snare, hats, vocal, syllable, energy, onset };
        self.out
    }

    pub fn quiet(&mut self, dt: f32) -> Drive {
        let fade = (-dt / 0.15).exp();
        let o = &mut self.out;
        for v in [&mut o.kick, &mut o.snare, &mut o.hats, &mut o.vocal, &mut o.syllable, &mut o.energy] {
            *v *= fade;
        }
        o.onset = 0.0;
        self.prev.clear();
        self.out
    }
}
