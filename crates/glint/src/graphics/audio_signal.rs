use crate::app::State;

pub(super) struct Song {
    pub(super) peak: [f32; 2],
    pub(super) peak_primed: bool,
}

impl Song {
    pub(super) fn new() -> Song {
        Song { peak: [0.5, 0.5], peak_primed: false }
    }
}

pub(super) struct Smooth {
    pub(super) pal: [[f32; 3]; 3],
    pub(super) accent: [f32; 3],
    pub(super) level: f32,
    pub(super) beat: f32,
    primed: bool,
    pub(super) norm: [f32; 4],
    range: [[f32; 2]; 4],
    since_onset: f32,
    pulse: f32,
    pub(super) tempo: f32,
    pub(super) octave: f32,
    pub(super) wave_bass: f32,
    pub(super) wave_mids: f32,
    pub(super) wave_highs: f32,
}

impl Smooth {
    const ONSET_GAP_S: f32 = 0.30;

    pub(super) fn new() -> Smooth {
        Smooth {
            pal: [[0.0; 3]; 3],
            accent: [0.6, 0.5, 1.0],
            level: 0.0,
            beat: 0.0,
            primed: false,
            norm: [0.0; 4],
            range: [[0.0, 0.1]; 4],
            since_onset: 1.0,
            pulse: 0.0,
            tempo: 120.0,
            octave: 0.45,
            wave_bass: 0.0,
            wave_mids: 0.0,
            wave_highs: 0.0,
        }
    }

    fn listen(&mut self, dt: f32, st: &State) {
        let mean = |b: &[f32; 32], r: std::ops::Range<usize>| b[r.clone()].iter().sum::<f32>() / r.len() as f32;
        let b = &st.spectrum;
        let raw = [mean(b, 0..5), mean(b, 5..16), mean(b, 16..32), st.level.clamp(0.0, 1.0)];
        let on = st.player.playing && raw[3] > 0.002;
        for (j, x) in raw.into_iter().enumerate() {
            let [lo, hi] = &mut self.range[j];
            if on {
                *lo = if x < *lo { x } else { *lo + (x - *lo) * (1.0 - (-dt * 0.35).exp()) };
                *hi = if x > *hi { x } else { *hi + (x - *hi) * (1.0 - (-dt * 0.22).exp()) };
            }
            let span = (*hi - *lo).max(0.06);
            let n = if on { ((x - *lo) / span).clamp(0.0, 1.0) } else { 0.0 };
            let k = 1.0 - (-dt * if n > self.norm[j] { 10.0 } else { 4.0 }).exp();
            self.norm[j] += (n - self.norm[j]) * k;
        }
        let smooth_band = |cur: &mut f32, tgt: f32, atk: f32, rel: f32| {
            let rate = if tgt > *cur { atk } else { rel };
            *cur += (tgt - *cur) * (1.0 - (-dt * rate).exp());
        };
        smooth_band(&mut self.wave_bass, self.norm[0], 5.5, 2.2);
        smooth_band(&mut self.wave_mids, self.norm[1], 4.2, 2.0);
        smooth_band(&mut self.wave_highs, self.norm[2], 7.5, 3.2);
        let mut w_sum = 0.0f32;
        let mut s_sum = 0.0f32;
        for (i, &val) in b.iter().enumerate() {
            let v = val.max(0.0);
            w_sum += (i as f32 / 31.0) * v;
            s_sum += v;
        }
        let oct_target = if on && s_sum > 0.02 { (w_sum / s_sum).clamp(0.0, 1.0) } else { 0.45 };
        self.octave += (oct_target - self.octave) * (1.0 - (-dt * 1.8).exp());
        let hit = st.drive.onset;
        self.since_onset += dt;
        if on && self.since_onset > Self::ONSET_GAP_S && hit > 0.45 {
            let period = self.since_onset;
            if (0.25..=1.5).contains(&period) {
                let target = (60.0 / period).clamp(60.0, 180.0);
                self.tempo += (target - self.tempo) * 0.18;
            }
            self.since_onset = 0.0;
            self.pulse = self.pulse.max(hit.clamp(0.45, 1.0));
        }
        self.pulse *= (-dt * 2.6).exp();
        if !on {
            self.pulse *= (-dt * 6.0).exp();
        }
    }

    pub(super) fn stirring(&self) -> bool {
        self.pulse > 0.01 || self.norm.iter().any(|n| *n > 0.01)
    }

    pub(super) fn update(&mut self, dt: f32, st: &State) {
        let target = st.palette;
        let pal_target = [target.colors[0], target.colors[2], target.colors[4]];
        if !self.primed {
            self.pal = pal_target;
            self.accent = target.accent;
            self.primed = true;
        }
        let k = 1.0 - (-dt * 2.4).exp();
        for (c, t) in self.pal.iter_mut().zip(pal_target) {
            for i in 0..3 {
                c[i] += (t[i] - c[i]) * k;
            }
        }
        for i in 0..3 {
            self.accent[i] += (target.accent[i] - self.accent[i]) * k;
        }
        let a = 1.0 - (-dt * 12.0).exp();
        self.level += (st.level.clamp(0.0, 1.0) - self.level) * a;
        self.listen(dt, st);
        let d = &st.drive;
        self.beat = (self.beat * (-dt * 5.5).exp()).max(d.kick).max(0.75 * d.snare).max(self.pulse * 0.9);
    }
}
