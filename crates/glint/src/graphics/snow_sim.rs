#![allow(dead_code)]
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use super::{SNOW_ADD_MINS, SNOW_BLIZZARD_GEN, SNOW_CLEAR_GEN};

pub const PUFF_MAX: usize = 48;
const MAX_CAPS: usize = 128;
const ACCUM_PT_PER_SEC: f32 = 3.5 / 300.0;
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

pub struct SnowSim {
    caps: HashMap<u64, SnowCap>,
    puffs: [SnowPuff; PUFF_MAX],
    prev_ptr: Option<[f32; 2]>,
    pub ptr_vel: [f32; 2],
    pub gust: f32,
    pub gust_dir: f32,
    frame: u64,
    rng: u32,
    last_clear_gen: u32,
    last_blizz_gen: u32,
}

impl SnowSim {
    pub fn new() -> SnowSim {
        SnowSim {
            caps: HashMap::new(),
            puffs: [SnowPuff::default(); PUFF_MAX],
            prev_ptr: None,
            ptr_vel: [0.0; 2],
            gust: 0.0,
            gust_dir: 1.0,
            frame: 0,
            rng: 0x6a09_e667,
            last_clear_gen: SNOW_CLEAR_GEN.load(Ordering::Relaxed),
            last_blizz_gen: SNOW_BLIZZARD_GEN.load(Ordering::Relaxed),
        }
    }

    pub fn clear(&mut self) {
        self.caps.clear();
        self.puffs = [SnowPuff::default(); PUFF_MAX];
        self.prev_ptr = None;
        self.ptr_vel = [0.0; 2];
        self.gust = 0.0;
    }

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x.max(1);
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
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

    pub fn puff_bounds(&self, pass_size: [u32; 2], k: f32) -> [f32; 4] {
        let w = pass_size[0] as f32;
        let h = pass_size[1] as f32;
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for p in &self.puffs {
            if p.life <= 0.0 {
                continue;
            }
            let alpha = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
            if alpha <= 0.004 {
                continue;
            }
            let rad = (p.r * k * 1.15).max(0.9 * k) * 1.65;
            let cx = p.x * w;
            let cy = p.y * h;
            min_x = min_x.min(cx - rad);
            min_y = min_y.min(cy - rad);
            max_x = max_x.max(cx + rad);
            max_y = max_y.max(cy + rad);
        }
        if min_x <= max_x && min_y <= max_y { [min_x.max(0.0), min_y.max(0.0), max_x.min(w), max_y.min(h)] } else { [0.0, 0.0, 0.0, 0.0] }
    }

    pub fn trigger_gust(&mut self, dir: f32) {
        self.gust = 1.0;
        self.gust_dir = if dir < 0.0 { -1.0 } else { 1.0 };
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, dt: f32, t: f32, win_size: [f32; 2], density: f32, active: bool, reduced: bool, ptr_pt: Option<[f32; 2]>) {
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
        let cap_max = if mobile { CAP_MAX_MOBILE } else { CAP_MAX_DESKTOP };

        let clear_gen = SNOW_CLEAR_GEN.load(Ordering::Relaxed);
        if clear_gen != self.last_clear_gen {
            self.last_clear_gen = clear_gen;
            let dir = if self.next_rand() > 0.5 { 1.0 } else { -1.0 };
            self.trigger_gust(dir);
        }

        let blizz_gen = SNOW_BLIZZARD_GEN.load(Ordering::Relaxed);
        if blizz_gen != self.last_blizz_gen {
            self.last_blizz_gen = blizz_gen;
            for cap in self.caps.values_mut() {
                cap.depth = (cap.depth + 2.0).min(cap_max);
                cap.flash = 0.65;
            }
        }

        let add_bits = SNOW_ADD_MINS.swap(0, Ordering::Relaxed);
        if add_bits != 0 {
            let mins = f32::from_bits(add_bits).clamp(0.0, 60.0);
            let add_secs = mins * 60.0;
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
            if self.gust > 0.005 {
                let g = self.gust;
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

        if self.frame.is_multiple_of(60) || self.caps.len() > MAX_CAPS {
            let cur = self.frame;
            self.caps.retain(|_, c| cur.wrapping_sub(c.last_seen) <= CAP_PRUNE_FRAMES);
            if self.caps.len() > MAX_CAPS {
                self.caps.retain(|_, c| cur.wrapping_sub(c.last_seen) <= 10);
            }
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

    pub fn pack_texture(&self, scale: f32) -> [[f32; 4]; PUFF_MAX] {
        let mut out = [[0.0f32; 4]; PUFF_MAX];
        let mut idx = 0usize;
        for p in &self.puffs {
            if p.life <= 0.0 || idx >= PUFF_MAX {
                continue;
            }
            let frac = (p.life / p.max_life.max(1e-3)).clamp(0.0, 1.0);
            let alpha = frac * (1.0 - (1.0 - frac).powi(4));
            out[idx] = [p.x, p.y, p.r * scale, alpha];
            idx += 1;
        }
        out
    }
}
