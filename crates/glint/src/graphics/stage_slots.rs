use std::sync::atomic::Ordering;

use rune::render::{Instance, KIND_EFFECT};

use super::gpu::{Gpu, Pipe};
use super::slots::{FrameCtx, Job, SlotRef, SlotSummary, base, ease_out, rgb4};
use super::{COVER_MARK, Gfx, WAVE_FRAME};

fn hsl_rgb(h_deg: f32, s: f32, l: f32) -> [f32; 3] {
    let h = h_deg.rem_euclid(360.0) / 60.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    [(r1 + m).clamp(0.0, 1.0), (g1 + m).clamp(0.0, 1.0), (b1 + m).clamp(0.0, 1.0)]
}

fn normalize_cover_rgb(rgb: [f32; 3], light: bool) -> [f32; 3] {
    let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
    let target = if light { 0.46 } else { 0.58 };
    let mut out = if luma < 0.025 {
        [target, target, target]
    } else {
        let gain = (target / luma).clamp(0.45, 3.2);
        [(rgb[0] * gain).clamp(0.0, 1.0), (rgb[1] * gain).clamp(0.0, 1.0), (rgb[2] * gain).clamp(0.0, 1.0)]
    };
    let grey = 0.2126 * out[0] + 0.7152 * out[1] + 0.0722 * out[2];
    let sat = 1.16;
    for c in &mut out {
        *c = (grey + (*c - grey) * sat).clamp(0.0, 1.0);
    }
    out
}

fn wave_target_rgb(pal: &crate::palette::Palette, has_cover: bool, preset_hue: f32, light: bool) -> [f32; 3] {
    if !has_cover {
        return hsl_rgb(preset_hue, if light { 0.70 } else { 0.74 }, 0.50);
    }
    let c0 = pal.colors[0];
    let c1 = pal.colors[1];
    let acc = pal.accent;
    let raw = [c0[0] * 0.48 + acc[0] * 0.34 + c1[0] * 0.18, c0[1] * 0.48 + acc[1] * 0.34 + c1[1] * 0.18, c0[2] * 0.48 + acc[2] * 0.34 + c1[2] * 0.18];
    normalize_cover_rgb(raw, light)
}

fn wave_stops(rgb: [f32; 3], sec: [f32; 3], canvas: [f32; 3], light: bool) -> ([f32; 3], [f32; 3], [f32; 3]) {
    if light {
        let shadow = [(canvas[0] * 0.96 + rgb[0] * 0.04).clamp(0.0, 1.0), (canvas[1] * 0.96 + rgb[1] * 0.04).clamp(0.0, 1.0), (canvas[2] * 0.96 + rgb[2] * 0.04).clamp(0.0, 1.0)];
        let wash = [(canvas[0] * 0.42 + rgb[0] * 0.58).clamp(0.0, 1.0), (canvas[1] * 0.42 + rgb[1] * 0.58).clamp(0.0, 1.0), (canvas[2] * 0.42 + rgb[2] * 0.58).clamp(0.0, 1.0)];
        let crest = [(sec[0] * 0.85 + 0.15).clamp(0.0, 1.0), (sec[1] * 0.85 + 0.15).clamp(0.0, 1.0), (sec[2] * 0.85 + 0.15).clamp(0.0, 1.0)];
        return (shadow, wash, crest);
    }
    let shadow = [(canvas[0] * 0.97 + rgb[0] * 0.03).clamp(0.0, 1.0), (canvas[1] * 0.97 + rgb[1] * 0.03).clamp(0.0, 1.0), (canvas[2] * 0.97 + rgb[2] * 0.03).clamp(0.0, 1.0)];
    let wash = [(rgb[0] * 0.78).clamp(0.0, 1.0), (rgb[1] * 0.78).clamp(0.0, 1.0), (rgb[2] * 0.78).clamp(0.0, 1.0)];
    let crest = [(sec[0] * 0.66 + 0.34).clamp(0.0, 1.0), (sec[1] * 0.66 + 0.34).clamp(0.0, 1.0), (sec[2] * 0.66 + 0.34).clamp(0.0, 1.0)];
    (shadow, wash, crest)
}

pub(super) fn find_cover_rect(instances: &[Instance], marks: &[u32]) -> Option<[f32; 4]> {
    instances
        .iter()
        .enumerate()
        .filter(|(n, i)| i.params[1] == KIND_EFFECT && marks.get(*n).copied().unwrap_or(0) & 0xff == COVER_MARK)
        .map(|(_, i)| i.rect)
        .max_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])))
}

impl Gfx {
    pub(super) fn stage_player(&mut self, gpu: &mut Gpu, slot_ref: SlotRef<'_>, ctx: &FrameCtx<'_>, _summary: &mut SlotSummary) {
        let SlotRef { idx: slot_idx, inst: i, scale: k, data: d } = slot_ref;
        let cover_pt = (d[1] / 100.0).floor();
        let seed = d[1] - cover_pt * 100.0;
        let [sx, sy, sw, sh] = i.rect;
        let mut half = cover_pt * 0.5 * k;
        let min_hero = 120.0 * k;
        if let Some([cx, cy, cw, ch]) = ctx.cover_rect.filter(|r| r[2] >= min_hero && r[3] >= min_hero) {
            self.song.peak = [(cx + cw * 0.5 - sx) / sw.max(1.0), (cy + ch * 0.5 - sy) / sh.max(1.0)];
            self.song.peak_primed = true;
            half = cw.min(ch) * 0.5;
        } else {
            self.song.peak = [d[2], d[3]];
            self.song.peak_primed = true;
        }
        let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
        u.p0 = [d[0], seed, self.song.peak[0], self.song.peak[1]];
        u.region = rgb4(self.smooth.pal[0], 0.0);
        u.p4 = rgb4(self.smooth.pal[1], 0.0);
        u.tint = rgb4(self.smooth.pal[2], half);
        u.ink = rgb4(ctx.canvas, 1.0);
        let u = gpu.stage(ctx.device, &u);
        self.jobs.push((slot_idx, Job { pipe: Pipe::Stage, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
    }

    pub(super) fn stage_shape(&mut self, gpu: &mut Gpu, slot_ref: SlotRef<'_>, ctx: &FrameCtx<'_>, summary: &mut SlotSummary) {
        let SlotRef { idx: slot_idx, inst: i, scale: k, data: d } = slot_ref;
        summary.shapes_present = true;
        let still = ctx.reduced;
        let flags = d[3].max(0.0) as u32;
        let id = d[1].to_bits() ^ (d[0] as u32).wrapping_mul(0x9e37_79b9);
        let m = self.shapes.entry(id).or_insert([-1.0, -1.0, 0.0, 0.0]);
        for (j, want) in [(flags & 2 != 0) as u32 as f32, (flags & 1) as f32].into_iter().enumerate() {
            if m[j] < 0.0 || still || (want - m[j]).abs() < 0.004 {
                m[j] = want;
            } else {
                m[j] += (want - m[j]) * (1.0 - (-ctx.dt * 11.0).exp());
                summary.moving = true;
            }
        }
        m[2] += ctx.dt;
        if !still {
            m[3] += ctx.dt * 0.8 * m[0];
        }
        let fam = d[0] as u32;
        let pipe = match fam {
            17 => Pipe::Ribbon,
            19 => Pipe::Wave,
            _ => Pipe::Mood,
        };
        let order = (flags >> 2) as f32;
        let appear = if still || matches!(pipe, Pipe::Ribbon | Pipe::Wave) { 1.0 } else { ease_out(((m[2] - 0.04 * order) / 0.55).clamp(0.0, 1.0)) };
        summary.moving |= appear < 1.0;
        let mut hue = d[2];
        let whole = hue <= -500.0;
        if whole {
            hue += 500.0;
        }
        if hue < 0.0 && !gpu.has_art() {
            hue = -hue - 1.0;
        }
        let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
        let raw_t = if still { 3.0 } else { self.shape_t + m[3] };
        let shape_t = raw_t;
        u.p0 = [d[0], d[1], hue, shape_t];
        u.p1 = [m[0], m[1], appear, if still { 0.0 } else { self.shape_music }];
        let mix = if hue < 0.0 && !whole { ctx.cover_mix } else { 1.0 };
        let ribbon_hide = if pipe == Pipe::Ribbon { (order / 60.0).clamp(0.0, 1.0) } else { 0.0 };
        u.p2 = [mix, ribbon_hide, 0.0, 0.0];
        summary.moving |= mix < 1.0;
        if pipe == Pipe::Wave {
            let has_cover = ctx.st.current().is_some() && ctx.st.palette_key.is_some();
            let is_light = crate::theme::light();
            let target_rgb = wave_target_rgb(&ctx.st.palette, has_cover, hue.abs(), is_light);
            if !self.wave_rgb_init || still {
                self.wave_rgb = target_rgb;
                self.wave_rgb_init = true;
            } else {
                let blend = 1.0 - (-ctx.dt * 2.8).exp();
                let mut diff = 0.0f32;
                for j in 0..3 {
                    let delta = target_rgb[j] - self.wave_rgb[j];
                    self.wave_rgb[j] += delta * blend;
                    diff += delta.abs();
                }
                if diff > 0.004 {
                    summary.moving = true;
                }
            }
            let sec_rgb = if has_cover { normalize_cover_rgb(self.smooth.pal[1], is_light) } else { self.wave_rgb };
            let deep_rgb = if has_cover { normalize_cover_rgb(self.smooth.pal[2], is_light) } else { [self.wave_rgb[0] * 0.72, self.wave_rgb[1] * 0.72, self.wave_rgb[2] * 0.72] };
            let (shadow, wash, crest) = wave_stops(self.wave_rgb, sec_rgb, ctx.canvas, is_light);
            let seed = self.wave_seed & 0x00ff_ffff;
            let t_cont = if still { 11.4_f64 } else { self.wave_t };
            let bpm_ph = if still { 2.4_f32 } else { self.wave_bpm_phase as f32 };
            let energy = if still { 0.38 } else { self.wave_energy.clamp(0.0, 1.0) };
            let bass = if still { 0.36 } else { self.smooth.wave_bass.clamp(0.0, 1.0) };
            let mids = if still { 0.42 } else { self.smooth.wave_mids.clamp(0.0, 1.0) };
            let highs = if still { 0.35 } else { self.smooth.wave_highs.clamp(0.0, 1.0) };
            let octave = if still { 0.48 } else { self.smooth.octave.clamp(0.0, 1.0) };
            let tempo_norm = if still { 0.50 } else { ((self.smooth.tempo - 60.0) / 120.0).clamp(0.0, 1.0) };
            let active = if still { 0.85 } else { self.wave_active.clamp(0.0, 1.0) };
            let fy = f32::from_bits(WAVE_FRAME[1].load(Ordering::Relaxed));
            if i.rect[2] >= i.rect[3] {
                u.bounds[2] = u.bounds[2].min(i.rect[0] + i.rect[2] * 0.845);
            } else {
                let focal_y = i.rect[1] + fy * i.rect[3];
                let half_y = i.rect[3] * 0.44;
                u.bounds[1] = u.bounds[1].max(focal_y - half_y);
                u.bounds[3] = u.bounds[3].min(focal_y + half_y);
            }
            let print_mode = (d[0].fract() * 64.0).floor() as i32 / 8;
            let wave_form = i32::from(ctx.st.settings.wave_look.form.min(1));
            let t0 = (t_cont * 0.40) as f32;
            let t1 = (t_cont * 0.26) as f32;
            let t2 = (t_cont * 0.17) as f32;
            let seed_f = ((seed & 0xffff) as f32) * 0.0137;
            u.p0 = [t0, t1, t2, bpm_ph];
            u.p1 = [bass, mids, highs, octave];
            u.p2 = [tempo_norm, energy, seed_f, active];
            u.ink = rgb4(deep_rgb, energy);
            u.region = [
                f32::from_bits(WAVE_FRAME[0].load(Ordering::Relaxed)),
                fy,
                f32::from_bits(WAVE_FRAME[2].load(Ordering::Relaxed)),
                f32::from_bits(WAVE_FRAME[3].load(Ordering::Relaxed)),
            ];
            let wf = self.wave_fade.clamp(0.0, 1.0);
            let wave_alpha = wf * wf * (3.0 - 2.0 * wf);
            u.p3 = rgb4(shadow, appear * wave_alpha);
            if !still && wf < 1.0 {
                summary.moving = true;
            }
            u.tint = rgb4(wash, (print_mode + 8 * wave_form) as f32);
            u.p4 = rgb4(crest, seed as f32);
        } else {
            u.ink = rgb4(ctx.ink, 1.0);
        }
        let u = gpu.stage(ctx.device, &u);
        self.jobs.push((slot_idx, Job { pipe, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
        let active_ribbon = pipe == Pipe::Ribbon && (m[0] > 0.0 || m[1] > 0.0);
        if pipe == Pipe::Ribbon {
            summary.ribbon_moving |= !still && active_ribbon;
        } else if fam == 19 {
            let wave_live = ctx.st.headless || ctx.st.player.playing || ctx.flow > 0.0;
            summary.moving |= !still && wave_live;
            summary.audio_reactive |= !still && ctx.st.player.playing;
            summary.flows = true;
        } else {
            summary.audio_reactive |= !still;
            summary.moving |= !still && (m[0] > 0.0 || ctx.flow > 0.0);
            summary.flows = true;
        }
    }

    pub(super) fn stage_butterfly(&mut self, gpu: &mut Gpu, slot_ref: SlotRef<'_>, ctx: &FrameCtx<'_>, summary: &mut SlotSummary) {
        let SlotRef { idx: slot_idx, inst: i, scale: k, data: d } = slot_ref;
        summary.shapes_present = true;
        let Some(b) = ctx.st.swarm.bugs.get(d[0].max(0.0) as usize) else { return };
        let mut u = base(i, k, ctx.pass_size, ctx.srgb, 0.0, 0.0, true);
        u.p0 = [8.0, d[1], d[2], self.shape_t];
        u.p2 = [b.heading, b.open, b.bank, b.z];
        u.ink = rgb4(ctx.ink, 1.0);
        let u = gpu.stage(ctx.device, &u);
        self.jobs.push((slot_idx, Job { pipe: Pipe::Butterfly, u, region: None, tag: 0, shared: false, sigma: 0.0, bounds: [0.0; 4] }));
    }
}
