//! Glass presets, slot helpers, and per-slot uniform staging for UI effects.

use rune::render::{Instance, KIND_EFFECT};
use rune::wgpu;
use rune_fx::{Fx, FxLayer, FxSlot, Shape, SparkleParams, rgb};

use super::gpu::{Gpu, Pipe, Region, U};
use super::{BARS, BUTTERFLY, FIELD, GLASS, Gfx, MORPH, RIPPLE, SHAPE, SNAP, SNOW, SPARKLES, STAGE, VEIL, WAVE_N, hex3, off_kind};
use crate::app::State;
use crate::theme;

const MORPH_SECS: f32 = 1.5;
const BARS_SWAP_S: f32 = 0.32;
pub(super) const APPEAR_S: f32 = 0.35;

/// The glass presets; a `GLASS` slot's variant byte picks one (`glass(Glass::Dock)`).
#[derive(Clone, Copy, Debug)]
pub enum Glass {
    /// The dock: a long pill over scrolling content.
    Dock = 0,
    /// A card over the page.
    Card = 1,
    /// A small button or chip.
    Chip = 2,
    /// A menu or popover: a deep, quiet frost with hardly any rim.
    #[allow(dead_code)]
    Menu = 3,
}

/// The mark for a glass slot.
pub const fn glass(g: Glass) -> u32 {
    GLASS | ((g as u32) << 8)
}

struct Spec {
    refr: f32,
    edge: f32,
    chroma: f32,
    blur: f32,
    sat: f32,
    ambient: f32,
    spec: f32,
    spec_exp: f32,
    rim: f32,
    rim_w: f32,
    tint: f32,
}

const SPECS: [Spec; 4] = [
    // Dock: deep dark frosted glass with smooth bokeh diffusion and subtle upper-arc rim.
    Spec { refr: 6.0, edge: 15.0, chroma: 0.04, blur: 32.0, sat: 1.48, ambient: 0.032, spec: 0.13, spec_exp: 16.0, rim: 0.12, rim_w: 1.1, tint: 0.56 },
    // Card: frosted dark glass media card with atmospheric bokeh bleed and clean rim.
    Spec { refr: 5.5, edge: 15.0, chroma: 0.035, blur: 36.0, sat: 1.52, ambient: 0.036, spec: 0.14, spec_exp: 16.0, rim: 0.125, rim_w: 1.1, tint: 0.52 },
    // Chip: dark frosted circular/pill controls (top buttons, close, source badge, Home controls).
    Spec { refr: 4.0, edge: 10.0, chroma: 0.025, blur: 24.0, sat: 1.42, ambient: 0.032, spec: 0.14, spec_exp: 16.0, rim: 0.13, rim_w: 1.05, tint: 0.58 },
    // Menu: deep frosted glass popover with wide velvety blur and subtle hairline rim.
    Spec { refr: 3.5, edge: 12.0, chroma: 0.02, blur: 34.0, sat: 1.48, ambient: 0.028, spec: 0.11, spec_exp: 18.0, rim: 0.115, rim_w: 1.05, tint: 0.64 },
];

pub(super) struct Job {
    pub(super) pipe: Pipe,
    pub(super) u: usize,
    pub(super) region: Option<Region>,
    pub(super) tag: u8,
    /// True when this job reuses a larger blur pyramid already built in the same `SNAP` scope.
    pub(super) shared: bool,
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
    pub(super) reduced: bool,
    pub(super) playing_level: bool,
    pub(super) song_live: bool,
    pub(super) flow: f32,
    pub(super) cover_mix: f32,
    pub(super) canvas: [f32; 3],
    pub(super) ink: [f32; 3],
    pub(super) accent: [f32; 3],
    pub(super) bars_were_up: bool,
    pub(super) cover_rect: Option<[f32; 4]>,
}

pub(super) struct SlotSummary {
    pub(super) moving: bool,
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

fn pyramid_tag(slot: u32, wanted: bool) -> u8 {
    if !wanted { 0 } else { 16 + (slot % 112) as u8 }
}

pub(super) fn full_pass_region(pass: [u32; 2]) -> Option<Region> {
    if pass[0] < 8 || pass[1] < 8 {
        return None;
    }
    let dims = [pass[0].div_ceil(2).max(1), pass[1].div_ceil(2).max(1)];
    let small = dims[0].min(dims[1]);
    let levels = (u32::BITS - small.leading_zeros()).clamp(1, 6);
    Some(Region { rect: [0.0, 0.0, (dims[0] * 2) as f32, (dims[1] * 2) as f32], dims, levels })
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
        self.snaps.clear();
        self.at.clear();
        self.layers.clear();
        self.placements.clear();

        let mut summary = SlotSummary { moving: false, ribbon_moving: false, morph_moving: false, flows: false, audio_reactive: false, shapes_present: false, bars_n: 0 };
        let mut morph_stepped = false;
        let full_reg = full_pass_region(ctx.pass_size);
        let prev_full = gpu.full_pyr_for(ctx.pass_size);

        for (n, i) in instances.iter().enumerate() {
            if i.params[1] != KIND_EFFECT {
                continue;
            }
            let mark = marks.get(n).copied().unwrap_or(0);
            let (kind, variant) = (mark & 0xff, (mark >> 8) & 0xff);
            if off_kind(kind) {
                continue;
            }
            let k = i.params[3];
            let d = i.uv;
            match kind {
                FIELD => {
                    let login = ctx.st.session == crate::app::Session::LoggedOut;
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
                    u.misc[2] = if login { ctx.t } else { self.field_t };
                    let ff = self.field_fade.clamp(0.0, 1.0);
                    let field_alpha = ff * ff * (3.0 - 2.0 * ff);
                    u.p0 = [(if theme::light() { 0.09 } else { 0.12 }) * field_alpha, 1.0, self.smooth.level, self.smooth.beat];
                    u.p1 = if login { [1.0, (ctx.st.home_seed % 97) as f32 * 0.37, 0.0, field_alpha] } else { [0.0; 4] };
                    u.tint = rgb4(ctx.canvas, 1.0);
                    u.ink = rgb4(ctx.ink, 0.0);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Field, u, region: None, tag: 0, shared: false }));
                    summary.audio_reactive = !login;
                    summary.moving |= (login || ctx.playing_level || ff < 1.0) && !ctx.reduced;
                }
                GLASS => {
                    let s = &SPECS[(variant as usize).min(SPECS.len() - 1)];
                    let (hide, press, hover) = (d[0].clamp(0.0, 1.0), d[1].clamp(0.0, 1.0), d[2].clamp(0.0, 1.0));
                    if hide >= 0.999 {
                        continue;
                    }
                    let has_snap = !self.snaps.is_empty();
                    let has_backdrop = has_snap || prev_full.is_some();
                    let is_light = theme::light();
                    let (refr, chroma, blur) = if has_backdrop { (s.refr, s.chroma, s.blur) } else { (0.0, 0.0, 0.0) };
                    let base_tint = if is_light {
                        match variant {
                            0 => 0.68,
                            1 => 0.66,
                            2 => 0.62,
                            _ => 0.72,
                        }
                    } else {
                        s.tint
                    };
                    let tint = base_tint + 0.06 * hover + 0.10 * press;
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, false);
                    let (region, tag) = if has_snap {
                        let snap_tag = 1 + ((self.snaps.len() - 1) % 8) as u8;
                        (full_reg, snap_tag)
                    } else if let Some((dims, rect, ptag)) = prev_full {
                        let levels = (u32::BITS - dims[0].min(dims[1]).leading_zeros()).clamp(1, 6);
                        (Some(Region { rect, dims, levels }), ptag)
                    } else {
                        (None, 0)
                    };
                    if let Some(r) = &region {
                        u.region = r.rect;
                    }
                    let sigma = if !has_backdrop {
                        -1.0
                    } else if region.is_some() {
                        blur * k
                    } else {
                        0.0
                    };
                    let sat = if is_light { (s.sat * 0.85).clamp(1.0, 1.38) } else { s.sat };
                    let glass_tint = if is_light { [0.978, 0.980, 0.988] } else { [0.042, 0.045, 0.054] };
                    u.p0 = [refr * k, s.edge * k, chroma, sigma];
                    u.p1 = [0.0, sat, 0.0, s.ambient];
                    u.p2 = [s.spec, s.spec_exp, s.rim, s.rim_w];
                    u.p3 = [region.map_or(0.0, |r| r.levels as f32), 1.0 - hide, -0.9, 2.0];
                    let mut frost = if ctx.st.settings.winter_fx { 1.0 } else { 0.0 };
                    let mut freeze_flash = 0.0f32;
                    if ctx.st.blizzard_active() {
                        let bp = ((ctx.st.now - ctx.st.blizzard_at) as f32 / 2.45).clamp(0.0, 1.0);
                        let pass_w = (ctx.pass_size[0] as f32).max(1.0);
                        let pass_h = (ctx.pass_size[1] as f32).max(1.0);
                        let cx = ((i.rect[0] + i.rect[2] * 0.5) / pass_w).clamp(0.0, 1.0);
                        let cy = ((i.rect[1] + i.rect[3] * 0.5) / pass_h).clamp(0.0, 1.0);
                        let front = (1.0 - cx) * 0.65 + cy * 0.35;
                        let sweep = bp * 1.65 - 0.25;
                        let t_rev = ((sweep - (front - 0.18)) / 0.36).clamp(0.0, 1.0);
                        frost = t_rev * t_rev * (3.0 - 2.0 * t_rev);
                        let d_front = (front - sweep) / 0.22;
                        freeze_flash = (-d_front * d_front).exp() * (1.0 - bp).clamp(0.0, 1.0);
                        summary.moving = true;
                    }
                    let ice_surface = d[3].clamp(0.0, 1.0);
                    u.p4 = [frost, if ctx.reduced { 0.0 } else { ctx.t }, ice_surface, freeze_flash];
                    u.tint = rgb4(glass_tint, tint.clamp(0.0, 0.95));
                    u.ink = rgb4(ctx.ink, 0.0);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Glass, u, region, tag, shared: true }));
                }
                VEIL => {
                    if d[0] == 0.0 && d[1] == 0.0 {
                        continue;
                    }
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, true);
                    let [x, y, w, h] = i.rect;
                    let region = Region::plan([x, y, x + w, y + h], ctx.pass_size, d[2] * k);
                    if let Some(r) = &region {
                        u.region = r.rect;
                    }
                    u.p0 = [if d[0] < 0.0 { d[0] } else { d[0] * k }, d[1] * k, d[2] * k, d[3]];
                    u.p3[0] = region.map_or(0.0, |r| r.levels as f32);
                    u.tint = rgb4(ctx.canvas, 1.0);
                    let u = gpu.stage(ctx.device, &u);
                    let tag = pyramid_tag(n as u32, region.is_some());
                    self.jobs.push((n as u32, Job { pipe: Pipe::Veil, u, region, tag, shared: false }));
                }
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
                    self.jobs.push((n as u32, Job { pipe: Pipe::Morph, u, region: None, tag: 0, shared: false }));
                    self.morph_on |= run;
                    summary.morph_moving |= run;
                }
                BARS => self.stage_bars(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                STAGE => self.stage_player(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                SHAPE => self.stage_shape(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                BUTTERFLY => self.stage_butterfly(gpu, SlotRef { idx: n as u32, inst: i, scale: k, data: d }, ctx, &mut summary),
                RIPPLE => {
                    let age = d[2].max(0.0);
                    let dur = 0.56f32;
                    if age >= dur {
                        continue;
                    }
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, true);
                    let ox = d[0].clamp(0.0, 1.0) * i.rect[2];
                    let oy = d[1].clamp(0.0, 1.0) * i.rect[3];
                    u.p0 = [ox, oy, age, dur];
                    let is_light = theme::light();
                    let solid = d[3] > 0.5;
                    let (col, strength) = match (is_light, solid) {
                        (false, false) | (true, true) => ([1.0, 1.0, 1.0], 0.40),
                        (false, true) => ([0.05, 0.06, 0.09], 0.24),
                        (true, false) => ([0.10, 0.11, 0.14], 0.18),
                    };
                    u.tint = rgb4(col, strength);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Ripple, u, region: None, tag: 0, shared: false }));
                    summary.moving = true;
                }
                SNOW => {
                    let festive = d[0].clamp(0.0, 1.0);
                    let strength = d[1].clamp(0.0, 1.0);
                    if strength <= 0.001 && festive <= 0.001 {
                        continue;
                    }
                    let mode = d[2].clamp(0.0, 2.0);
                    let density = if d[3] > 0.05 { d[3].clamp(0.25, 2.5) } else { 1.0 };
                    let sf = self.snow_fade.clamp(0.0, 1.0);
                    let snow_alpha = sf * sf * (3.0 - 2.0 * sf);
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, true);
                    let blizzard = ctx.st.blizzard_active();
                    let bp = if blizzard { ((ctx.st.now - ctx.st.blizzard_at) as f32 / 2.45).clamp(0.0, 1.0) } else { 0.0 };
                    u.p0 = [festive * snow_alpha, strength * snow_alpha, mode, density];
                    u.p1 = [bp, if blizzard { 1.0 } else { 0.0 }, 0.0, 0.0];
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Snow, u, region: None, tag: 0, shared: false }));
                    summary.moving |= !ctx.reduced;
                }
                SNAP => {
                    // Snapshot slots only trigger backdrop capture; nothing is staged or drawn.
                    self.snaps.push(n as u32);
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
        // When a snapshot scope already builds a full-viewport blur pyramid for `Glass`,
        // reuse that same pyramid for any `Veil` in the same scope instead of running a second
        // multi-pass downsample pyramid.
        if let Some(r) = full_reg {
            for (snap_pos, &snap_idx) in self.snaps.iter().enumerate() {
                let next = self.snaps.get(snap_pos + 1).copied().unwrap_or(u32::MAX);
                let start = self.jobs.partition_point(|(n, _)| *n <= snap_idx);
                let has_glass = self.jobs[start..].iter().take_while(|(n, _)| *n < next).any(|(_, j)| j.pipe == Pipe::Glass);
                if !has_glass {
                    continue;
                }
                let snap_tag = 1 + (snap_pos % 8) as u8;
                for (n, job) in &mut self.jobs[start..] {
                    if *n >= next {
                        break;
                    }
                    if job.pipe == Pipe::Veil && job.region.is_some() {
                        job.region = Some(r);
                        job.tag = snap_tag;
                        job.shared = true;
                        gpu.patch_region(job.u, r.rect, r.levels);
                    }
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
        summary.moving |= m.swap < 1.0 || m.age < APPEAR_S || self.bars_live > 0.0;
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
        self.jobs.push((slot_idx, Job { pipe: Pipe::Bars, u, region: None, tag: 0, shared: false }));
    }
}
