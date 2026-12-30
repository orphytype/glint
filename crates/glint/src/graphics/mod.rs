mod audio_signal;
mod composer;
mod gpu;
mod slots;
mod snow_sim;
mod stage_slots;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use rune::compose::{Compositor, Frame};
use rune::wgpu;
use rune_fx::{FxLayer, FxRenderer, FxSlot};

use crate::app::State;
use audio_signal::{Smooth, Song};
use composer::Prof;
use gpu::Gpu;
use slots::{BarMem, Job, SnapPlan};
use snow_sim::SnowSim;

pub use slots::{Glass, SurfaceGlass, glass_tagged, surface_glass_mark};

pub const FIELD: u32 = 16;
pub const GLASS: u32 = 18;
pub const VEIL: u32 = 19;
pub const SNAP: u32 = 21;
pub const MORPH: u32 = 23;
pub const BARS: u32 = 24;
pub const WAVE_N: usize = 256;
pub const COVER_MARK: u32 = 27;
pub const SHAPE: u32 = 28;
pub const STAGE: u32 = 29;
pub const BUTTERFLY: u32 = 30;
#[allow(dead_code)]
pub const RIPPLE: u32 = 31;
pub const SNOW: u32 = 32;
pub const SURFACE_GLASS: u32 = 33;
pub const SPARKLES: u32 = 6;

const OFF_GLASS: u16 = 1 << 0;
const OFF_VEIL: u16 = 1 << 1;
const OFF_SNAP: u16 = 1 << 2;
const OFF_FIELD: u16 = 1 << 3;
const OFF_MORPH: u16 = 1 << 4;
const OFF_BARS: u16 = 1 << 5;
const OFF_SHAPES: u16 = 1 << 6;
const OFF_STAGE: u16 = 1 << 7;
const OFF_FPS: u16 = 1 << 8;

fn off_mask() -> u16 {
    static MASK: OnceLock<u16> = OnceLock::new();
    *MASK.get_or_init(|| {
        let mut m = 0u16;
        if let Ok(val) = std::env::var("GLINT_FXOFF") {
            for part in val.split(',') {
                match part.trim() {
                    "glass" => m |= OFF_GLASS,
                    "veil" => m |= OFF_VEIL,
                    "snap" => m |= OFF_SNAP,
                    "field" => m |= OFF_FIELD,
                    "morph" => m |= OFF_MORPH,
                    "bars" => m |= OFF_BARS,
                    "shapes" => m |= OFF_SHAPES,
                    "stage" => m |= OFF_STAGE,
                    "fps" => m |= OFF_FPS,
                    _ => {}
                }
            }
        }
        m
    })
}

fn off_kind(kind: u32) -> bool {
    let m = off_mask();
    match kind {
        GLASS => m & OFF_GLASS != 0,
        VEIL => m & OFF_VEIL != 0,
        SNAP => m & OFF_SNAP != 0,
        FIELD => m & OFF_FIELD != 0,
        MORPH => m & OFF_MORPH != 0,
        BARS => m & OFF_BARS != 0,
        COVER_MARK => true,
        SHAPE | BUTTERFLY => m & OFF_SHAPES != 0,
        STAGE => m & OFF_STAGE != 0,
        _ => false,
    }
}

fn hex3(c: [f32; 3]) -> u32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    (q(c[0]) << 16) | (q(c[1]) << 8) | q(c[2])
}

pub static READY: AtomicBool = AtomicBool::new(false);
pub static GLASS_READY: AtomicBool = AtomicBool::new(false);
pub static SURFACE_GLASS_READY: AtomicBool = AtomicBool::new(false);
pub static WAVE_READY: AtomicBool = AtomicBool::new(false);
pub static STAGE_READY: AtomicBool = AtomicBool::new(false);
pub static BARS_READY: AtomicBool = AtomicBool::new(false);
pub static MOOD_READY: AtomicBool = AtomicBool::new(false);
pub static RIBBON_READY: AtomicBool = AtomicBool::new(false);
pub static GPU_UP: AtomicBool = AtomicBool::new(false);
pub static PIPES_SETTLED_GEN: AtomicU64 = AtomicU64::new(0);

pub(super) static WAVE_FRAME: [AtomicU32; 4] =
    [AtomicU32::new(0.65f32.to_bits()), AtomicU32::new(0.50f32.to_bits()), AtomicU32::new(0.62f32.to_bits()), AtomicU32::new(1.0f32.to_bits())];

pub fn set_wave_frame(fx: f32, fy: f32, min_w_frac: f32, zoom: f32) {
    WAVE_FRAME[0].store(fx.to_bits(), Ordering::Relaxed);
    WAVE_FRAME[1].store(fy.to_bits(), Ordering::Relaxed);
    WAVE_FRAME[2].store(min_w_frac.to_bits(), Ordering::Relaxed);
    WAVE_FRAME[3].store(zoom.to_bits(), Ordering::Relaxed);
}

pub(super) static WANTS_TICK: AtomicBool = AtomicBool::new(false);
pub(super) static TICK_STEP_US: AtomicU32 = AtomicU32::new(16_667);
static FPS_CAP_CODE: AtomicU8 = AtomicU8::new(0);
static SHADER_FPS_CODE: AtomicU8 = AtomicU8::new(2);
static SHADER_QUALITY_CODE: AtomicU8 = AtomicU8::new(if cfg!(target_os = "android") { 1 } else { 2 });
pub(super) static STAT_PYR_COUNT: AtomicU32 = AtomicU32::new(0);
pub(super) static STAT_PYR_BYTES: AtomicU64 = AtomicU64::new(0);
pub(super) static STAT_UBUFS: AtomicU32 = AtomicU32::new(0);
pub(super) static SNOW_CLEAR_GEN: AtomicU32 = AtomicU32::new(0);
pub(super) static SNOW_BLIZZARD_GEN: AtomicU32 = AtomicU32::new(0);
pub(super) static SNOW_ADD_MINS: AtomicU32 = AtomicU32::new(0);

#[cfg_attr(not(feature = "dev-tools"), allow(dead_code))]
pub fn trigger_snow_clear() {
    SNOW_CLEAR_GEN.fetch_add(1, Ordering::Relaxed);
}

pub fn trigger_snow_blizzard() {
    SNOW_BLIZZARD_GEN.fetch_add(1, Ordering::Relaxed);
}

#[cfg_attr(not(feature = "dev-tools"), allow(dead_code))]
pub fn add_snow_minutes(mins: f32) {
    let bits = SNOW_ADD_MINS.load(Ordering::Relaxed);
    let cur = f32::from_bits(bits);
    let next = (if cur.is_finite() { cur } else { 0.0 } + mins.max(0.0)).min(60.0);
    SNOW_ADD_MINS.store(next.to_bits(), Ordering::Relaxed);
}

pub fn gpu_stats() -> (usize, usize, usize) {
    (STAT_PYR_COUNT.load(Ordering::Relaxed) as usize, STAT_PYR_BYTES.load(Ordering::Relaxed) as usize, STAT_UBUFS.load(Ordering::Relaxed) as usize)
}

static LIVE_FPS_AVG: AtomicU32 = AtomicU32::new(0);
static LIVE_FPS_LOW1: AtomicU32 = AtomicU32::new(0);
pub(super) static FPS_RESET_GEN: AtomicU32 = AtomicU32::new(0);

pub(super) fn publish_fps(avg: f32, low1: f32) {
    LIVE_FPS_AVG.store(avg.to_bits(), Ordering::Relaxed);
    LIVE_FPS_LOW1.store(low1.to_bits(), Ordering::Relaxed);
}

pub fn live_fps() -> (f32, f32) {
    (f32::from_bits(LIVE_FPS_AVG.load(Ordering::Relaxed)), f32::from_bits(LIVE_FPS_LOW1.load(Ordering::Relaxed)))
}

pub fn reset_fps() {
    LIVE_FPS_AVG.store(0, Ordering::Relaxed);
    LIVE_FPS_LOW1.store(0, Ordering::Relaxed);
    FPS_RESET_GEN.fetch_add(1, Ordering::Relaxed);
}

pub fn wants_tick() -> bool {
    WANTS_TICK.load(Ordering::Relaxed)
}

fn refresh_tick_step() {
    let app_us = crate::store::FpsCap::from_code(FPS_CAP_CODE.load(Ordering::Relaxed)).step_us();
    let sh_us = crate::store::ShaderFps::from_code(SHADER_FPS_CODE.load(Ordering::Relaxed)).step_us();
    TICK_STEP_US.store(app_us.max(sh_us), Ordering::Relaxed);
}

pub fn set_fps_cap(cap: crate::store::FpsCap) {
    FPS_CAP_CODE.store(cap.code(), Ordering::Relaxed);
    refresh_tick_step();
}

pub fn set_shader_fps(cap: crate::store::ShaderFps) {
    SHADER_FPS_CODE.store(cap.code(), Ordering::Relaxed);
    refresh_tick_step();
}

pub fn set_shader_quality(quality: crate::store::ShaderQuality) {
    SHADER_QUALITY_CODE.store(quality.code(), Ordering::Relaxed);
}

#[allow(dead_code)]
pub fn fps_cap() -> crate::store::FpsCap {
    crate::store::FpsCap::from_code(FPS_CAP_CODE.load(Ordering::Relaxed))
}

#[allow(dead_code)]
pub fn shader_quality() -> crate::store::ShaderQuality {
    crate::store::ShaderQuality::from_code(SHADER_QUALITY_CODE.load(Ordering::Relaxed))
}

pub fn tick_step_s() -> f64 {
    f64::from(TICK_STEP_US.load(Ordering::Relaxed)) / 1_000_000.0
}

pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}

pub fn glass_ready() -> bool {
    GLASS_READY.load(Ordering::Relaxed)
}

pub fn glass_enabled() -> bool {
    glass_ready()
}

pub fn surface_glass_ready() -> bool {
    SURFACE_GLASS_READY.load(Ordering::Relaxed)
}

pub fn wave_ready() -> bool {
    off_mask() & OFF_SHAPES == 0 && WAVE_READY.load(Ordering::Relaxed)
}

pub fn wave_settled() -> bool {
    off_mask() & OFF_SHAPES != 0 || WAVE_READY.load(Ordering::Relaxed)
}

pub fn glass_settled() -> bool {
    off_mask() & OFF_GLASS != 0 || GLASS_READY.load(Ordering::Relaxed)
}

pub fn stage_ready() -> bool {
    off_mask() & OFF_STAGE == 0 && STAGE_READY.load(Ordering::Relaxed)
}

pub fn stage_settled() -> bool {
    off_mask() & OFF_STAGE != 0 || STAGE_READY.load(Ordering::Relaxed)
}

pub fn bars_ready() -> bool {
    off_mask() & OFF_BARS == 0 && BARS_READY.load(Ordering::Relaxed)
}

pub fn mood_ready() -> bool {
    off_mask() & OFF_SHAPES == 0 && MOOD_READY.load(Ordering::Relaxed)
}

pub fn ribbon_ready() -> bool {
    off_mask() & OFF_SHAPES == 0 && RIBBON_READY.load(Ordering::Relaxed)
}

pub fn pipes_settled_gen() -> u64 {
    PIPES_SETTLED_GEN.load(Ordering::Relaxed)
}

pub fn gpu_up() -> bool {
    GPU_UP.load(Ordering::Relaxed)
}

static PARKED: Mutex<Option<(Option<Gpu>, Option<FxRenderer>)>> = Mutex::new(None);

pub fn release_gpu() {
    let parked = PARKED.lock().map(|mut p| p.take()).unwrap_or_default();
    drop(parked);
    GPU_UP.store(false, Ordering::Relaxed);
    READY.store(false, Ordering::Relaxed);
    GLASS_READY.store(false, Ordering::Relaxed);
    SURFACE_GLASS_READY.store(false, Ordering::Relaxed);
    WAVE_READY.store(false, Ordering::Relaxed);
    STAGE_READY.store(false, Ordering::Relaxed);
    BARS_READY.store(false, Ordering::Relaxed);
    MOOD_READY.store(false, Ordering::Relaxed);
    RIBBON_READY.store(false, Ordering::Relaxed);
    STAT_PYR_COUNT.store(0, Ordering::Relaxed);
    STAT_PYR_BYTES.store(0, Ordering::Relaxed);
    STAT_UBUFS.store(0, Ordering::Relaxed);
}

pub fn snap_slot(el: rune::El) -> rune::El {
    if glass_enabled() || surface_glass_ready() { el.effect(SNAP).effect_backdrop(true) } else { el }
}

pub fn veil_slot(el: rune::El, data: [f32; 4]) -> rune::El {
    if glass_enabled() { el.effect(VEIL).effect_data(data) } else { el }
}

pub trait Slot: Sized {
    fn fx(self, mark: u32) -> Self;
    fn fx_data(self, data: [f32; 4]) -> Self;
    fn fx_bleed(self, points: f32) -> Self;
}

impl Slot for rune::El {
    fn fx(self, mark: u32) -> Self {
        if ready() { self.effect(mark) } else { self }
    }
    fn fx_data(self, data: [f32; 4]) -> Self {
        if ready() { self.effect_data(data) } else { self }
    }
    fn fx_bleed(self, points: f32) -> Self {
        if ready() { self.effect_bleed(points) } else { self }
    }
}

pub(super) const FLOW_S: f32 = 2.5;
pub(super) const FLOW_EASE_S: f32 = 1.5;

pub struct Gfx {
    fx: Option<FxRenderer>,
    gpu: Option<Gpu>,
    smooth: Smooth,
    animating: bool,
    drew_own: bool,
    idle: f32,
    field_t: f32,
    morph_t: f32,
    marker_run: f32,
    morph_on: bool,
    morph_bars: [f32; 3],
    shape_t: f32,
    shape_music: f32,
    wave_t: f64,
    wave_bpm_phase: f64,
    wave_seed: u32,
    wave_energy: f32,
    wave_tempo: f32,
    wave_active: f32,
    wave_rgb: [f32; 3],
    wave_rgb_init: bool,
    wave_fade: f32,
    field_fade: f32,
    snow_fade: f32,
    snow_t: f32,
    snow_sim: SnowSim,
    prev_frame_at: Option<std::time::Instant>,
    last_present_at: Option<std::time::Instant>,
    fps_ring: std::collections::VecDeque<(std::time::Instant, f32)>,
    fps_last_draw: Option<std::time::Instant>,
    fps_last_pub: Option<std::time::Instant>,
    fps_was_anim: bool,
    fps_reset_seen: u32,
    last_pyr_key: u64,
    last_pyr_look: u64,
    last_pyr_at: f64,
    pyr_dirty: bool,
    shapes: HashMap<u32, [f32; 4]>,
    shapes_gone: f32,
    song: Song,
    art_change: f32,
    bars: [BarMem; 3],
    bars_live: f32,
    bars_t: f32,
    wave_id: String,
    wave_now: Vec<f32>,
    wave_from_real: bool,
    wave_mix: f32,
    flowing: bool,
    jobs: Vec<(u32, Job)>,
    snaps: Vec<u32>,
    snap_plans: Vec<Option<SnapPlan>>,
    at: Vec<u32>,
    layers: Vec<FxLayer>,
    placements: Vec<FxSlot>,
    glass_tag_seen: Vec<(u32, u16)>,
    frames: u32,
    upd_ms: f64,
    cpu_ms: f64,
    fps_at: f64,
    prof: Option<Prof>,
    was_building: bool,
    last_atlas_rest: f64,
    last_art_evict_gen: u64,
}

impl Gfx {
    pub fn new() -> Gfx {
        let wave_seed = if crate::app::is_headless() {
            0x5a3c_1f7bu32
        } else {
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x1234_5678u64, |d| d.as_nanos() as u64);
            let mut h = (nanos as u32) ^ ((nanos >> 32) as u32).wrapping_mul(0x9e37_79b9);
            h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
            h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
            h ^ (h >> 16)
        };
        Gfx {
            fx: None,
            gpu: None,
            smooth: Smooth::new(),
            animating: true,
            drew_own: true,
            idle: 0.0,
            field_t: 0.0,
            morph_t: 0.0,
            marker_run: 0.0,
            morph_on: false,
            morph_bars: [0.0; 3],
            shape_t: 0.0,
            shape_music: 0.0,
            wave_t: if crate::app::is_headless() { 6.4 } else { f64::from(wave_seed % 61) * 0.23 },
            wave_bpm_phase: if crate::app::is_headless() { 2.1 } else { f64::from(wave_seed % 37) * 0.17 },
            wave_seed,
            wave_energy: 0.0,
            wave_tempo: 1.0,
            wave_active: 0.0,
            wave_rgb: [0.16, 0.16, 0.18],
            wave_rgb_init: false,
            wave_fade: if crate::app::is_headless() { 1.0 } else { 0.0 },
            field_fade: if crate::app::is_headless() { 1.0 } else { 0.0 },
            snow_fade: if crate::app::is_headless() { 1.0 } else { 0.0 },
            snow_t: if crate::app::is_headless() { 7.3 } else { 0.0 },
            snow_sim: SnowSim::new(),
            prev_frame_at: None,
            last_present_at: None,
            fps_ring: std::collections::VecDeque::with_capacity(256),
            fps_last_draw: None,
            fps_last_pub: None,
            fps_was_anim: false,
            fps_reset_seen: 0,
            last_pyr_key: 0,
            last_pyr_look: 0,
            last_pyr_at: -10.0,
            pyr_dirty: false,
            shapes: HashMap::new(),
            shapes_gone: 1.0,
            song: Song::new(),
            art_change: 99.0,
            bars: [BarMem::NEW; 3],
            bars_live: 0.0,
            bars_t: 0.0,
            wave_id: String::new(),
            wave_now: Vec::new(),
            wave_from_real: false,
            wave_mix: 0.0,
            flowing: false,
            jobs: Vec::new(),
            snaps: Vec::new(),
            snap_plans: Vec::new(),
            at: Vec::new(),
            layers: Vec::new(),
            placements: Vec::new(),
            glass_tag_seen: Vec::new(),
            frames: 0,
            upd_ms: 0.0,
            cpu_ms: 0.0,
            fps_at: 0.0,
            prof: None,
            was_building: false,
            last_atlas_rest: 0.0,
            last_art_evict_gen: 0,
        }
    }
}

impl Compositor<State> for Gfx {
    fn features(&self) -> wgpu::Features {
        if off_mask() & OFF_FPS != 0 { wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS } else { wgpu::Features::empty() }
    }

    fn animating(&self) -> bool {
        self.animating
    }

    fn draws_own(&self) -> bool {
        self.drew_own
    }

    fn release_gpu(&mut self) {
        self.gpu = None;
        self.fx = None;
        self.prof = None;
        self.wave_rgb_init = false;
        self.snow_sim.clear();
        release_gpu();
    }

    fn render(&mut self, f: &mut Frame<'_, State>) {
        let began = std::time::Instant::now();
        self.upd_ms += f.update_ms;
        if let Some((gpu, fx)) = PARKED.lock().ok().and_then(|mut p| p.take()) {
            (self.gpu, self.fx) = (gpu, fx);
        }
        self.draw(f);
        if let Ok(mut p) = PARKED.lock() {
            *p = Some((self.gpu.take(), self.fx.take()));
        }
        self.cpu_ms += began.elapsed().as_secs_f64() * 1e3;
    }
}
