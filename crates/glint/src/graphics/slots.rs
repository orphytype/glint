use rune::render::{Instance, KIND_EFFECT};
use rune::wgpu;
use rune_fx::{Fx, FxLayer, FxSlot, Shape, SparkleParams, rgb};

use super::gpu::{Gpu, Pipe, Region, U};
use super::{BARS, BUTTERFLY, FIELD, GLASS, Gfx, MORPH, RIPPLE, SHAPE, SNAP, SNOW, SPARKLES, STAGE, SURFACE_GLASS, VEIL, WAVE_N, hex3, off_kind};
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
    Sheet = 4,
}

pub const fn glass_tagged(g: Glass, tag: u16) -> u32 {
    GLASS | ((g as u32) << 8) | ((tag as u32) << 16)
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

pub const fn surface_glass_mark(kind: SurfaceGlass) -> u32 {
    SURFACE_GLASS | ((kind as u32) << 8)
}

struct SurfaceSpec {
    frosted: bool,
    refr: f32,
    bezel: f32,
    blur: f32,
    sat: f32,
    rim_w: f32,
    rim_top: f32,
    rim_bot: f32,
    rim_side: f32,
    sheen: f32,
    inner_glow: f32,
    corner_boost: f32,
    dark_tint: [f32; 3],
    dark_alpha: f32,
    light_tint: [f32; 3],
    light_alpha: f32,
    light_contour: f32,
}

const SURFACE_SPECS: [SurfaceSpec; 7] = [
    // 0: Control — resting pill / squircle button / circle icon button
    SurfaceSpec {
        frosted: false,
        refr: 0.0,
        bezel: 10.0,
        blur: 0.0,
        sat: 1.0,
        rim_w: 1.32,
        rim_top: 0.36,
        rim_bot: 0.24,
        rim_side: 0.030,
        sheen: 0.022,
        inner_glow: 0.14,
        corner_boost: 0.13,
        dark_tint: [0.116, 0.116, 0.131],
        dark_alpha: 1.0,
        light_tint: [0.985, 0.986, 0.994],
        light_alpha: 1.0,
        light_contour: 0.12,
    },
    // 1: ControlActive — active filter pill / selected glass button
    SurfaceSpec {
        frosted: false,
        refr: 0.0,
        bezel: 10.0,
        blur: 0.0,
        sat: 1.0,
        rim_w: 1.38,
        rim_top: 0.48,
        rim_bot: 0.31,
        rim_side: 0.052,
        sheen: 0.044,
        inner_glow: 0.19,
        corner_boost: 0.15,
        dark_tint: [0.278, 0.278, 0.306],
        dark_alpha: 1.0,
        light_tint: [1.0, 1.0, 1.0],
        light_alpha: 1.0,
        light_contour: 0.16,
    },
    // 2: FrostedPill — floating pill / circle button over artwork or hero backdrop
    SurfaceSpec {
        frosted: true,
        refr: 4.0,
        bezel: 11.0,
        blur: 22.0,
        sat: 1.16,
        rim_w: 1.38,
        rim_top: 0.44,
        rim_bot: 0.29,
        rim_side: 0.040,
        sheen: 0.028,
        inner_glow: 0.18,
        corner_boost: 0.15,
        dark_tint: [0.086, 0.088, 0.104],
        dark_alpha: 0.56,
        light_tint: [0.985, 0.988, 0.996],
        light_alpha: 0.64,
        light_contour: 0.12,
    },
    // 5: FrostedActive — selected floating pill over artwork
    SurfaceSpec {
        frosted: true,
        refr: 4.2,
        bezel: 11.0,
        blur: 22.0,
        sat: 1.18,
        rim_w: 1.42,
        rim_top: 0.54,
        rim_bot: 0.35,
        rim_side: 0.058,
        sheen: 0.046,
        inner_glow: 0.22,
        corner_boost: 0.16,
        dark_tint: [0.295, 0.300, 0.330],
        dark_alpha: 0.62,
        light_tint: [1.0, 1.0, 1.0],
        light_alpha: 0.82,
        light_contour: 0.15,
    },
    // 6: FrostedDock — floating player bar / dynamic island toast
    SurfaceSpec {
        frosted: true,
        refr: 5.0,
        bezel: 14.0,
        blur: 30.0,
        sat: 1.16,
        rim_w: 1.40,
        rim_top: 0.42,
        rim_bot: 0.27,
        rim_side: 0.040,
        sheen: 0.026,
        inner_glow: 0.18,
        corner_boost: 0.15,
        dark_tint: [0.080, 0.082, 0.096],
        dark_alpha: 0.66,
        light_tint: [0.988, 0.990, 0.997],
        light_alpha: 0.74,
        light_contour: 0.12,
    },
    // 7: FrostedCard — floating popover menu / modal sheet
    SurfaceSpec {
        frosted: true,
        refr: 3.5,
        bezel: 14.0,
        blur: 36.0,
        sat: 1.18,
        rim_w: 1.25,
        rim_top: 0.28,
        rim_bot: 0.15,
        rim_side: 0.024,
        sheen: 0.018,
        inner_glow: 0.12,
        corner_boost: 0.10,
        dark_tint: [0.084, 0.086, 0.100],
        dark_alpha: 0.74,
        light_tint: [0.992, 0.993, 0.998],
        light_alpha: 0.82,
        light_contour: 0.10,
    },
    // 8: Accent — tinted accent CTA glass button
    SurfaceSpec {
        frosted: false,
        refr: 0.0,
        bezel: 10.0,
        blur: 0.0,
        sat: 1.0,
        rim_w: 1.35,
        rim_top: 0.48,
        rim_bot: 0.24,
        rim_side: 0.042,
        sheen: 0.052,
        inner_glow: 0.18,
        corner_boost: 0.14,
        dark_tint: [0.240, 0.420, 1.0],
        dark_alpha: 1.0,
        light_tint: [0.200, 0.380, 0.960],
        light_alpha: 1.0,
        light_contour: 0.10,
    },
];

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

const SPECS: [Spec; 5] = [
    Spec { refr: 6.0, edge: 15.0, chroma: 0.04, blur: 32.0, sat: 1.48, ambient: 0.032, spec: 0.13, spec_exp: 16.0, rim: 0.12, rim_w: 1.1, tint: 0.56 },
    Spec { refr: 5.5, edge: 15.0, chroma: 0.035, blur: 36.0, sat: 1.52, ambient: 0.036, spec: 0.14, spec_exp: 16.0, rim: 0.125, rim_w: 1.1, tint: 0.52 },
    Spec { refr: 4.0, edge: 10.0, chroma: 0.025, blur: 24.0, sat: 1.42, ambient: 0.032, spec: 0.14, spec_exp: 16.0, rim: 0.13, rim_w: 1.05, tint: 0.58 },
    Spec { refr: 3.5, edge: 12.0, chroma: 0.02, blur: 34.0, sat: 1.48, ambient: 0.028, spec: 0.11, spec_exp: 18.0, rim: 0.115, rim_w: 1.05, tint: 0.64 },
    Spec { refr: 3.0, edge: 14.0, chroma: 0.015, blur: 40.0, sat: 1.32, ambient: 0.024, spec: 0.10, spec_exp: 18.0, rim: 0.105, rim_w: 1.05, tint: 0.80 },
];

#[derive(Clone, Copy)]
pub(super) struct SnapPlan {
    pub(super) region: Region,
    pub(super) u: usize,
    pub(super) tag: u8,
}

pub(super) struct Job {
    pub(super) pipe: Pipe,
    pub(super) u: usize,
    pub(super) region: Option<Region>,
    pub(super) tag: u8,
    pub(super) shared: bool,
    pub(super) sigma: f32,
    pub(super) bounds: [f32; 4],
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
    pub(super) win_size_pt: [f32; 2],
    pub(super) ptr_pt: Option<[f32; 2]>,
    pub(super) reduced: bool,
    pub(super) playing_level: bool,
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
    pub(super) wave_moving: bool,
    pub(super) bars_moving: bool,
    pub(super) butterfly_moving: bool,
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

fn pyramid_tag(slot: u32, wanted: bool) -> u8 {
    if !wanted { 0 } else { 16 + (slot % 112) as u8 }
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
        self.snap_plans.clear();
        self.at.clear();
        self.layers.clear();
        self.placements.clear();

        let mut summary = SlotSummary {
            moving: false,
            wave_moving: false,
            bars_moving: false,
            butterfly_moving: false,
            snow_moving: false,
            ribbon_moving: false,
            morph_moving: false,
            flows: false,
            audio_reactive: false,
            shapes_present: false,
            bars_n: 0,
        };
        let mut morph_stepped = false;
        self.glass_tag_seen.clear();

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
                    self.jobs.push((n as u32, Job { pipe: Pipe::Field, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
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
                    let want = [i.rect[0], i.rect[1], i.rect[0] + i.rect[2], i.rect[1] + i.rect[3]];
                    let prev_pyr = if has_snap { None } else { gpu.pyr_covering(want) };
                    let has_backdrop = has_snap || prev_pyr.is_some();
                    let is_light = theme::light();
                    let low_q = ctx.st.settings.shader_quality == crate::store::ShaderQuality::Low;
                    let disable_ca = low_q || ctx.st.settings.shader_quality == crate::store::ShaderQuality::Medium || cfg!(target_os = "android");
                    let (refr, chroma, blur) = if has_backdrop {
                        let c = if disable_ca { 0.0 } else { s.chroma };
                        if low_q { (s.refr * 0.65, 0.0, s.blur * 0.75) } else { (s.refr, c, s.blur) }
                    } else {
                        (0.0, 0.0, 0.0)
                    };
                    let base_tint = if is_light {
                        match variant {
                            0 => 0.68,
                            1 => 0.66,
                            2 => 0.62,
                            3 => 0.72,
                            _ => 0.86,
                        }
                    } else {
                        s.tint
                    };
                    let tint = base_tint + 0.06 * hover + 0.10 * press;
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, false);
                    let (region, tag, base_div) = if has_snap {
                        (None, 0, 2)
                    } else if let Some(sp) = prev_pyr {
                        let levels = gpu.pyr_levels(sp.dims, sp.tag).unwrap_or(1);
                        (Some(Region { rect: sp.rect, dims: sp.dims, levels, base_div: sp.base_div }), sp.tag, sp.base_div)
                    } else {
                        (None, 0, 2)
                    };
                    if let Some(r) = &region {
                        u.region = r.rect;
                    }
                    let sigma = if !has_backdrop { -1.0 } else { blur * k };
                    let sat = if is_light { (s.sat * 0.85).clamp(1.0, 1.38) } else { s.sat };
                    let glass_tint = if is_light {
                        [0.978, 0.980, 0.988]
                    } else if variant == Glass::Sheet as u32 {
                        [0.072, 0.075, 0.090]
                    } else {
                        [0.042, 0.045, 0.054]
                    };
                    u.p0 = [refr * k, s.edge * k, chroma, sigma];
                    u.p1 = [0.0, sat, 0.0, s.ambient];
                    u.p2 = [s.spec, s.spec_exp, s.rim, s.rim_w];
                    u.p3 = [region.map_or(0.0, |r| r.levels as f32), 1.0 - hide, -0.9, base_div as f32];
                    let winter_on = ctx.st.winter_active();
                    let mut frost = if winter_on { 1.0 } else { 0.0 };
                    let mut freeze_flash = 0.0f32;
                    if ctx.st.blizzard_active() {
                        let bp = ((ctx.st.now - ctx.st.blizzard_at) as f32 / 2.70).clamp(0.0, 1.0);
                        let pass_w = (ctx.pass_size[0] as f32).max(1.0);
                        let pass_h = (ctx.pass_size[1] as f32).max(1.0);
                        let cx = ((i.rect[0] + i.rect[2] * 0.5) / pass_w).clamp(0.0, 1.0);
                        let cy = ((i.rect[1] + i.rect[3] * 0.5) / pass_h).clamp(0.0, 1.0);
                        let front = (1.0 - cx) * 0.65 + cy * 0.35;
                        let sweep = bp * 1.72 - 0.28;
                        let t_rev = ((sweep - (front - 0.22)) / 0.44).clamp(0.0, 1.0);
                        frost = t_rev * t_rev * (3.0 - 2.0 * t_rev);
                        let d_front = (front - sweep) / 0.24;
                        freeze_flash = (-d_front * d_front).exp() * (1.0 - bp).clamp(0.0, 1.0) * 0.72;
                        summary.moving = true;
                    }
                    let ice_surface = d[3].clamp(0.0, 1.0);
                    let w_pt = i.rect[2] / k.max(0.5);
                    let h_pt = i.rect[3] / k.max(0.5);
                    let rect_pt = [i.rect[0] / k.max(0.5), i.rect[1] / k.max(0.5), w_pt, h_pt];
                    let cap_eligible = winter_on && variant != Glass::Sheet as u32 && ice_surface <= 0.1 && w_pt >= 28.0 && (22.0..=180.0).contains(&h_pt);
                    let tag_key = (variant << 16) | (mark >> 16);
                    let dup = match self.glass_tag_seen.iter_mut().find(|(k, _)| *k == tag_key) {
                        Some((_, count)) => {
                            let c = *count;
                            *count = count.saturating_add(1);
                            c
                        }
                        None => {
                            self.glass_tag_seen.push((tag_key, 1));
                            0
                        }
                    };
                    let cap_id = (u64::from(tag_key) << 16) | u64::from(dup);
                    let (cap_pt, elem_seed, brush_flash) = self.snow_sim.control_cap(
                        cap_id,
                        rect_pt,
                        ctx.win_size_pt,
                        ctx.dt.min(0.05),
                        ctx.st.settings.snow_density.shader_value(),
                        cap_eligible,
                        press > 0.5,
                        ctx.ptr_pt,
                        ctx.reduced,
                        ctx.st.headless,
                    );
                    u.p4 = [frost, if ctx.reduced { 0.0 } else { ctx.snow_t }, ice_surface, freeze_flash];
                    u.tint = rgb4(glass_tint, tint.clamp(0.0, 0.95));
                    let is_sheet = if variant == Glass::Sheet as u32 { 1.0 } else { 0.0 };
                    u.ink = [cap_pt * k, elem_seed, brush_flash, is_sheet];
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Glass, u, region, tag, shared: true, sigma: sigma.max(0.0), bounds: want }));
                }
                SURFACE_GLASS => {
                    let s = &SURFACE_SPECS[(variant as usize).min(SURFACE_SPECS.len() - 1)];
                    let hide = d[0].clamp(0.0, 1.0);
                    if hide >= 0.999 {
                        continue;
                    }
                    let boost = d[1].clamp(0.0, 1.0);
                    let use_accent = d[2] > 0.5 || variant == SurfaceGlass::Accent as u32;
                    let is_light = if d[3] > 0.5 {
                        true
                    } else if d[3] < -0.5 {
                        false
                    } else {
                        theme::light()
                    };
                    let has_snap = !self.snaps.is_empty();
                    let want = [i.rect[0], i.rect[1], i.rect[0] + i.rect[2], i.rect[1] + i.rect[3]];
                    let prev_pyr = if s.frosted && !has_snap { gpu.pyr_covering(want) } else { None };
                    let use_backdrop = s.frosted && (has_snap || prev_pyr.is_some());
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, false);
                    u.view[3] = if is_light { 1.0 } else { 0.0 };
                    let (region, tag, base_div) = if !use_backdrop || has_snap {
                        (None, 0, 2)
                    } else if let Some(sp) = prev_pyr {
                        let levels = gpu.pyr_levels(sp.dims, sp.tag).unwrap_or(1);
                        (Some(Region { rect: sp.rect, dims: sp.dims, levels, base_div: sp.base_div }), sp.tag, sp.base_div)
                    } else {
                        (None, 0, 2)
                    };
                    if let Some(r) = &region {
                        u.region = r.rect;
                    }
                    let sigma = if use_backdrop { s.blur * k } else { -1.0 };
                    let refr = if use_backdrop { s.refr * k } else { 0.0 };
                    let tint_rgb = if use_accent {
                        ctx.accent
                    } else if is_light {
                        s.light_tint
                    } else {
                        s.dark_tint
                    };
                    let tint_a = if is_light { s.light_alpha } else { s.dark_alpha };
                    u.p0 = [refr, s.bezel * k, s.sat, sigma];
                    u.p1 = [s.rim_w * k, s.rim_top + boost * 0.12, s.rim_bot + boost * 0.08, s.rim_side + boost * 0.02];
                    u.p2 = [s.sheen + boost * 0.015, s.inner_glow, 3.2, 1.0 - hide];
                    u.p3 = [region.map_or(0.0, |r| r.levels as f32), 0.0, boost, base_div as f32];
                    u.tint = rgb4(tint_rgb, tint_a);
                    u.ink = [0.96, 0.97, 1.0, s.light_contour];
                    u.p4 = [s.corner_boost, -0.26, -0.965, 0.0];
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::SurfaceGlass, u, region, tag, shared: use_backdrop, sigma: sigma.max(0.0), bounds: want }));
                }
                VEIL => {
                    if d[0] == 0.0 && d[1] == 0.0 {
                        continue;
                    }
                    let mut u = base(i, k, ctx.pass_size, ctx.srgb, ctx.t, 0.0, true);
                    let [x, y, w, h] = i.rect;
                    let bounds = [x, y, x + w, y + h];
                    let sigma = d[2] * k;
                    let veil_div = ctx.st.settings.shader_quality.veil_div();
                    let (region, tag) = if !self.snaps.is_empty() {
                        (None, 0)
                    } else {
                        let r = Region::plan_scaled(bounds, ctx.pass_size, sigma, veil_div);
                        if let Some(ref reg) = r {
                            u.region = reg.rect;
                        }
                        let t = pyramid_tag(n as u32, r.is_some());
                        (r, t)
                    };
                    u.p0 = [if d[0] < 0.0 { d[0] } else { d[0] * k }, d[1] * k, sigma, d[3]];
                    u.p3[0] = region.map_or(0.0, |r| r.levels as f32);
                    u.p3[3] = veil_div as f32;
                    u.tint = rgb4(ctx.canvas, 1.0);
                    let u = gpu.stage(ctx.device, &u);
                    self.jobs.push((n as u32, Job { pipe: Pipe::Veil, u, region, tag, shared: false, sigma, bounds }));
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
                    self.jobs.push((n as u32, Job { pipe: Pipe::Morph, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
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
                    self.jobs.push((n as u32, Job { pipe: Pipe::Ripple, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
                    summary.moving = true;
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
                    self.jobs.push((n as u32, Job { pipe: Pipe::Snow, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
                    summary.snow_moving |= !ctx.reduced;
                    if blizzard {
                        summary.moving = true;
                    }
                }
                SNAP => {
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
        for (snap_pos, &snap_idx) in self.snaps.iter().enumerate() {
            let next = self.snaps.get(snap_pos + 1).copied().unwrap_or(u32::MAX);
            let start = self.jobs.partition_point(|(n, _)| *n <= snap_idx);
            let mut min_x = f32::INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            let mut has_glass = false;
            let mut has_veil = false;
            let mut max_sigma = 0.0f32;
            let mut min_glass_sigma = f32::INFINITY;
            for (n, job) in &self.jobs[start..] {
                if *n >= next {
                    break;
                }
                match job.pipe {
                    Pipe::Glass => {
                        has_glass = true;
                        min_x = min_x.min(job.bounds[0]);
                        min_y = min_y.min(job.bounds[1]);
                        max_x = max_x.max(job.bounds[2]);
                        max_y = max_y.max(job.bounds[3]);
                        max_sigma = max_sigma.max(job.sigma);
                        min_glass_sigma = min_glass_sigma.min(job.sigma);
                    }
                    Pipe::SurfaceGlass if job.shared => {
                        has_glass = true;
                        min_x = min_x.min(job.bounds[0]);
                        min_y = min_y.min(job.bounds[1]);
                        max_x = max_x.max(job.bounds[2]);
                        max_y = max_y.max(job.bounds[3]);
                        max_sigma = max_sigma.max(job.sigma);
                        min_glass_sigma = min_glass_sigma.min(job.sigma);
                    }
                    Pipe::Veil => {
                        has_veil = true;
                        min_x = min_x.min(job.bounds[0]);
                        min_y = min_y.min(job.bounds[1]);
                        max_x = max_x.max(job.bounds[2]);
                        max_y = max_y.max(job.bounds[3]);
                        max_sigma = max_sigma.max(job.sigma);
                    }
                    _ => {}
                }
            }
            if !has_glass && !has_veil {
                self.snap_plans.push(None);
                continue;
            }
            let base_div = ctx.st.settings.shader_quality.blur_div(has_veil, min_glass_sigma);
            let pad = (max_sigma * 1.5).clamp(24.0, 96.0);
            let padded = [min_x - pad, min_y - pad, max_x + pad, max_y + pad];
            let snap_tag = 1 + (snap_pos % 8) as u8;
            let region_opt = Region::plan_scaled(padded, ctx.pass_size, max_sigma, base_div);
            if let Some(r) = region_opt {
                let down_u = gpu.stage(
                    ctx.device,
                    &U {
                        bounds: [0.0, 0.0, ctx.pass_size[0] as f32, ctx.pass_size[1] as f32],
                        region: r.rect,
                        view: [ctx.pass_size[0] as f32, ctx.pass_size[1] as f32, if ctx.srgb { 1.0 } else { 0.0 }, if theme::light() { 1.0 } else { 0.0 }],
                        p3: [0.0, 0.0, 0.0, r.base_div as f32],
                        ..U::default()
                    },
                );
                self.snap_plans.push(Some(SnapPlan { region: r, u: down_u, tag: snap_tag }));
                for (n, job) in &mut self.jobs[start..] {
                    if *n >= next {
                        break;
                    }
                    if matches!(job.pipe, Pipe::Glass | Pipe::Veil) || (job.pipe == Pipe::SurfaceGlass && job.shared) {
                        job.region = Some(r);
                        job.tag = snap_tag;
                        job.shared = true;
                        gpu.patch_region(job.u, r.rect, r.levels, r.base_div);
                    }
                }
            } else {
                self.snap_plans.push(None);
                for (n, job) in &mut self.jobs[start..] {
                    if *n >= next {
                        break;
                    }
                    if matches!(job.pipe, Pipe::Glass) || (job.pipe == Pipe::SurfaceGlass && job.shared) {
                        job.region = None;
                        job.tag = 0;
                        job.shared = false;
                        gpu.disable_backdrop(job.u);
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
            summary.bars_moving = true;
        }
        let bm = m.swap < 1.0 || m.age < APPEAR_S || self.bars_live > 0.001;
        summary.moving |= bm;
        summary.bars_moving |= bm;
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
        self.jobs.push((slot_idx, Job { pipe: Pipe::Bars, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
    }
}
