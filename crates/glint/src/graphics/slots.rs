use rune::render::{Instance, KIND_EFFECT};
use rune::wgpu;
use rune_fx::{Fx, FxLayer, FxSlot, Shape, SparkleParams, rgb};

use super::gpu::{Gpu, Pipe, U};
use super::{BARS, Gfx, MORPH, SHAPE, SNOW, SPARKLES, SURFACE_GLASS, WAVE_N, hex3, off_kind};
use crate::app::State;
use crate::theme;

const MORPH_SECS: f32 = 1.5;
const BARS_SWAP_S: f32 = 0.32;
pub(super) const APPEAR_S: f32 = 0.35;

#[derive(Clone, Copy, Debug)]
pub enum Glass {
    Dock = 0,
    Card = 1,
    Chip = 2,
    #[allow(dead_code)]
    Menu = 3,
    #[allow(dead_code)]
    Sheet = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceGlass {
    Control = 0,
    ControlActive = 1,
    FrostedPill = 2,
    FrostedActive = 3,
    FrostedDock = 4,
    FrostedCard = 5,
    Accent = 6,
}

pub(super) struct Job {
    pub(super) pipe: Pipe,
    pub(super) u: usize,
}

#[derive(Clone, Copy)]
pub(super) struct BarMem {
    pub(super) seed: f32,
    from: f32,
    swap: f32,
    shown: f32,
    pub(super) age: f32,
    pub(super) gone: f32,
    real: f32,
}

impl BarMem {
    pub(super) const NEW: BarMem = BarMem { seed: -1.0, from: 0.0, swap: 1.0, shown: 0.0, age: 0.0, gone: 1.0, real: 0.0 };
}

pub(super) struct FrameCtx<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) st: &'a State,
    pub(super) pass_size: [u32; 2],
    pub(super) srgb: bool,
    pub(super) dt: f32,
    pub(super) t: f32,
    pub(super) snow_t: f32,
    pub(super) reduced: bool,
    pub(super) playing_level: bool,
    pub(super) flow: f32,
    pub(super) cover_mix: f32,
    pub(super) canvas: [f32; 3],
    pub(super) ink: [f32; 3],
    pub(super) accent: [f32; 3],
    pub(super) bars_were_up: bool,
}

pub(super) struct SlotSummary {
    pub(super) moving: bool,
    pub(super) snow_moving: bool,
    pub(super) ribbon_moving: bool,
    pub(super) morph_moving: bool,
    pub(super) flows: bool,
    pub(super) audio_reactive: bool,
    pub(super) shapes_present: bool,
    pub(super) bars_n: usize,
}

#[derive(Clone, Copy)]
pub(super) struct SlotRef<'a> {
    pub(super) idx: u32,
    pub(super) inst: &'a Instance,
    pub(super) scale: f32,
    pub(super) data: [f32; 4],
}

pub(super) fn layer(kind: u32, d: [f32; 4], shape: Shape, t: f32, accent: [f32; 3]) -> Option<FxLayer> {
    let fx = match kind {
        SPARKLES => {
            Fx::sparkles(SparkleParams { burst: (d[0] >= 0.0).then_some(d[0]), count: d[1] as u32, size: d[2], color: rgb(hex3(accent)), margin: 18.0, ..Default::default() })
        }
        _ => return None,
    };
    Some(fx.on(shape).at(t))
}

pub(super) fn base(i: &Instance, k: f32, pass: [u32; 2], srgb: bool, t: f32, grow: f32, keep_inside_clip: bool) -> U {
    let [x, y, w, h] = i.rect;
    let c = i.clip;
    let g = grow + 1.0;
    let mut bounds = [x - g, y - g, x + w + g, y + h + g];
    if keep_inside_clip {
        bounds = [bounds[0].max(c[0]), bounds[1].max(c[1]), bounds[2].min(c[2]), bounds[3].min(c[3])];
    }
    U {
        rect: i.rect,
        bounds,
        clip: c,
        fade: i.fade,
        radii: i.radii,
        view: [pass[0] as f32, pass[1] as f32, if srgb { 1.0 } else { 0.0 }, if theme::light() { 1.0 } else { 0.0 }],
        misc: [0.0, 0.0, t, k],
        ..U::default()
    }
}

pub(super) fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

pub(super) fn rgb4(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

impl Gfx {
    pub(super) fn prepare_slots(&mut self, gpu: &mut Gpu, instances: &[Instance], marks: &[u32], ctx: &FrameCtx<'_>) -> SlotSummary {
        self.jobs.clear();
        self.at.clear();
        self.layers.clear();
        self.placements.clear();

        let mut summary =
            SlotSummary { moving: false, snow_moving: false, ribbon_moving: false, morph_moving: false, flows: false, audio_reactive: false, shapes_present: false, bars_n: 0 };
        let mut morph_stepped = false;

        for (n, i) in instances.iter().enumerate() {
            if i.params[1] != KIND_EFFECT {
                continue;
            }
            let mark = marks.get(n).copied().unwrap_or(0);
            let kind = mark & 0xff;
            if off_kind(kind) {
                continue;
            }
            let k = i.params[3];
            let d = i.uv;
            match kind {
                MORPH => {
                    let run = d[0] > 0.5 && !ctx.reduced;
                    let want = if run { 1.0 } else { 0.0 };
                    if !morph_stepped {
                        morph_stepped = true;
                        self.marker_run += (want - self.marker_run) * (1.0 - (-ctx.dt * 6.5).exp());
                        if ctx.reduced {
                            self.marker_run = want;
                        }
                        let swell = self.smooth.beat * 0.18;
                        for j in 0..3 {
                            if run && ctx.playing_level {
                                let target = (0.78 * self.smooth.norm[j] + swell).clamp(0.0, 1.0);
                                let rate = if target > self.morph_bars[j] { 4.8 } else { 2.8 };
                                self.morph_bars[j] += (target - self.morph_bars[j]) * (1.0 - (-ctx.dt * rate).exp());
                            } else {
                                self.morph_bars[j] *= (-ctx.dt * 4.5).exp();
                            }
                        }
                    }
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
                    let live = if ctx.playing_level { 1.0 } else { 0.0 };
                    u.p0 = [self.morph_t, MORPH_SECS, if ctx.reduced { 0.0 } else { self.marker_run }, live];
                    u.p1 = [self.morph_bars[0], self.morph_bars[1], self.morph_bars[2], self.smooth.beat];
                    summary.moving |= (self.marker_run - want).abs() > 0.002;
                    u.tint = rgb4(if d[1] > 0.5 { [1.0, 1.0, 1.0] } else { ctx.accent }, 1.0);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Morph, u }));
                    self.morph_on |= run;
                    summary.morph_moving |= run;
                }
                BARS => self.stage_bars(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                SHAPE => self.stage_shape(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                SURFACE_GLASS => {
                    let alpha = d[3].clamp(0.0, 1.0);
                    if alpha <= 0.001 {
                        continue;
                    }
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
                    u.p0 = [d[0], d[1].clamp(0.0, 1.0), d[2], alpha];
                    u.tint = rgb4(ctx.accent, 1.0);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::LiquidGlass, u }));
                }
                SNOW => {
                    let festive = d[0].clamp(0.0, 1.0);
                    let strength = d[1].clamp(0.0, 1.0);
                    if strength <= 0.001 && festive <= 0.001 {
                        continue;
                    }
                    let mode = d[2].clamp(0.0, 2.0);
                    let density = if d[3] > 0.05 { d[3].clamp(0.15, 2.5) } else { 1.0 };
                    let sf = self.snow_fade.clamp(0.0, 1.0);
                    let snow_alpha = sf * sf * (3.0 - 2.0 * sf);
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.snow_t, 0.0, true);
                    let blizzard = ctx.st.blizzard_active();
                    let bp = if blizzard { ((ctx.st.now - ctx.st.blizzard_at) as f32 / 2.70).clamp(0.0, 1.0) } else { 0.0 };
                    let active_puffs = self.snow_sim.active_puffs();
                    if active_puffs > 0 || !gpu.has_snow_tex() {
                        let texels = self.snow_sim.pack_texture(k);
                        gpu.set_snow_sim(ctx.device, ctx.queue, &texels, active_puffs);
                    }
                    u.p0 = [festive * snow_alpha, strength * snow_alpha, mode, density];
                    u.p1 = [bp, if blizzard { 1.0 } else { 0.0 }, 0.0, 0.0];
                    u.p2 = [0.0, 0.0, 0.0, active_puffs as f32];
                    u.p3 = if active_puffs > 0 { self.snow_sim.puff_bounds(ctx.pass_size, k) } else { [0.0; 4] };
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Snow, u }));
                    summary.snow_moving |= !ctx.reduced;
                    if blizzard {
                        summary.moving = true;
                    }
                }
                _ => {
                    let [x, y, w, h] = i.rect.map(|v| v / k);
                    let r = i.radii.iter().fold(0.0f32, |a, v| a.max(v.abs())) / k;
                    let Some(l) = layer(kind, d, Shape::rounded(x, y, w, h, r), ctx.t, ctx.accent) else { continue };
                    summary.moving |= l.is_animating() && !ctx.reduced;
                    self.at.push(n as u32);
                    self.layers.push(l);
                    self.placements.push(FxSlot::default().scale(k).clip(i.clip, i.fade));
                }
            }
        }
        summary
    }

    fn stage_bars(&mut self, gpu: &mut Gpu, slot_ref: SlotRef<'_>, ctx: &FrameCtx<'_>, summary: &mut SlotSummary) {
        let SlotRef { idx: slot_idx, inst: i, scale: k, data: d } = slot_ref;
        let slot = summary.bars_n.min(self.bars.len() - 1);
        summary.bars_n += 1;
        let m = &mut self.bars[slot];
        let p = &ctx.st.player;
        let target = if p.dur_ms > 0 { (p.pos_ms as f32 / p.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
        let still = ctx.reduced;
        if m.seed < 0.0 || still {
            let age = if m.seed < 0.0 && ctx.bars_were_up { APPEAR_S } else { m.age };
            *m = BarMem { seed: d[0], from: d[0], swap: 1.0, shown: target, age, gone: 0.0, real: self.wave_mix };
        } else if (m.seed - d[0]).abs() > 0.01 {
            if m.swap > 0.5 {
                m.from = m.seed;
            }
            m.seed = d[0];
            m.swap = 0.0;
        }
        m.gone = 0.0;
        m.age += ctx.dt;
        m.swap = (m.swap + ctx.dt / BARS_SWAP_S).min(1.0);
        let follow = if ctx.st.scrubbing || still { 1.0 } else { 1.0 - (-ctx.dt * 16.0).exp() };
        m.shown += (target - m.shown) * follow;
        if (target - m.shown).abs() < 0.0004 {
            m.shown = target;
        } else {
            summary.moving = true;
        }
        let bm = m.swap < 1.0 || m.age < APPEAR_S || self.bars_live > 0.001;
        summary.moving |= bm;
        let appear = if still { 1.0 } else { ease_out((m.age / APPEAR_S).clamp(0.0, 1.0)) };
        let alpha = appear * (1.0 - d[3].clamp(0.0, 1.0));
        let wave = ctx.st.current().and_then(|t| ctx.st.waveforms.get(&t.id).map(|w| (t.id.as_str(), w)));
        if let Some((id, w)) = wave
            && id != self.wave_id
        {
            let shown_real = self.wave_mix > 0.5 && !self.wave_now.is_empty();
            let from: Vec<f32> = if shown_real { self.wave_now.clone() } else { vec![0.0; WAVE_N] };
            self.wave_now = w.to_vec();
            self.wave_now.resize(WAVE_N, 0.0);
            gpu.set_wave(ctx.device, ctx.queue, &self.wave_now, &from);
            self.wave_id = id.to_owned();
            self.wave_from_real = shown_real;
            self.wave_mix = 0.0;
        }
        let real_target = if wave.is_some() { 1.0 } else { 0.0 };
        if still {
            self.wave_mix = real_target;
        } else if slot == 0 {
            self.wave_mix += (real_target - self.wave_mix) * (1.0 - (-ctx.dt * 9.0).exp());
            if (real_target - self.wave_mix).abs() < 0.002 {
                self.wave_mix = real_target;
            }
        }
        summary.moving |= self.wave_mix != real_target;
        m.real = self.wave_mix;
        let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, true);
        u.region = [m.shown, self.smooth.level, m.seed, self.bars_live];
        let spec = &ctx.st.spectrum;
        let band = |j: usize| {
            let (a, b) = (j * 32 / 12, ((j + 1) * 32 / 12).max(j * 32 / 12 + 1));
            spec[a..b.min(32)].iter().sum::<f32>() / (b.min(32) - a).max(1) as f32
        };
        u.p0 = [band(0), band(1), band(2), band(3)];
        u.p1 = [band(4), band(5), band(6), band(7)];
        u.p2 = [band(8), band(9), band(10), band(11)];
        u.p3 = [d[1].max(2.0), d[2].max(1.0), self.smooth.beat, self.bars_t];
        u.p4 = [m.from, m.swap, alpha, m.real + if self.wave_from_real { 2.0 } else { 0.0 }];
        u.tint = rgb4(ctx.ink, 1.0);
        u.ink = rgb4(ctx.ink, 0.28);
        summary.audio_reactive |= !still && p.playing;
        let u = gpu.stage(ctx.device, &u);
        self.jobs.push((slot_idx, Job { pipe: Pipe::Bars, u }));
    }
}
