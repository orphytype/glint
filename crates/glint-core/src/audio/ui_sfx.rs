use std::f32::consts::TAU;
use std::num::NonZero;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};

use crate::storage::{UiSoundLevel, UiSoundTheme};

const SR: u32 = 48_000;
const SR_F: f32 = 48_000.0;
const IDLE_CLOSE: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Cue {
    Tap = 0,
    TapRelease = 1,
    Select = 2,
    Toggle = 3,
    Open = 4,
    Close = 5,
    Success = 6,
    Warning = 7,
    Error = 8,
    Notify = 9,
    TypeChar = 10,
    TypeSpace = 11,
    TypeBackspace = 12,
    TypeEnter = 13,
    Loading = 14,
}

impl Cue {
    const COUNT: usize = 15;

    fn is_typing(self) -> bool {
        matches!(self, Cue::TypeChar | Cue::TypeSpace | Cue::TypeBackspace | Cue::TypeEnter)
    }

    fn min_interval_ms(self) -> u64 {
        match self {
            Cue::TypeChar | Cue::TypeSpace | Cue::TypeBackspace => 35,
            Cue::Tap | Cue::TapRelease | Cue::Select => 20,
            Cue::Toggle | Cue::TypeEnter => 25,
            Cue::Loading => 120,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FromLevel {
    Subtle,
    Normal,
    Strong,
}

impl FromLevel {
    fn active(self, current: UiSoundLevel) -> bool {
        match self {
            FromLevel::Subtle => true,
            FromLevel::Normal => matches!(current, UiSoundLevel::Normal | UiSoundLevel::Strong),
            FromLevel::Strong => matches!(current, UiSoundLevel::Strong),
        }
    }
}

#[derive(Clone, Copy)]
enum NoiseColor {
    Pink,
    Brown,
}

#[derive(Clone, Copy)]
enum FilterKind {
    Bandpass,
    Lowpass,
}

#[derive(Clone, Copy)]
enum Material {
    Wood,
    Marimba,
    Glass,
}

struct ImpactBand {
    freq: f32,
    gain: f32,
    ring: f32,
}

struct ImpactHit {
    at: f32,
    bands: Vec<ImpactBand>,
}

struct RoomSpec {
    decay: f32,
    damping: f32,
    tone: f32,
    mix: f32,
}

enum Layer {
    Impact {
        coherence: f32,
        contact: f32,
        spread: f32,
        peak: f32,
        hits: Vec<ImpactHit>,
        from: FromLevel,
    },
    Noise {
        color: NoiseColor,
        filter: FilterKind,
        frequency: f32,
        q: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
        hold: f32,
        peak: f32,
        offset: f32,
        tremolo: Option<(f32, f32)>,
        from: FromLevel,
    },
    Knock {
        freq: f32,
        attack: f32,
        decay: f32,
        peak: f32,
        offset: f32,
        from: FromLevel,
    },
    Thud {
        freq: f32,
        decay: f32,
        peak: f32,
        offset: f32,
        from: FromLevel,
    },
    Air {
        f0: f32,
        f1: f32,
        attack: f32,
        decay: f32,
        peak: f32,
        from: FromLevel,
    },
    Struck {
        freq: f32,
        material: Material,
        decay: f32,
        peak: f32,
        offset: f32,
        hardness: f32,
        contact: f32,
        from: FromLevel,
    },
    Tone {
        freq: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
        hold: f32,
        peak: f32,
        from: FromLevel,
    },
}

struct CueSpec {
    gain: f32,
    room: f32,
    vary_pitch: f32,
    vary_level: f32,
    layers: Vec<Layer>,
}

struct PcmSource {
    samples: Vec<f32>,
    pos: usize,
}

impl Iterator for PcmSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pos < self.samples.len() {
            let s = self.samples[self.pos];
            self.pos += 1;
            Some(s)
        } else {
            None
        }
    }
}

impl Source for PcmSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(2).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(SR).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32((self.samples.len() / 2) as f32 / SR_F))
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) * (1.0 / 16_777_216.0)
    }

    fn signed(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn bandpass(freq: f32, q: f32) -> Self {
        let f = freq.clamp(24.0, SR_F * 0.46);
        let q = q.max(0.25);
        let w0 = TAU * f / SR_F;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        Self { b0: alpha / a0, b1: 0.0, b2: -alpha / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    fn lowpass(freq: f32, q: f32) -> Self {
        let f = freq.clamp(24.0, SR_F * 0.46);
        let q = q.max(0.35);
        let w0 = TAU * f / SR_F;
        let alpha = w0.sin() / (2.0 * q);
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        let b1 = 1.0 - cos_w0;
        Self { b0: (b1 * 0.5) / a0, b1: b1 / a0, b2: (b1 * 0.5) / a0, a1: (-2.0 * cos_w0) / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    fn set_bandpass(&mut self, freq: f32, q: f32) {
        let next = Self::bandpass(freq, q);
        self.b0 = next.b0;
        self.b1 = next.b1;
        self.b2 = next.b2;
        self.a1 = next.a1;
        self.a2 = next.a2;
    }

    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

struct NoiseGen {
    color: NoiseColor,
    b0: f32,
    b1: f32,
    b2: f32,
    brown: f32,
}

impl NoiseGen {
    fn new(color: NoiseColor) -> Self {
        Self { color, b0: 0.0, b1: 0.0, b2: 0.0, brown: 0.0 }
    }

    #[inline]
    fn tick(&mut self, rng: &mut Rng) -> f32 {
        let w = rng.signed();
        match self.color {
            NoiseColor::Pink => {
                self.b0 = 0.99765 * self.b0 + w * 0.0990460;
                self.b1 = 0.96300 * self.b1 + w * 0.2965164;
                self.b2 = 0.57000 * self.b2 + w * 1.0526913;
                (self.b0 + self.b1 + self.b2 + w * 0.1848) * 0.22
            }
            NoiseColor::Brown => {
                self.brown = (self.brown + 0.04 * w).clamp(-1.0, 1.0) * 0.992;
                self.brown * 2.2
            }
        }
    }
}

fn db_to_lin(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

fn hit(centre: f32, ring: f32, width: f32, at: f32, level: f32) -> ImpactHit {
    let mut bands = Vec::with_capacity(8);
    for step in -3..=3 {
        let octaves = (step as f32) * 0.75;
        let freq = centre * 2.0_f32.powf(octaves - 0.375);
        let db = level - 6.0 * (octaves / width).powi(2);
        let r = ring * 2.0_f32.powf(-octaves * 0.6);
        bands.push(ImpactBand { freq, gain: db_to_lin(db), ring: r.max(0.002) });
    }
    bands.push(ImpactBand { freq: centre * 2.0_f32.powf(2.625), gain: db_to_lin(-80.0), ring: ring.max(0.002) });
    ImpactHit { at, bands }
}

fn paper_room() -> RoomSpec {
    RoomSpec { decay: 0.22, damping: 0.8, tone: 2400.0, mix: 0.06 }
}

fn glass_room() -> RoomSpec {
    RoomSpec { decay: 0.30, damping: 0.55, tone: 4200.0, mix: 0.09 }
}

fn soft_room() -> RoomSpec {
    RoomSpec { decay: 0.16, damping: 0.88, tone: 1600.0, mix: 0.04 }
}

fn paper_cue(cue: Cue) -> CueSpec {
    let sheet = (0.05, 0.003, 4.0);
    match cue {
        Cue::Tap => CueSpec {
            gain: 1.01,
            room: 0.0,
            vary_pitch: 0.02,
            vary_level: 0.12,
            layers: vec![
                Layer::Impact {
                    coherence: sheet.0,
                    contact: sheet.1,
                    spread: sheet.2,
                    peak: 0.3,
                    hits: vec![hit(2200.0, 0.045, 2.0, 0.0, 0.0), hit(3800.0, 0.02, 1.6, 0.009, -8.0), hit(5200.0, 0.014, 1.6, 0.024, -15.0)],
                    from: FromLevel::Subtle,
                },
                Layer::Noise {
                    color: NoiseColor::Pink,
                    filter: FilterKind::Bandpass,
                    frequency: 1500.0,
                    q: 0.8,
                    attack: 0.004,
                    decay: 0.07,
                    sustain: 0.0,
                    release: 0.0,
                    hold: 0.0,
                    peak: 0.1,
                    offset: 0.0,
                    tremolo: None,
                    from: FromLevel::Normal,
                },
                Layer::Knock { freq: 200.0, attack: 0.005, decay: 0.05, peak: 0.05, offset: 0.0, from: FromLevel::Normal },
                Layer::Thud { freq: 170.0, decay: 0.05, peak: 0.15, offset: 0.0, from: FromLevel::Strong },
            ],
        },
        Cue::TapRelease => CueSpec {
            gain: 1.17,
            room: 0.0,
            vary_pitch: 0.02,
            vary_level: 0.12,
            layers: vec![Layer::Impact {
                coherence: sheet.0,
                contact: 0.004,
                spread: sheet.2,
                peak: 0.2,
                hits: vec![hit(1700.0, 0.03, 2.0, 0.0, 0.0), hit(3400.0, 0.014, 1.6, 0.007, -10.0)],
                from: FromLevel::Subtle,
            }],
        },
        Cue::TypeChar => CueSpec {
            gain: 1.07,
            room: 0.0,
            vary_pitch: 0.07,
            vary_level: 0.2,
            layers: vec![
                Layer::Impact {
                    coherence: sheet.0,
                    contact: 0.001,
                    spread: sheet.2,
                    peak: 0.22,
                    hits: vec![hit(3200.0, 0.02, 1.8, 0.0, 0.0), hit(4400.0, 0.01, 1.6, 0.006, -10.0)],
                    from: FromLevel::Subtle,
                },
                Layer::Noise {
                    color: NoiseColor::Brown,
                    filter: FilterKind::Bandpass,
                    frequency: 900.0,
                    q: 1.5,
                    attack: 0.0015,
                    decay: 0.022,
                    sustain: 0.0,
                    release: 0.0,
                    hold: 0.0,
                    peak: 0.3,
                    offset: 0.0,
                    tremolo: None,
                    from: FromLevel::Normal,
                },
                Layer::Knock { freq: 180.0, attack: 0.002, decay: 0.02, peak: 0.04, offset: 0.0, from: FromLevel::Strong },
            ],
        },
        Cue::TypeSpace => CueSpec {
            gain: 1.08,
            room: 0.0,
            vary_pitch: 0.05,
            vary_level: 0.16,
            layers: vec![Layer::Impact {
                coherence: sheet.0,
                contact: 0.0015,
                spread: sheet.2,
                peak: 0.22,
                hits: vec![hit(2000.0, 0.02, 1.8, 0.0, 0.0), hit(2600.0, 0.016, 1.6, 0.012, -4.0)],
                from: FromLevel::Subtle,
            }],
        },
        Cue::TypeBackspace => CueSpec {
            gain: 1.0,
            room: 0.0,
            vary_pitch: 0.05,
            vary_level: 0.16,
            layers: vec![
                Layer::Impact { coherence: sheet.0, contact: 0.002, spread: sheet.2, peak: 0.22, hits: vec![hit(1500.0, 0.03, 1.8, 0.0, 0.0)], from: FromLevel::Subtle },
                Layer::Knock { freq: 150.0, attack: 0.002, decay: 0.03, peak: 0.04, offset: 0.0, from: FromLevel::Normal },
            ],
        },
        Cue::TypeEnter => CueSpec {
            gain: 1.08,
            room: 0.0,
            vary_pitch: 0.03,
            vary_level: 0.1,
            layers: vec![
                Layer::Impact { coherence: sheet.0, contact: 0.002, spread: sheet.2, peak: 0.24, hits: vec![hit(1500.0, 0.036, 1.8, 0.0, 0.0)], from: FromLevel::Subtle },
                Layer::Knock { freq: 150.0, attack: 0.002, decay: 0.035, peak: 0.06, offset: 0.0, from: FromLevel::Subtle },
            ],
        },
        Cue::Select => CueSpec {
            gain: 1.07,
            room: 0.0,
            vary_pitch: 0.02,
            vary_level: 0.1,
            layers: vec![
                Layer::Impact {
                    coherence: sheet.0,
                    contact: sheet.1,
                    spread: sheet.2,
                    peak: 0.3,
                    hits: vec![hit(2800.0, 0.03, 1.6, 0.0, 0.0), hit(1700.0, 0.028, 1.6, 0.014, -5.0)],
                    from: FromLevel::Subtle,
                },
                Layer::Knock { freq: 300.0, attack: 0.002, decay: 0.02, peak: 0.03, offset: 0.0, from: FromLevel::Strong },
            ],
        },
        Cue::Toggle => CueSpec {
            gain: 1.22,
            room: 0.0,
            vary_pitch: 0.02,
            vary_level: 0.08,
            layers: vec![
                Layer::Impact {
                    coherence: sheet.0,
                    contact: 0.001,
                    spread: sheet.2,
                    peak: 0.3,
                    hits: vec![hit(1800.0, 0.018, 1.6, 0.0, 0.0), hit(3200.0, 0.016, 1.6, 0.028, -2.0)],
                    from: FromLevel::Subtle,
                },
                Layer::Knock { freq: 280.0, attack: 0.002, decay: 0.03, peak: 0.08, offset: 0.0, from: FromLevel::Subtle },
                Layer::Thud { freq: 150.0, decay: 0.05, peak: 0.3, offset: 0.0, from: FromLevel::Strong },
            ],
        },
        Cue::Open => CueSpec {
            gain: 3.15,
            room: 0.6,
            vary_pitch: 0.015,
            vary_level: 0.06,
            layers: vec![
                Layer::Air { f0: 500.0, f1: 3000.0, attack: 0.03, decay: 0.2, peak: 0.3, from: FromLevel::Subtle },
                Layer::Noise {
                    color: NoiseColor::Pink,
                    filter: FilterKind::Bandpass,
                    frequency: 3600.0,
                    q: 1.0,
                    attack: 0.004,
                    decay: 0.04,
                    sustain: 0.0,
                    release: 0.0,
                    hold: 0.0,
                    peak: 0.3,
                    offset: 0.15,
                    tremolo: None,
                    from: FromLevel::Normal,
                },
                Layer::Struck { freq: 659.25, material: Material::Wood, decay: 0.1, peak: 0.05, offset: 0.16, hardness: 0.0, contact: 0.03, from: FromLevel::Strong },
            ],
        },
        Cue::Close => CueSpec {
            gain: 3.84,
            room: 0.4,
            vary_pitch: 0.015,
            vary_level: 0.06,
            layers: vec![
                Layer::Air { f0: 2800.0, f1: 450.0, attack: 0.008, decay: 0.16, peak: 0.3, from: FromLevel::Subtle },
                Layer::Thud { freq: 240.0, decay: 0.05, peak: 0.14, offset: 0.09, from: FromLevel::Normal },
                Layer::Knock { freq: 160.0, attack: 0.002, decay: 0.04, peak: 0.05, offset: 0.09, from: FromLevel::Strong },
            ],
        },
        Cue::Success => CueSpec {
            gain: 1.49,
            room: 1.0,
            vary_pitch: 0.01,
            vary_level: 0.05,
            layers: vec![
                Layer::Struck { freq: 587.33, material: Material::Wood, decay: 0.22, peak: 0.1, offset: 0.0, hardness: 1100.0, contact: 0.05, from: FromLevel::Subtle },
                Layer::Struck { freq: 880.0, material: Material::Wood, decay: 0.3, peak: 0.09, offset: 0.08, hardness: 1100.0, contact: 0.04, from: FromLevel::Subtle },
                Layer::Noise {
                    color: NoiseColor::Pink,
                    filter: FilterKind::Bandpass,
                    frequency: 2600.0,
                    q: 0.9,
                    attack: 0.004,
                    decay: 0.05,
                    sustain: 0.0,
                    release: 0.0,
                    hold: 0.0,
                    peak: 0.12,
                    offset: 0.0,
                    tremolo: None,
                    from: FromLevel::Normal,
                },
                Layer::Struck { freq: 1174.66, material: Material::Wood, decay: 0.3, peak: 0.06, offset: 0.16, hardness: 0.0, contact: 0.03, from: FromLevel::Strong },
            ],
        },
        Cue::Warning => CueSpec {
            gain: 1.8,
            room: 1.2,
            vary_pitch: 0.01,
            vary_level: 0.05,
            layers: vec![
                Layer::Struck { freq: 659.25, material: Material::Wood, decay: 0.16, peak: 0.1, offset: 0.0, hardness: 1300.0, contact: 0.06, from: FromLevel::Subtle },
                Layer::Struck { freq: 659.25, material: Material::Wood, decay: 0.2, peak: 0.08, offset: 0.14, hardness: 1300.0, contact: 0.05, from: FromLevel::Normal },
                Layer::Knock { freq: 220.0, attack: 0.002, decay: 0.04, peak: 0.12, offset: 0.14, from: FromLevel::Strong },
            ],
        },
        Cue::Error => CueSpec {
            gain: 0.86,
            room: 0.5,
            vary_pitch: 0.01,
            vary_level: 0.05,
            layers: vec![
                Layer::Struck { freq: 277.18, material: Material::Wood, decay: 0.2, peak: 0.16, offset: 0.0, hardness: 800.0, contact: 0.08, from: FromLevel::Subtle },
                Layer::Struck { freq: 233.08, material: Material::Wood, decay: 0.28, peak: 0.16, offset: 0.1, hardness: 800.0, contact: 0.08, from: FromLevel::Subtle },
                Layer::Noise {
                    color: NoiseColor::Pink,
                    filter: FilterKind::Lowpass,
                    frequency: 1400.0,
                    q: 0.7,
                    attack: 0.002,
                    decay: 0.06,
                    sustain: 0.0,
                    release: 0.0,
                    hold: 0.0,
                    peak: 0.12,
                    offset: 0.0,
                    tremolo: None,
                    from: FromLevel::Normal,
                },
                Layer::Thud { freq: 130.0, decay: 0.1, peak: 0.35, offset: 0.1, from: FromLevel::Strong },
            ],
        },
        Cue::Notify => CueSpec {
            gain: 1.88,
            room: 1.2,
            vary_pitch: 0.01,
            vary_level: 0.05,
            layers: vec![
                Layer::Struck { freq: 1174.66, material: Material::Marimba, decay: 0.4, peak: 0.07, offset: 0.0, hardness: 1200.0, contact: 0.04, from: FromLevel::Subtle },
                Layer::Struck { freq: 1760.0, material: Material::Marimba, decay: 0.4, peak: 0.05, offset: 0.1, hardness: 0.0, contact: 0.02, from: FromLevel::Normal },
                Layer::Struck { freq: 587.33, material: Material::Marimba, decay: 0.5, peak: 0.05, offset: 0.0, hardness: 0.0, contact: 0.02, from: FromLevel::Strong },
            ],
        },
        Cue::Loading => CueSpec {
            gain: 4.77,
            room: 1.2,
            vary_pitch: 0.0,
            vary_level: 0.0,
            layers: vec![
                Layer::Noise {
                    color: NoiseColor::Pink,
                    filter: FilterKind::Bandpass,
                    frequency: 1800.0,
                    q: 0.7,
                    attack: 0.35,
                    decay: 0.3,
                    sustain: 0.7,
                    release: 0.5,
                    hold: 1.2,
                    peak: 0.12,
                    offset: 0.0,
                    tremolo: Some((3.1, 0.6)),
                    from: FromLevel::Subtle,
                },
                Layer::Noise {
                    color: NoiseColor::Brown,
                    filter: FilterKind::Lowpass,
                    frequency: 700.0,
                    q: 0.7,
                    attack: 0.45,
                    decay: 0.3,
                    sustain: 0.7,
                    release: 0.6,
                    hold: 1.2,
                    peak: 0.035,
                    offset: 0.0,
                    tremolo: Some((1.9, 0.4)),
                    from: FromLevel::Normal,
                },
                Layer::Tone { freq: 146.83, attack: 0.5, decay: 0.4, sustain: 0.7, release: 0.7, hold: 1.2, peak: 0.012, from: FromLevel::Strong },
            ],
        },
    }
}

fn glass_cue(cue: Cue) -> CueSpec {
    match cue {
        Cue::Tap | Cue::TapRelease => CueSpec {
            gain: 1.0,
            room: 0.35,
            vary_pitch: 0.025,
            vary_level: 0.1,
            layers: vec![
                Layer::Struck { freq: 2480.0, material: Material::Glass, decay: 0.055, peak: 0.11, offset: 0.0, hardness: 3200.0, contact: 0.03, from: FromLevel::Subtle },
                Layer::Knock { freq: 420.0, attack: 0.002, decay: 0.022, peak: 0.035, offset: 0.0, from: FromLevel::Normal },
            ],
        },
        Cue::Select => CueSpec {
            gain: 1.05,
            room: 0.45,
            vary_pitch: 0.02,
            vary_level: 0.08,
            layers: vec![
                Layer::Struck { freq: 1760.0, material: Material::Glass, decay: 0.075, peak: 0.1, offset: 0.0, hardness: 2600.0, contact: 0.02, from: FromLevel::Subtle },
                Layer::Struck { freq: 2349.32, material: Material::Glass, decay: 0.06, peak: 0.065, offset: 0.018, hardness: 2400.0, contact: 0.015, from: FromLevel::Normal },
            ],
        },
        Cue::Toggle => CueSpec {
            gain: 1.12,
            room: 0.4,
            vary_pitch: 0.02,
            vary_level: 0.08,
            layers: vec![
                Layer::Struck { freq: 1318.5, material: Material::Glass, decay: 0.065, peak: 0.11, offset: 0.0, hardness: 2400.0, contact: 0.02, from: FromLevel::Subtle },
                Layer::Struck { freq: 1975.5, material: Material::Glass, decay: 0.08, peak: 0.09, offset: 0.026, hardness: 2400.0, contact: 0.02, from: FromLevel::Subtle },
                Layer::Thud { freq: 180.0, decay: 0.04, peak: 0.14, offset: 0.0, from: FromLevel::Strong },
            ],
        },
        Cue::Open => CueSpec {
            gain: 1.65,
            room: 0.8,
            vary_pitch: 0.015,
            vary_level: 0.05,
            layers: vec![
                Layer::Air { f0: 800.0, f1: 3800.0, attack: 0.022, decay: 0.18, peak: 0.18, from: FromLevel::Subtle },
                Layer::Struck { freq: 1046.5, material: Material::Glass, decay: 0.16, peak: 0.08, offset: 0.07, hardness: 2200.0, contact: 0.01, from: FromLevel::Normal },
            ],
        },
        Cue::Close => CueSpec {
            gain: 1.75,
            room: 0.65,
            vary_pitch: 0.015,
            vary_level: 0.05,
            layers: vec![
                Layer::Air { f0: 3200.0, f1: 620.0, attack: 0.008, decay: 0.14, peak: 0.18, from: FromLevel::Subtle },
                Layer::Struck { freq: 783.99, material: Material::Glass, decay: 0.12, peak: 0.07, offset: 0.05, hardness: 1800.0, contact: 0.01, from: FromLevel::Normal },
            ],
        },
        Cue::Success => CueSpec {
            gain: 1.25,
            room: 1.0,
            vary_pitch: 0.01,
            vary_level: 0.05,
            layers: vec![
                Layer::Struck { freq: 880.0, material: Material::Glass, decay: 0.24, peak: 0.09, offset: 0.0, hardness: 2200.0, contact: 0.02, from: FromLevel::Subtle },
                Layer::Struck { freq: 1318.5, material: Material::Glass, decay: 0.30, peak: 0.08, offset: 0.075, hardness: 2200.0, contact: 0.02, from: FromLevel::Subtle },
                Layer::Struck { freq: 1760.0, material: Material::Glass, decay: 0.32, peak: 0.055, offset: 0.15, hardness: 1800.0, contact: 0.01, from: FromLevel::Strong },
            ],
        },
        Cue::Warning | Cue::Error | Cue::Notify | Cue::Loading => paper_cue(cue),
        Cue::TypeChar | Cue::TypeSpace | Cue::TypeBackspace | Cue::TypeEnter => {
            let mut spec = paper_cue(cue);
            spec.gain *= 0.85;
            spec
        }
    }
}

fn soft_cue(cue: Cue) -> CueSpec {
    let mut spec = paper_cue(cue);
    spec.gain *= 0.72;
    spec.room *= 0.6;
    spec
}

fn spec_for(theme: UiSoundTheme, cue: Cue) -> (RoomSpec, CueSpec) {
    match theme {
        UiSoundTheme::Paper => (paper_room(), paper_cue(cue)),
        UiSoundTheme::Glass => (glass_room(), glass_cue(cue)),
        UiSoundTheme::Soft => (soft_room(), soft_cue(cue)),
    }
}

fn layer_duration(layer: &Layer) -> f32 {
    match layer {
        Layer::Impact { hits, .. } => hits.iter().map(|h| h.at + h.bands.iter().map(|b| b.ring * 5.0).fold(0.05_f32, f32::max)).fold(0.08_f32, f32::max),
        Layer::Noise { offset, attack, decay, hold, release, .. } => offset + attack + decay + hold + release + 0.04,
        Layer::Knock { offset, attack, decay, .. } => offset + attack + decay * 4.5 + 0.02,
        Layer::Thud { offset, decay, .. } => offset + decay * 4.5 + 0.02,
        Layer::Air { attack, decay, .. } => attack + decay * 2.5 + 0.03,
        Layer::Struck { offset, decay, .. } => offset + decay * 4.5 + 0.03,
        Layer::Tone { attack, decay, hold, release, .. } => attack + decay + hold + release + 0.04,
    }
}

fn layer_from(layer: &Layer) -> FromLevel {
    match layer {
        Layer::Impact { from, .. }
        | Layer::Noise { from, .. }
        | Layer::Knock { from, .. }
        | Layer::Thud { from, .. }
        | Layer::Air { from, .. }
        | Layer::Struck { from, .. }
        | Layer::Tone { from, .. } => *from,
    }
}

fn render_cue(theme: UiSoundTheme, level: UiSoundLevel, cue: Cue, seed: u64) -> Vec<f32> {
    let (room_spec, spec) = spec_for(theme, cue);
    let mut rng = Rng::new(seed);
    let pitch_mul = 1.0 + rng.signed() * spec.vary_pitch;
    let level_mul = 1.0 + rng.signed() * spec.vary_level;
    let master = match level {
        UiSoundLevel::Subtle => 0.16,
        UiSoundLevel::Normal => 0.24,
        UiSoundLevel::Strong => 0.30,
    } * spec.gain
        * level_mul;

    let mut max_s = 0.06_f32;
    for l in &spec.layers {
        if layer_from(l).active(level) {
            max_s = max_s.max(layer_duration(l));
        }
    }
    let room_mix = (room_spec.mix * spec.room).clamp(0.0, 0.45);
    if room_mix > 0.002 {
        max_s += room_spec.decay * 1.4;
    }
    let frames = ((max_s * SR_F).ceil() as usize).clamp(512, SR as usize * 3);
    let mut left = vec![0.0_f32; frames];
    let mut right = vec![0.0_f32; frames];

    for layer in &spec.layers {
        if !layer_from(layer).active(level) {
            continue;
        }
        match layer {
            Layer::Impact { coherence, contact, spread, peak, hits, .. } => {
                for h in hits {
                    let start = (h.at * SR_F).round() as usize;
                    if start >= frames {
                        continue;
                    }
                    let contact_n = ((contact * SR_F).round() as usize).max(8);
                    let mut excite_l = vec![0.0_f32; contact_n];
                    let mut excite_r = vec![0.0_f32; contact_n];
                    for i in 0..contact_n {
                        let env = (1.0 - (i as f32 / contact_n as f32)).powi(2);
                        let shared = rng.signed();
                        let dl = rng.signed();
                        let dr = rng.signed();
                        excite_l[i] = (shared * *coherence + dl * (1.0 - *coherence)) * env;
                        excite_r[i] = (shared * *coherence + dr * (1.0 - *coherence)) * env;
                    }
                    let mut band_norm = 0.0_f32;
                    for b in &h.bands {
                        band_norm += b.gain;
                    }
                    let scale = *peak / band_norm.max(0.25);
                    for (bi, b) in h.bands.iter().enumerate() {
                        let f = (b.freq * pitch_mul).clamp(40.0, SR_F * 0.45);
                        let ring = b.ring.max(0.003);
                        let q = (std::f32::consts::PI * f * ring * 0.35).clamp(1.2, 26.0);
                        let detune = 1.0 + ((*spread * 0.0008) * if bi % 2 == 0 { 1.0 } else { -1.0 });
                        let mut fl = Biquad::bandpass(f, q);
                        let mut fr = Biquad::bandpass((f * detune).clamp(40.0, SR_F * 0.45), q);
                        let tail = ((ring * 5.2 * SR_F).ceil() as usize).min(frames - start);
                        let g = b.gain * scale * 2.2;
                        for i in 0..tail {
                            let xl = if i < contact_n { excite_l[i] } else { 0.0 };
                            let xr = if i < contact_n { excite_r[i] } else { 0.0 };
                            let env = (-((i as f32) / (ring * SR_F))).exp();
                            left[start + i] += fl.tick(xl) * g * (0.45 + 0.55 * env);
                            right[start + i] += fr.tick(xr) * g * (0.45 + 0.55 * env);
                        }
                    }
                }
            }
            Layer::Noise { color, filter, frequency, q, attack, decay, sustain, release, hold, peak, offset, tremolo, .. } => {
                let start = (offset * SR_F).round() as usize;
                if start >= frames {
                    continue;
                }
                let mut ngen = NoiseGen::new(*color);
                let f = (frequency * pitch_mul).clamp(40.0, SR_F * 0.45);
                let mut fl = match filter {
                    FilterKind::Bandpass => Biquad::bandpass(f, *q),
                    FilterKind::Lowpass => Biquad::lowpass(f, *q),
                };
                let mut fr = match filter {
                    FilterKind::Bandpass => Biquad::bandpass((f * 1.006).clamp(40.0, SR_F * 0.45), *q),
                    FilterKind::Lowpass => Biquad::lowpass((f * 1.006).clamp(40.0, SR_F * 0.45), *q),
                };
                let total_s = attack + decay + hold + release;
                let n = ((total_s * SR_F).ceil() as usize).min(frames - start);
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let mut env = if *attack > 0.0 && t < *attack {
                        t / *attack
                    } else if t < *attack + *decay {
                        let u = (t - *attack) / decay.max(0.001);
                        if *sustain > 0.0 { 1.0 + (*sustain - 1.0) * u } else { (-u * 4.5).exp() }
                    } else if t < *attack + *decay + *hold {
                        *sustain
                    } else if *release > 0.0 {
                        let u = ((t - *attack - *decay - *hold) / *release).clamp(0.0, 1.0);
                        *sustain * (1.0 - u)
                    } else {
                        0.0
                    };
                    if let Some((rate, depth)) = *tremolo {
                        env *= 1.0 - depth * 0.5 * (1.0 - (TAU * rate * t).cos());
                    }
                    let x = ngen.tick(&mut rng);
                    let g = *peak * env;
                    left[start + i] += fl.tick(x) * g;
                    right[start + i] += fr.tick(x) * g;
                }
            }
            Layer::Knock { freq, attack, decay, peak, offset, .. } => {
                let start = (offset * SR_F).round() as usize;
                if start >= frames {
                    continue;
                }
                let n = (((attack + decay * 4.5) * SR_F).ceil() as usize).min(frames - start);
                let mut ph = 0.0_f32;
                let f0 = freq * pitch_mul;
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let f = f0 * (1.0 + 0.55 * (-t / (decay * 0.25).max(0.003)).exp());
                    ph += TAU * f / SR_F;
                    let env = if *attack > 0.0 && t < *attack { t / *attack } else { (-(t - *attack).max(0.0) / decay.max(0.004)).exp() };
                    let s = ph.sin() * env * *peak;
                    left[start + i] += s;
                    right[start + i] += s;
                }
            }
            Layer::Thud { freq, decay, peak, offset, .. } => {
                let start = (offset * SR_F).round() as usize;
                if start >= frames {
                    continue;
                }
                let n = (((decay * 4.5) * SR_F).ceil() as usize).min(frames - start);
                let mut ph = 0.0_f32;
                let f0 = freq * pitch_mul;
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let f = f0 * (0.65 + 0.95 * (-t / (decay * 0.35).max(0.004)).exp());
                    ph += TAU * f / SR_F;
                    let env = (1.0 - (-t / 0.0025).exp()) * (-t / decay.max(0.005)).exp();
                    let s = ph.sin() * env * *peak;
                    left[start + i] += s;
                    right[start + i] += s;
                }
            }
            Layer::Air { f0, f1, attack, decay, peak, .. } => {
                let mut ngen = NoiseGen::new(NoiseColor::Pink);
                let mut fl = Biquad::bandpass(*f0, 1.35);
                let mut fr = Biquad::bandpass(*f0 * 1.02, 1.35);
                let total = attack + decay;
                let n = ((total * 1.6 * SR_F).ceil() as usize).min(frames);
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let u = (t / total.max(0.01)).clamp(0.0, 1.0);
                    if i % 16 == 0 {
                        let f = (f0 * (f1 / f0.max(20.0)).powf(u) * pitch_mul).clamp(40.0, SR_F * 0.45);
                        fl.set_bandpass(f, 1.35);
                        fr.set_bandpass((f * 1.015).clamp(40.0, SR_F * 0.45), 1.35);
                    }
                    let env = if *attack > 0.0 && t < *attack { t / *attack } else { (-(t - *attack).max(0.0) / (decay * 0.52).max(0.01)).exp() };
                    let x = ngen.tick(&mut rng);
                    let g = *peak * env * 0.55;
                    left[i] += fl.tick(x) * g;
                    right[i] += fr.tick(x) * g;
                }
            }
            Layer::Struck { freq, material, decay, peak, offset, hardness, contact, .. } => {
                let start = (offset * SR_F).round() as usize;
                if start >= frames {
                    continue;
                }
                let n = (((decay * 4.5) * SR_F).ceil() as usize).min(frames - start);
                let partials: &[(f32, f32, f32)] = match material {
                    Material::Wood => &[(1.0, 1.0, 1.0), (2.756, 0.36, 0.42), (5.404, 0.12, 0.18)],
                    Material::Marimba => &[(1.0, 1.0, 1.0), (3.98, 0.28, 0.48), (9.2, 0.08, 0.16)],
                    Material::Glass => &[(1.0, 1.0, 1.0), (2.32, 0.44, 0.65), (4.18, 0.20, 0.38)],
                };
                let f0 = freq * pitch_mul;
                let mut click_lp = if *hardness > 10.0 { Some(Biquad::lowpass(*hardness, 0.8)) } else { None };
                let mut phases = [0.0_f32; 3];
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let atk = (t / 0.0018).min(1.0);
                    let mut sig = 0.0_f32;
                    for (pi, &(ratio, amp, d_mul)) in partials.iter().enumerate() {
                        let pf = f0 * ratio;
                        if pf < SR_F * 0.45 {
                            phases[pi] += TAU * pf / SR_F;
                            let env = (-t / (decay * d_mul).max(0.006)).exp();
                            sig += phases[pi].sin() * amp * env;
                        }
                    }
                    let mut click = 0.0_f32;
                    if *contact > 0.0 && t < 0.012 {
                        let raw = rng.signed() * (-t / 0.0028).exp() * *contact;
                        click = match click_lp.as_mut() {
                            Some(lp) => lp.tick(raw),
                            None => raw * 0.5,
                        };
                    }
                    let s = (sig * atk + click) * *peak;
                    left[start + i] += s;
                    right[start + i] += s;
                }
            }
            Layer::Tone { freq, attack, decay, sustain, release, hold, peak, .. } => {
                let total_s = attack + decay + hold + release;
                let n = ((total_s * SR_F).ceil() as usize).min(frames);
                let mut ph = 0.0_f32;
                let f = freq * pitch_mul;
                for i in 0..n {
                    let t = i as f32 / SR_F;
                    let env = if *attack > 0.0 && t < *attack {
                        t / *attack
                    } else if t < *attack + *decay {
                        let u = (t - *attack) / decay.max(0.001);
                        1.0 + (*sustain - 1.0) * u
                    } else if t < *attack + *decay + *hold {
                        *sustain
                    } else if *release > 0.0 {
                        let u = ((t - *attack - *decay - *hold) / *release).clamp(0.0, 1.0);
                        *sustain * (1.0 - u)
                    } else {
                        0.0
                    };
                    ph += TAU * f / SR_F;
                    let s = ph.sin() * env * *peak;
                    left[i] += s;
                    right[i] += s;
                }
            }
        }
    }

    if room_mix > 0.002 {
        apply_room(&mut left, &mut right, &room_spec, room_mix);
    }

    let mut out = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let l = (left[i] * master).tanh();
        let r = (right[i] * master).tanh();
        out.push(l);
        out.push(r);
    }
    out
}

fn apply_room(left: &mut [f32], right: &mut [f32], spec: &RoomSpec, mix: f32) {
    let n = left.len();
    let comb_l = [1116usize, 1188, 1277, 1356];
    let comb_r = [1139usize, 1211, 1300, 1379];
    let fb = (0.001_f32.powf(0.028 / spec.decay.max(0.06))).clamp(0.2, 0.88);
    let damp = spec.damping.clamp(0.1, 0.95);
    let mut wet_l = vec![0.0_f32; n];
    let mut wet_r = vec![0.0_f32; n];

    for c in 0..4 {
        let mut buf_l = vec![0.0_f32; comb_l[c]];
        let mut buf_r = vec![0.0_f32; comb_r[c]];
        let (mut idx_l, mut idx_r) = (0usize, 0usize);
        let (mut lp_l, mut lp_r) = (0.0_f32, 0.0_f32);
        for i in 0..n {
            let yl = buf_l[idx_l];
            lp_l = yl * (1.0 - damp) + lp_l * damp;
            buf_l[idx_l] = left[i] + lp_l * fb;
            idx_l = (idx_l + 1) % buf_l.len();
            wet_l[i] += yl * 0.25;

            let yr = buf_r[idx_r];
            lp_r = yr * (1.0 - damp) + lp_r * damp;
            buf_r[idx_r] = right[i] + lp_r * fb;
            idx_r = (idx_r + 1) % buf_r.len();
            wet_r[i] += yr * 0.25;
        }
    }

    let mut tone_l = Biquad::lowpass(spec.tone, 0.707);
    let mut tone_r = Biquad::lowpass(spec.tone, 0.707);
    for i in 0..n {
        left[i] += tone_l.tick(wet_l[i]) * mix;
        right[i] += tone_r.tick(wet_r[i]) * mix;
    }
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static TYPING_ENABLED: AtomicBool = AtomicBool::new(true);
static THEME: AtomicU8 = AtomicU8::new(0);
static LEVEL: AtomicU8 = AtomicU8::new(1);
static SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

enum Msg {
    Play { theme: UiSoundTheme, level: UiSoundLevel, cue: Cue, seed: u64 },
    SetDevice(Option<String>),
}

static TX: OnceLock<Sender<Msg>> = OnceLock::new();
static LAST_CUE: OnceLock<Mutex<[Option<Instant>; Cue::COUNT]>> = OnceLock::new();

fn sender() -> &'static Sender<Msg> {
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Msg>();
        let _ = thread::Builder::new().name("glint-ui-sfx".into()).spawn(move || {
            let mut sink: Option<MixerDeviceSink> = None;
            let mut device_name: Option<String> = None;
            loop {
                match rx.recv_timeout(IDLE_CLOSE) {
                    Ok(Msg::SetDevice(dev)) => {
                        if device_name != dev {
                            device_name = dev;
                            sink = None;
                        }
                    }
                    Ok(Msg::Play { theme, level, cue, seed }) => {
                        if sink.is_none() {
                            sink = open_ui_sink(device_name.as_deref());
                        }
                        if let Some(s) = sink.as_ref() {
                            let pcm = render_cue(theme, level, cue, seed);
                            s.mixer().add(PcmSource { samples: pcm, pos: 0 });
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        sink = None;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        tx
    })
}

fn open_ui_sink(device_name: Option<&str>) -> Option<MixerDeviceSink> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    let chosen = device_name.and_then(|wanted| rodio::cpal::default_host().output_devices().ok()?.find(|d| d.description().ok().is_some_and(|desc| desc.name() == wanted)));
    let builder = match chosen {
        Some(dev) => DeviceSinkBuilder::from_device(dev).or_else(|_| DeviceSinkBuilder::from_default_device()),
        None => DeviceSinkBuilder::from_default_device(),
    }
    .ok()?;
    #[cfg(target_os = "android")]
    let builder = builder.with_buffer_size(rodio::cpal::BufferSize::Default);
    let mut sink = builder.open_sink_or_fallback().ok()?;
    sink.log_on_drop(false);
    Some(sink)
}

fn theme_to_u8(theme: UiSoundTheme) -> u8 {
    match theme {
        UiSoundTheme::Paper => 0,
        UiSoundTheme::Glass => 1,
        UiSoundTheme::Soft => 2,
    }
}

fn theme_from_u8(v: u8) -> UiSoundTheme {
    match v {
        1 => UiSoundTheme::Glass,
        2 => UiSoundTheme::Soft,
        _ => UiSoundTheme::Paper,
    }
}

fn level_to_u8(level: UiSoundLevel) -> u8 {
    match level {
        UiSoundLevel::Subtle => 0,
        UiSoundLevel::Normal => 1,
        UiSoundLevel::Strong => 2,
    }
}

fn level_from_u8(v: u8) -> UiSoundLevel {
    match v {
        0 => UiSoundLevel::Subtle,
        2 => UiSoundLevel::Strong,
        _ => UiSoundLevel::Normal,
    }
}

pub fn configure(enabled: bool, theme: UiSoundTheme, level: UiSoundLevel, typing: bool, output_device: Option<&str>) {
    ENABLED.store(enabled, Ordering::Relaxed);
    TYPING_ENABLED.store(typing, Ordering::Relaxed);
    THEME.store(theme_to_u8(theme), Ordering::Relaxed);
    LEVEL.store(level_to_u8(level), Ordering::Relaxed);
    if let Some(tx) = TX.get() {
        let _ = tx.send(Msg::SetDevice(output_device.map(str::to_owned)));
    }
}

pub fn play(cue: Cue) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if cue.is_typing() && !TYPING_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let min_ms = cue.min_interval_ms();
    if min_ms > 0 {
        let table = LAST_CUE.get_or_init(|| Mutex::new([None; Cue::COUNT]));
        if let Ok(mut guard) = table.lock() {
            let now = Instant::now();
            if let Some(prev) = guard[cue as usize]
                && now.duration_since(prev) < Duration::from_millis(min_ms)
            {
                return;
            }
            guard[cue as usize] = Some(now);
        }
    }
    let theme = theme_from_u8(THEME.load(Ordering::Relaxed));
    let level = level_from_u8(LEVEL.load(Ordering::Relaxed));
    let seed = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let _ = sender().send(Msg::Play { theme, level, cue, seed });
}

pub fn preview(theme: UiSoundTheme, level: UiSoundLevel, cue: Cue) {
    let seed = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let _ = sender().send(Msg::Play { theme, level, cue, seed });
}
