use std::collections::HashMap;
use std::sync::atomic::Ordering;

use super::{SNOW_ADD_MINS, SNOW_BLIZZARD_GEN, SNOW_CLEAR_GEN};

pub const DRIFT_N: usize = 128;
pub const PUFF_MAX: usize = 48;
const MAX_CAPS: usize = 128;
const ACCUM_PT_PER_SEC: f32 = 3.5 / 300.0;
const DRIFT_MAX_DESKTOP: f32 = 26.0;
const DRIFT_MAX_MOBILE: f32 = 15.0;
const CAP_MAX_DESKTOP: f32 = 6.5;
const CAP_MAX_MOBILE: f32 = 4.5;
const CAP_PRUNE_FRAMES: u64 = 120;

#[derive(Clone, Copy)]
struct SnowCap {
    depth: f32,
    flash: f32,
    last_seen: u64,
    seed: f32,
}

#[derive(Clone, Copy, Default)]
struct SnowPuff {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    life: f32,
    max_life: f32,
}

fn cap_seed(id: u64) -> f32 {
    let mut h = id.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    (h & 0x00ff_ffff) as f32 * (1.0 / 16_777_216.0)
}

fn dune_profile(u: f32, t: f32) -> f32 {
    let w1 = (u * std::f32::consts::TAU * 2.0 + 0.7).sin() * 0.22;
    let w2 = (u * std::f32::consts::TAU * 5.0 - 1.3).cos() * 0.14;
    let w3 = (u * std::f32::consts::TAU * 9.0 + t * 0.015).sin() * 0.08;
    let edge_swell = 0.16 * (1.0 - (u * 2.0 - 1.0).abs().powf(0.85)).max(0.0);
    (0.82 + w1 + w2 + w3 - edge_swell * 0.25).clamp(0.42, 1.38)
}

pub struct SnowSim {
    drift: [f32; DRIFT_N],
    disturb: [f32; DRIFT_N],
    caps: HashMap<u64, SnowCap>,
    puffs: [SnowPuff; PUFF_MAX],
    prev_ptr: Option<[f32; 2]>,
    pub ptr_vel: [f32; 2],
    pub gust: f32,
    pub gust_dir: f32,
    frame: u64,
    rng: u32,
    seeded_live: bool,
    seeded_headless: bool,
    last_clear_gen: u32,
    last_blizz_gen: u32,
}

impl SnowSim {
    pub fn new() -> SnowSim {
        SnowSim {
            drift: [0.0; DRIFT_N],
            disturb: [0.0; DRIFT_N],
            caps: HashMap::new(),
            puffs: [SnowPuff::default(); PUFF_MAX],
            prev_ptr: None,
            ptr_vel: [0.0; 2],
            gust: 0.0,
            gust_dir: 1.0,
            frame: 0,
            rng: 0x6a09_e667,
            seeded_live: false,
            seeded_headless: false,
            last_clear_gen: SNOW_CLEAR_GEN.load(Ordering::Relaxed),
            last_blizz_gen: SNOW_BLIZZARD_GEN.load(Ordering::Relaxed),
        }
    }

    pub fn clear(&mut self) {
        self.drift = [0.0; DRIFT_N];
        self.disturb = [0.0; DRIFT_N];
        self.caps.clear();
        self.puffs = [SnowPuff::default(); PUFF_MAX];
        self.prev_ptr = None;
        self.ptr_vel = [0.0; 2];
        self.gust = 0.0;
        self.seeded_live = false;
        self.seeded_headless = false;
    }

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x.max(1);
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    fn seed_drift(&mut self, base_lo: f32, base_hi: f32, drift_max: f32) {
        for (i, d) in self.drift.iter_mut().enumerate() {
            let u = i as f32 / (DRIFT_N - 1) as f32;
            let wave =
                (u * std::f32::consts::TAU * 2.0 + 0.6).sin() * 0.5 + (u * std::f32::consts::TAU * 5.0 - 1.1).cos() * 0.3 + (u * std::f32::consts::TAU * 8.0 + 2.2).sin() * 0.2;
            let f = (wave * 0.5 + 0.5).clamp(0.0, 1.0);
            *d = (base_lo + (base_hi - base_lo) * f).clamp(0.0, drift_max);
        }
    }

    fn spawn_puff(&mut self, x_norm: f32, y_norm: f32, vx_pt: f32, vy_pt: f32, r_pt: f32, max_life: f32) {
        let slot = self.puffs.iter().position(|p| p.life <= 0.0).unwrap_or_else(|| {
            let mut oldest = 0usize;
            let mut min_rem = f32::MAX;
            for (idx, p) in self.puffs.iter().enumerate() {
                if p.life < min_rem {
                    min_rem = p.life;
                    oldest = idx;
                }
            }
            oldest
        });
        self.puffs[slot] = SnowPuff { x: x_norm.clamp(-0.04, 1.04), y: y_norm.clamp(-0.04, 1.04), vx: vx_pt, vy: vy_pt, r: r_pt, life: max_life, max_life };
    }

    pub fn active_puffs(&self) -> usize {
        self.puffs.iter().filter(|p| p.life > 0.0).count()
    }

    pub fn trigger_gust(&mut self, dir: f32) {
        self.gust = 1.0;
        self.gust_dir = if dir < 0.0 { -1.0 } else { 1.0 };
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, t: f32, win_size: [f32; 2], density: f32, active: bool, reduced: bool, headless: bool, ptr_pt: Option<[f32; 2]>) {
        self.frame = self.frame.wrapping_add(1);
        let win_w = win_size[0].max(1.0);
        let win_h = win_size[1].max(1.0);
        let dens = density.clamp(0.15, 2.5);

        if !active {
            self.prev_ptr = ptr_pt;
            self.ptr_vel = [0.0; 2];
            self.gust = 0.0;
            return;
        }

        let mobile = win_w < 720.0;
        let drift_max = if mobile { DRIFT_MAX_MOBILE } else { DRIFT_MAX_DESKTOP };
        let cap_max = if mobile { CAP_MAX_MOBILE } else { CAP_MAX_DESKTOP };

        if headless {
            if !self.seeded_headless {
                self.seeded_headless = true;
                let (lo, hi) = if mobile { (7.5, 11.0) } else { (10.5, 15.5) };
                self.seed_drift(lo, hi, drift_max);
            }
        } else if !self.seeded_live {
            self.seeded_live = true;
            let (lo, hi) = if mobile { (1.2, 2.2) } else { (1.8, 3.2) };
            self.seed_drift(lo, hi, drift_max);
        }

        let clear_gen = SNOW_CLEAR_GEN.load(Ordering::Relaxed);
        if clear_gen != self.last_clear_gen {
            self.last_clear_gen = clear_gen;
            let dir = if self.next_rand() > 0.5 { 1.0 } else { -1.0 };
            self.trigger_gust(dir);
            for i in 0..24 {
                let px = self.next_rand();
                let py = 0.93 + self.next_rand() * 0.06;
                let vx = self.gust_dir * (160.0 + self.next_rand() * 240.0);
                let vy = -(55.0 + self.next_rand() * 95.0);
                let r = 1.1 + self.next_rand() * 1.3;
                self.spawn_puff(px, py, vx, vy, r, 0.50 + (i % 5) as f32 * 0.10);
            }
        }

        let blizz_gen = SNOW_BLIZZARD_GEN.load(Ordering::Relaxed);
        if blizz_gen != self.last_blizz_gen {
            self.last_blizz_gen = blizz_gen;
            let bonus = if mobile { 3.5 } else { 5.5 };
            for (i, d) in self.drift.iter_mut().enumerate() {
                let u = i as f32 / (DRIFT_N - 1) as f32;
                *d = (*d + bonus * dune_profile(u, t)).min(drift_max);
            }
            for cap in self.caps.values_mut() {
                cap.depth = (cap.depth + 2.0).min(cap_max);
                cap.flash = 0.65;
            }
        }

        let add_bits = SNOW_ADD_MINS.swap(0, Ordering::Relaxed);
        if add_bits != 0 {
            let mins = f32::from_bits(add_bits).clamp(0.0, 60.0);
            let add_secs = mins * 60.0;
            for (i, d) in self.drift.iter_mut().enumerate() {
                let u = i as f32 / (DRIFT_N - 1) as f32;
                *d = (*d + ACCUM_PT_PER_SEC * dens * dune_profile(u, t) * add_secs).min(drift_max);
            }
            for cap in self.caps.values_mut() {
                cap.depth = (cap.depth + ACCUM_PT_PER_SEC * dens * add_secs).min(cap_max);
            }
        }

        if let Some(p) = ptr_pt {
            if let Some(prev) = self.prev_ptr
                && dt > 1e-4
            {
                let rx = ((p[0] - prev[0]) / dt).clamp(-2400.0, 2400.0);
                let ry = ((p[1] - prev[1]) / dt).clamp(-2400.0, 2400.0);
                let k = (1.0 - (-dt * 18.0).exp()).clamp(0.0, 1.0);
                self.ptr_vel[0] += (rx - self.ptr_vel[0]) * k;
                self.ptr_vel[1] += (ry - self.ptr_vel[1]) * k;
            }
            self.prev_ptr = Some(p);
        } else {
            self.prev_ptr = None;
            let decay = (-dt * 8.0).exp();
            self.ptr_vel[0] *= decay;
            self.ptr_vel[1] *= decay;
        }

        if !reduced {
            let growth = ACCUM_PT_PER_SEC * dens * dt;
            for (i, d) in self.drift.iter_mut().enumerate() {
                let u = i as f32 / (DRIFT_N - 1) as f32;
                *d = (*d + growth * dune_profile(u, t)).min(drift_max);
                self.disturb[i] *= (-dt * 1.9).exp();
            }

            if self.gust > 0.005 {
                let g = self.gust;
                let dir = self.gust_dir;
                let shave = (6.5 + 8.5 * g) * dt;
                for i in 0..DRIFT_N {
                    let old = self.drift[i];
                    if old > 0.8 {
                        let next = (old - shave * (0.45 + 0.55 * g)).max(0.4);
                        self.drift[i] = next;
                        if old - next > 0.01 {
                            self.disturb[i] = (self.disturb[i] + (old - next) * 0.35).min(1.0);
                        }
                    }
                }
                if self.next_rand() < g * 0.82 {
                    let px = self.next_rand();
                    let py = 0.90 + self.next_rand() * 0.09;
                    let vx = dir * (190.0 + self.next_rand() * 240.0) * g;
                    let vy = -(45.0 + self.next_rand() * 75.0) * g;
                    let r = 0.95 + self.next_rand() * 1.25;
                    let life = 0.44 + self.next_rand() * 0.32;
                    self.spawn_puff(px, py, vx, vy, r, life);
                }
                for cap in self.caps.values_mut() {
                    if cap.depth > 0.1 {
                        cap.depth = (cap.depth - (4.2 * g) * dt).max(0.0);
                        cap.flash = cap.flash.max(g * 0.55);
                    }
                }
                self.gust = (self.gust - dt * 0.72).max(0.0);
            } else {
                self.gust = 0.0;
            }

            if let Some(p) = ptr_pt
                && p[0] >= 0.0
                && p[0] <= win_w
                && p[1] >= 0.0
                && p[1] <= win_h
            {
                let speed = (self.ptr_vel[0] * self.ptr_vel[0] + self.ptr_vel[1] * self.ptr_vel[1]).sqrt();
                let center_idx = ((p[0] / win_w).clamp(0.0, 1.0) * (DRIFT_N - 1) as f32).round() as usize;
                let local_h = self.drift[center_idx];
                let from_bottom = win_h - p[1];
                if local_h > 0.6 && from_bottom >= 0.0 && from_bottom <= local_h + 2.5 && speed > 55.0 {
                    let brush_pt = if mobile { 26.0 } else { 22.0 };
                    let brush_cols = ((brush_pt / win_w) * DRIFT_N as f32).ceil().clamp(2.0, 10.0) as isize;
                    let strength = ((speed - 55.0) / 560.0).clamp(0.14, 1.15) * dt * 20.0;
                    let push_dir = if self.ptr_vel[0].abs() > 20.0 { self.ptr_vel[0].signum() as isize } else { 1 };
                    let mut scooped = 0.0f32;
                    for off in -brush_cols..=brush_cols {
                        let idx = center_idx as isize + off;
                        if idx < 0 || idx >= DRIFT_N as isize {
                            continue;
                        }
                        let dist_f = (off as f32) / (brush_cols as f32 + 0.5);
                        let falloff = (-dist_f * dist_f * 2.2).exp();
                        let take = (self.drift[idx as usize] - 0.15).max(0.0).min(strength * falloff);
                        if take > 0.001 {
                            self.drift[idx as usize] -= take;
                            self.disturb[idx as usize] = (self.disturb[idx as usize] + take * 0.42).min(1.0);
                            scooped += take;
                        }
                    }
                    if scooped > 0.018 {
                        let berm = scooped * 0.22;
                        const WEIGHTS: [f32; 5] = [0.30, 0.28, 0.20, 0.13, 0.09];
                        for (step, &w) in WEIGHTS.iter().enumerate() {
                            let target = (center_idx as isize + push_dir * (brush_cols + 1 + step as isize)).clamp(0, DRIFT_N as isize - 1) as usize;
                            self.drift[target] = (self.drift[target] + berm * w).min(drift_max);
                        }
                        let lo = (center_idx as isize - brush_cols - 6).max(1) as usize;
                        let hi = (center_idx as isize + brush_cols + 6).min(DRIFT_N as isize - 2) as usize;
                        if lo <= hi {
                            let mut tmp = [0.0f32; DRIFT_N];
                            for _ in 0..2 {
                                tmp[lo..=hi].copy_from_slice(&self.drift[lo..=hi]);
                                for i in lo..=hi {
                                    let left = if i == lo { self.drift[i - 1] } else { tmp[i - 1] };
                                    let right = if i == hi { self.drift[i + 1] } else { tmp[i + 1] };
                                    self.drift[i] = left * 0.20 + tmp[i] * 0.60 + right * 0.20;
                                }
                            }
                        }
                        let count = if speed > 420.0 {
                            4
                        } else if speed > 220.0 {
                            3
                        } else {
                            2
                        };
                        for _ in 0..count {
                            let jx = (self.next_rand() - 0.5) * 18.0;
                            let r1 = self.next_rand();
                            let r2 = self.next_rand();
                            let r3 = self.next_rand();
                            let r4 = self.next_rand();
                            let r5 = self.next_rand();
                            let r6 = self.next_rand();
                            let px = (p[0] + jx) / win_w;
                            let py = (win_h - local_h * (0.35 + 0.50 * r1)) / win_h;
                            let vx = self.ptr_vel[0] * (0.18 + 0.22 * r2) + (r3 - 0.5) * 42.0;
                            let vy = -(22.0 + r4 * 48.0) + self.ptr_vel[1] * 0.08;
                            let r = 0.85 + r5 * 1.15;
                            let life = 0.38 + r6 * 0.36;
                            self.spawn_puff(px, py, vx, vy, r, life);
                        }
                    }
                }
            }

            let max_slope = 1.15;
            for i in 0..DRIFT_N - 1 {
                let diff = self.drift[i] - self.drift[i + 1];
                if diff > max_slope {
                    let move_amt = (diff - max_slope) * 0.22;
                    self.drift[i] -= move_amt;
                    self.drift[i + 1] += move_amt;
                } else if diff < -max_slope {
                    let move_amt = (-diff - max_slope) * 0.22;
                    self.drift[i] += move_amt;
                    self.drift[i + 1] -= move_amt;
                }
            }
            for i in (0..DRIFT_N - 1).rev() {
                let diff = self.drift[i] - self.drift[i + 1];
                if diff > max_slope {
                    let move_amt = (diff - max_slope) * 0.22;
                    self.drift[i] -= move_amt;
                    self.drift[i + 1] += move_amt;
                } else if diff < -max_slope {
                    let move_amt = (-diff - max_slope) * 0.22;
                    self.drift[i] += move_amt;
                    self.drift[i + 1] -= move_amt;
                }
            }

            let base_wind = (t * 0.35).sin() * 10.0 + self.gust * self.gust_dir * 180.0;
            for (idx, p) in self.puffs.iter_mut().enumerate() {
                if p.life <= 0.0 {
                    continue;
                }
                p.life -= dt;
                if p.life <= 0.0 {
                    continue;
                }
                let drag = (-dt * 4.0).exp();
                let flutter = (t * 7.0 + idx as f32 * 1.9).sin() * 14.0;
                p.vx = p.vx * drag + (base_wind + flutter - p.vx) * (dt * 1.6).min(1.0);
                p.vy = p.vy * drag + 68.0 * dt;
                p.x += (p.vx * dt) / win_w;
                p.y += (p.vy * dt) / win_h;
                if p.y > 1.02 || p.x < -0.06 || p.x > 1.06 {
                    p.life = 0.0;
                }
            }
        }

        if self.frame.is_multiple_of(60) {
            let cur = self.frame;
            self.caps.retain(|_, c| cur.wrapping_sub(c.last_seen) <= CAP_PRUNE_FRAMES);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn control_cap(
        &mut self,
        cap_id: u64,
        rect_pt: [f32; 4],
        win_size: [f32; 2],
        dt: f32,
        density: f32,
        active: bool,
        pressed: bool,
        ptr_pt: Option<[f32; 2]>,
        reduced: bool,
        headless: bool,
    ) -> (f32, f32, f32) {
        let seed = cap_seed(cap_id);
        if !active {
            return (0.0, seed, 0.0);
        }
        let mobile = win_size[0] < 720.0;
        let cap_max = if mobile { CAP_MAX_MOBILE } else { CAP_MAX_DESKTOP };
        let h_pt = rect_pt[3].max(1.0);
        let max_depth = cap_max.min(h_pt * 0.20);
        let init_depth = if headless { (if mobile { 2.6 } else { 3.2 } + seed * 1.2).min(max_depth) } else { (0.85 + seed * 0.45).min(max_depth) };

        if !self.caps.contains_key(&cap_id) && self.caps.len() >= MAX_CAPS {
            let frame = self.frame;
            self.caps.retain(|_, c| frame.wrapping_sub(c.last_seen) <= 10);
            if self.caps.len() >= MAX_CAPS
                && let Some(&oldest) = self.caps.iter().min_by_key(|(_, c)| c.last_seen).map(|(k, _)| k)
            {
                self.caps.remove(&oldest);
            }
        }

        let entry = self.caps.entry(cap_id).or_insert(SnowCap { depth: init_depth, flash: 0.0, last_seen: self.frame, seed });
        entry.last_seen = self.frame;
        entry.flash *= (-dt * 2.8).exp();

        let mut brushed = 0.0f32;
        if !reduced {
            entry.depth = (entry.depth + ACCUM_PT_PER_SEC * density.clamp(0.15, 2.5) * dt).min(max_depth);
            if pressed && entry.depth > 0.22 {
                brushed = (entry.depth * 0.65).min(3.5);
            } else if let Some(p) = ptr_pt {
                let speed = (self.ptr_vel[0] * self.ptr_vel[0] + self.ptr_vel[1] * self.ptr_vel[1]).sqrt();
                let pad_x = (rect_pt[2] * 0.08).min(6.0);
                let over_cap = p[0] >= rect_pt[0] + pad_x && p[0] <= rect_pt[0] + rect_pt[2] - pad_x && p[1] >= rect_pt[1] - 1.5 && p[1] <= rect_pt[1] + entry.depth + 2.5;
                if over_cap && speed > 75.0 && entry.depth > 0.22 {
                    brushed = entry.depth.min(((speed - 75.0) / 420.0).clamp(0.20, 1.15) * dt * 14.0);
                }
            }
            if brushed > 0.01 {
                entry.depth = (entry.depth - brushed).max(0.0);
                entry.flash = (entry.flash + 0.55 + brushed * 0.25).min(1.0);
            }
        }
        let depth_out = entry.depth;
        let flash_out = entry.flash;
        let seed_out = entry.seed;

        if brushed > 0.12 && !reduced {
            let win_w = win_size[0].max(1.0);
            let win_h = win_size[1].max(1.0);
            let spawn_x = (rect_pt[0] + rect_pt[2] * (0.2 + 0.6 * self.next_rand())) / win_w;
            let spawn_y = (rect_pt[1] + 1.5) / win_h;
            let count = if brushed > 0.5 { 3 } else { 2 };
            for _ in 0..count {
                let vx = self.ptr_vel[0] * 0.20 + (self.next_rand() - 0.5) * 48.0;
                let vy = -(18.0 + self.next_rand() * 44.0);
                let r = 0.8 + self.next_rand() * 0.8;
                let life = 0.36 + self.next_rand() * 0.28;
                self.spawn_puff(spawn_x, spawn_y, vx, vy, r, life);
            }
        }

        (depth_out, seed_out, flash_out)
    }

    pub fn pack_texture(&self, scale: f32) -> [[f32; 4]; DRIFT_N * 2] {
        let mut out = [[0.0f32; 4]; DRIFT_N * 2];
        for i in 0..DRIFT_N {
            out[i] = [self.drift[i] * scale, self.disturb[i], 0.0, 0.0];
        }
        let mut idx = 0usize;
        for p in &self.puffs {
            if p.life <= 0.0 || idx >= PUFF_MAX {
                continue;
            }
            let frac = (p.life / p.max_life.max(1e-3)).clamp(0.0, 1.0);
            let alpha = frac * (1.0 - (1.0 - frac).powi(4));
            out[DRIFT_N + idx] = [p.x, p.y, p.r * scale, alpha];
            idx += 1;
        }
        out
    }
}
