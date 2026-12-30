use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rune::compose::Frame;
use rune::render::{EffectPhase, EffectSite, Instance};
use rune::wgpu;
use rune_fx::{FxFrame, FxOptions, FxRenderer};

use super::gpu::{Binds, Gpu, Pipe, Region, SharedPyr};
use super::slots::{APPEAR_S, BarMem, FrameCtx};
use super::{
    BARS, BARS_READY, BUTTERFLY, FLOW_EASE_S, FLOW_S, FPS_RESET_GEN, GLASS_READY, GPU_UP, Gfx, MOOD_READY, MORPH, OFF_FPS, PIPES_SETTLED_GEN, READY, RIBBON_READY, STAGE_READY,
    STAT_PYR_BYTES, STAT_PYR_COUNT, STAT_UBUFS, SURFACE_GLASS_READY, TICK_STEP_US, WANTS_TICK, WAVE_READY, off_mask, publish_fps,
};
use crate::app::{Page, Session, State};
use crate::theme;

pub(super) struct Prof {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    pending: Arc<AtomicBool>,
    state: u8,
    sum_ms: f64,
    n: u32,
    max_ms: f64,
}

fn art_id(key: Option<&str>) -> usize {
    key.map_or(0, |k| k.bytes().fold(0xcbf2_9ce4_8422_2325u64, |a, b| (a ^ b as u64).wrapping_mul(0x100_0000_01b3)) as usize)
}

fn region_hash(r: &Region) -> u64 {
    let mut h = (u64::from(r.dims[0]) << 32) | u64::from(r.dims[1]);
    for v in r.rect {
        h = (h ^ u64::from(v.to_bits())).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    h ^ (u64::from(r.base_div) << 8) ^ u64::from(r.levels)
}

fn look_of(f: &Frame<'_, State>, limit: usize, roi: Option<[f32; 4]>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |w: u64| {
        h = (h ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 29;
    };
    let st = &f.rt.state;
    eat(u64::from(f.size.0) << 32 | u64::from(f.size.1));
    eat(u64::from(st.settings.reduce_motion) << 8 | u64::from(theme::light()) << 9);
    for (n, instance) in f.rt.instances.iter().take(limit).enumerate() {
        let [rx, ry, rw, rh] = instance.rect;
        if rw <= 0.0 || rh <= 0.0 {
            continue;
        }
        if let Some([x0, y0, x1, y1]) = roi
            && (rx + rw <= x0 || rx >= x1 || ry + rh <= y0 || ry >= y1)
        {
            continue;
        }
        let mark = f.rt.marks.get(n).copied().unwrap_or(0);
        if matches!(mark & 0xff, BARS | MORPH | BUTTERFLY) {
            continue;
        }
        let words = bytemuck::cast_slice::<Instance, u32>(std::slice::from_ref(instance));
        let (pairs, rem) = words.as_chunks::<2>();
        for chunk in pairs {
            eat(u64::from(chunk[0]) | (u64::from(chunk[1]) << 32));
        }
        if let Some(&last) = rem.first() {
            eat(u64::from(last));
        }
        eat(u64::from(mark));
    }
    h
}

impl Gfx {
    pub(super) fn draw(&mut self, f: &mut Frame<'_, State>) {
        let (device, queue, size) = (f.device, f.queue, f.size);
        let pass_size = [size.0, size.1];
        let st = &f.rt.state;
        if !st.headless
            && let Some(cap_hz) = st.settings.fps_cap.max_hz()
        {
            let monitor_hz = crate::platform::sys::display_refresh_hz();
            let need_pace = monitor_hz.is_none_or(|hz| hz > cap_hz + 2);
            if need_pace {
                let target_us = u64::from(st.settings.fps_cap.step_us()).saturating_sub(1_100);
                let target = std::time::Duration::from_micros(target_us);
                if let Some(prev) = self.last_present_at {
                    let elapsed = prev.elapsed();
                    if elapsed < target {
                        let rem = target - elapsed;
                        if rem > std::time::Duration::from_millis(1) {
                            std::thread::sleep(rem - std::time::Duration::from_micros(500));
                        }
                    }
                }
            }
            self.last_present_at = Some(std::time::Instant::now());
        } else {
            self.last_present_at = None;
        }
        let reduced = st.settings.reduce_motion;
        let accent = if st.page == Page::DesignBoard { crate::ui::design_board::accent_srgb(st) } else { theme::accent_srgb(st.settings.accent, self.smooth.accent) };
        let dt = if st.headless {
            f.dt.clamp(0.0, 0.1) as f32
        } else {
            let now = std::time::Instant::now();
            self.record_live_fps(now, st.settings.show_fps || crate::diag_log::is_enabled());
            self.prev_frame_at.replace(now).map_or(f.dt.clamp(0.0, 0.1) as f32, |prev| prev.elapsed().as_secs_f32().clamp(0.0, 0.1))
        };
        self.smooth.update(dt, st);
        let t = if reduced { 7.3 } else { f.rt.t as f32 };
        let anim_dt = dt.min(0.05);
        if !reduced {
            self.snow_t += anim_dt;
        }
        let ptr_pt = f.rt.pointer.pos.map(|(x, y)| [x, y]);
        let k = f.rt.instances.first().map_or(1.0, |i| i.params[3]).max(0.5);
        let win_size_pt = if st.win_size.get()[0] > 1.0 && st.win_size.get()[1] > 1.0 { st.win_size.get() } else { [pass_size[0] as f32 / k, pass_size[1] as f32 / k] };
        let snow_on = st.winter_active() || st.blizzard_active() || st.new_year_open || st.new_year_pop.t > 0.002;
        self.snow_sim.step(anim_dt, self.snow_t, win_size_pt, st.settings.snow_density.shader_value(), snow_on, reduced, ptr_pt);
        let srgb = f.srgb_blend();
        let (canvas, ink) = (theme::canvas(), theme::ink());
        let playing_level = self.smooth.level > 0.002;
        if !reduced {
            self.field_t += dt * (0.12 + self.smooth.level * 1.4);
        }
        if st.player.playing || playing_level || !self.flowing {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        let flow = {
            let f = ((FLOW_S + FLOW_EASE_S - self.idle) / FLOW_EASE_S).clamp(0.0, 1.0);
            f * f * (3.0 - 2.0 * f)
        };
        if !reduced {
            let want = if st.player.playing { self.smooth.norm[3] } else { 0.0 };
            self.shape_music += (want - self.shape_music) * (1.0 - (-dt * 3.0).exp());
            self.shape_t += dt * flow * (1.0 + 0.5 * self.shape_music);
            let playing = st.player.playing;
            let tempo_want = if playing { (self.smooth.tempo / 115.0).clamp(0.55, 1.65) } else { 0.72 };
            self.wave_tempo += (tempo_want - self.wave_tempo) * (1.0 - (-dt * 0.45).exp());
            let act_want = if playing { 1.0 } else { 0.0 };
            self.wave_active += (act_want - self.wave_active) * (1.0 - (-dt * 2.4).exp());
            let e_want = if playing { (0.62 * self.smooth.level + 0.38 * self.smooth.norm[3]).clamp(0.0, 1.0) } else { 0.0 };
            self.wave_energy += (e_want - self.wave_energy) * (1.0 - (-dt * 0.65).exp());
            let wave_speed = if playing { (0.30 + 0.80 * self.wave_energy) * self.wave_tempo } else { (0.24 + 0.16 * self.wave_energy) * flow };
            self.wave_t += f64::from(dt * wave_speed);
            let bpm_hz = if playing { (f64::from(self.smooth.tempo.clamp(60.0, 180.0)) / 60.0) * std::f64::consts::PI * 0.5 } else { 0.55 * f64::from(flow) };
            self.wave_bpm_phase += f64::from(dt) * bpm_hz;
        }
        let bars_want = if st.player.playing && !reduced { 1.0 } else { 0.0 };
        let rate = if bars_want > self.bars_live { 9.0 } else { 6.0 };
        self.bars_live += (bars_want - self.bars_live) * (1.0 - (-dt * rate).exp());
        if (bars_want - self.bars_live).abs() < 0.002 {
            self.bars_live = bars_want;
        }
        self.bars_t += dt * self.bars_live;
        let bars_were_up = self.bars.iter().any(|b| b.seed >= 0.0 && b.age >= APPEAR_S);
        if self.morph_on && !reduced {
            let speed = 0.84 + 0.28 * self.smooth.level.clamp(0.0, 1.0);
            self.morph_t += dt * speed;
        }
        self.morph_on = false;

        let mut gpu = match self.gpu.take() {
            Some(g) if g.key == f.device_key() => g,
            _ => {
                self.fx = None;
                self.prof = None;
                self.wave_rgb_init = false;
                self.wave_fade = 0.0;
                self.field_fade = 0.0;
                self.snow_fade = 0.0;
                Gpu::new(device, f.device_key())
            }
        };
        if st.session != Session::Live {
            gpu.ensure_pipes(device, f.format, &[Pipe::Glass, Pipe::SurfaceGlass, Pipe::Veil]);
        } else {
            let on_home = st.page == Page::Home && !st.np_open && st.np.t <= 0.001;
            let overlay = st.settings_open
                || st.whats_new_open
                || st.np_settings_open
                || st.menu_open
                || st.vol_open
                || st.popover.is_some()
                || st.track_menu.is_some()
                || st.sheet.is_some()
                || st.download_confirm.is_some()
                || st.name_dialog.is_some()
                || st.delete_playlist_confirm.is_some()
                || st.delete_download_confirm.is_some()
                || st.np_open
                || st.np.t > 0.001
                || st.new_year_open
                || st.new_year_pop.t > 0.002
                || st.blizzard_active();
            let wave_up = gpu.wave_ready(f.format);
            let launching = st.launch.is_some();
            if st.page == Page::Home {
                gpu.ensure_pipes(device, f.format, &[Pipe::Wave, Pipe::Glass, Pipe::SurfaceGlass]);
                if !launching && st.settings.butterflies {
                    gpu.ensure_pipe(device, f.format, Pipe::Butterfly);
                }
            }
            let np_wanted = st.np_open || st.np.t > 0.001 || (!launching && st.current().is_some() && (st.page != Page::Home || wave_up));
            if np_wanted {
                gpu.ensure_pipes(device, f.format, &[Pipe::Bars, Pipe::Ribbon, Pipe::Morph]);
            }
            if !on_home || overlay {
                gpu.ensure_glass(device, f.format);
                if !launching && st.current().is_some() && !st.np_open && st.np.t <= 0.001 && st.page != Page::Home {
                    gpu.ensure_pipe(device, f.format, Pipe::Bars);
                }
            }
            if st.page == Page::Explore || st.page == Page::Search {
                gpu.ensure_pipe(device, f.format, Pipe::Ribbon);
            }
            if st.page == Page::DesignBoard {
                gpu.ensure_pipes(device, f.format, &[Pipe::SurfaceGlass, Pipe::Glass]);
            }
        }
        let first_gpu = !GPU_UP.load(Ordering::Relaxed) && !GPU_UP.swap(true, Ordering::Relaxed);
        let ready_up = !READY.load(Ordering::Relaxed) && !READY.swap(true, Ordering::Relaxed);
        let glass_up = !GLASS_READY.load(Ordering::Relaxed) && gpu.glass_ready(f.format) && !GLASS_READY.swap(true, Ordering::Relaxed);
        let surface_glass_up = !SURFACE_GLASS_READY.load(Ordering::Relaxed) && gpu.surface_glass_ready(f.format) && !SURFACE_GLASS_READY.swap(true, Ordering::Relaxed);
        let wave_up = !WAVE_READY.load(Ordering::Relaxed) && gpu.wave_ready(f.format) && !WAVE_READY.swap(true, Ordering::Relaxed);
        let stage_up = !STAGE_READY.load(Ordering::Relaxed) && gpu.stage_ready(f.format) && !STAGE_READY.swap(true, Ordering::Relaxed);
        let bars_up = !BARS_READY.load(Ordering::Relaxed) && gpu.bars_ready(f.format) && !BARS_READY.swap(true, Ordering::Relaxed);
        let mood_up = !MOOD_READY.load(Ordering::Relaxed) && gpu.mood_ready(f.format) && !MOOD_READY.swap(true, Ordering::Relaxed);
        let ribbon_up = !RIBBON_READY.load(Ordering::Relaxed) && gpu.ribbon_ready(f.format) && !RIBBON_READY.swap(true, Ordering::Relaxed);
        let mut building = !gpu.ready();
        let came_up = first_gpu || ready_up || glass_up || surface_glass_up || wave_up || stage_up || bars_up || mood_up || ribbon_up;
        gpu.begin();
        let step_fade = |cur: &mut f32, ready: bool, dur: f32| {
            if st.headless || reduced {
                *cur = if ready { 1.0 } else { 0.0 };
            } else if ready {
                *cur = (*cur + dt / dur).min(1.0);
            } else {
                *cur = 0.0;
            }
        };
        step_fade(&mut self.wave_fade, gpu.wave_ready(f.format), 0.65);
        step_fade(&mut self.field_fade, gpu.has_pipe(f.format, Pipe::Field), 0.55);
        step_fade(&mut self.snow_fade, gpu.has_pipe(f.format, Pipe::Snow), 0.50);
        if let Some(th) = &st.cover_thumb
            && gpu.set_art(device, queue, art_id(st.palette_key.as_deref()), th)
        {
            self.art_change = 0.0;
        }
        self.art_change = if reduced { 99.0 } else { self.art_change + dt };
        let art_fading = gpu.step_art(queue, dt, reduced);
        let cover_mix = (self.art_change / 1.1).clamp(0.0, 1.0);
        let fps_on = off_mask() & OFF_FPS != 0;
        if fps_on && device.features().contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            self.prof_begin(device, queue, f.encoder);
        }

        let cover_rect = None;
        let ctx = FrameCtx {
            device,
            queue,
            st,
            pass_size,
            srgb,
            dt,
            t,
            snow_t: if reduced { 7.3 } else { self.snow_t },
            win_size_pt,
            ptr_pt,
            reduced,
            playing_level,
            flow,
            cover_mix,
            canvas,
            ink,
            accent,
            bars_were_up,
            cover_rect,
        };
        let summary = self.prepare_slots(&mut gpu, &f.rt.instances, &f.rt.marks, &ctx);
        for (_, job) in &self.jobs {
            gpu.ensure_pipe(device, f.format, job.pipe);
        }
        building |= !gpu.ready();
        if self.was_building && !building {
            PIPES_SETTLED_GEN.fetch_add(1, Ordering::Relaxed);
        }
        self.was_building = building;

        let snap_limit = self
            .snaps
            .iter()
            .enumerate()
            .rev()
            .find_map(|(pos, &idx)| {
                let next = self.snaps.get(pos + 1).copied().unwrap_or(u32::MAX);
                let start = self.jobs.partition_point(|(n, _)| *n <= idx);
                self.jobs[start..]
                    .iter()
                    .take_while(|(n, _)| *n < next)
                    .any(|(_, j)| matches!(j.pipe, Pipe::Glass | Pipe::Veil) || (j.pipe == Pipe::SurfaceGlass && j.shared))
                    .then_some(idx as usize)
            })
            .unwrap_or(0);
        let snap_roi = self.snap_plans.iter().flatten().fold(None, |acc: Option<[f32; 4]>, p| {
            let r = p.region.rect;
            Some(match acc {
                Some(a) => [a[0].min(r[0]), a[1].min(r[1]), a[2].max(r[2]), a[3].max(r[3])],
                None => r,
            })
        });
        let pyramid_key = if snap_limit > 0 {
            let look = look_of(f, snap_limit, snap_roi) ^ ((pass_size[0] as u64) << 32) ^ (pass_size[1] as u64);
            let ui_dynamic = !reduced
                && (summary.ribbon_moving || summary.bars_moving || summary.butterfly_moving)
                && self.jobs.iter().take_while(|(n, _)| (*n as usize) < snap_limit).any(|(_, job)| {
                    (summary.bars_moving && job.pipe == Pipe::Bars)
                        || (summary.butterfly_moving && job.pipe == Pipe::Butterfly)
                        || (summary.ribbon_moving && job.pipe == Pipe::Ribbon)
                });
            let ambient_dynamic = !reduced && summary.wave_moving && self.jobs.iter().take_while(|(n, _)| (*n as usize) < snap_limit).any(|(_, job)| job.pipe == Pipe::Wave);
            let qual_cap = st.settings.shader_quality.max_pyr_hz();
            let sh_hz = f64::from(st.settings.shader_fps.hz());
            let app_hz = st.settings.fps_cap.max_hz().map_or(120.0, f64::from);
            let max_hz = qual_cap.min(sh_hz).min(app_hz);
            let min_step = if cfg!(target_os = "android") { 1.0 / 20.0 } else { 1.0 / 30.0 };
            let key = if ui_dynamic {
                let pyr_hz = if !st.window_focused {
                    max_hz.min(12.0)
                } else if cfg!(target_os = "android") {
                    max_hz.min(20.0)
                } else {
                    max_hz.min(30.0)
                };
                self.last_pyr_look = look;
                self.pyr_dirty = false;
                look ^ ((f.rt.clock * pyr_hz) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            } else if ambient_dynamic {
                let pyr_hz = if !st.window_focused {
                    max_hz.min(6.0)
                } else if cfg!(target_os = "android") {
                    max_hz.min(12.0)
                } else {
                    max_hz.min(15.0)
                };
                self.last_pyr_look = look;
                self.pyr_dirty = false;
                look ^ ((f.rt.clock * pyr_hz) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            } else if st.headless {
                self.last_pyr_look = look;
                self.pyr_dirty = false;
                look
            } else if look != self.last_pyr_look {
                if f.rt.clock - self.last_pyr_at >= min_step {
                    self.last_pyr_look = look;
                    self.last_pyr_at = f.rt.clock;
                    self.pyr_dirty = false;
                    look
                } else {
                    self.pyr_dirty = true;
                    self.last_pyr_key
                }
            } else if self.pyr_dirty && f.rt.clock - self.last_pyr_at >= min_step {
                self.last_pyr_at = f.rt.clock;
                self.pyr_dirty = false;
                look
            } else {
                self.last_pyr_key
            };
            self.last_pyr_key = key;
            key
        } else {
            self.last_pyr_key
        };
        self.flowing = summary.flows;
        for m in self.bars.iter_mut().skip(summary.bars_n) {
            m.gone += dt;
            if m.gone > 0.25 {
                *m = BarMem::NEW;
            }
        }
        if summary.shapes_present {
            self.shapes_gone = 0.0;
        } else {
            self.shapes_gone += dt;
            if self.shapes_gone > 0.25 {
                self.shapes.clear();
            }
        }
        let active_screen = st.active_screen();
        let audio_live = active_screen && !reduced && summary.audio_reactive && (self.smooth.level > 0.002 || self.smooth.beat > 0.01 || self.smooth.stirring());
        let non_morph_moving = summary.moving || summary.ribbon_moving || summary.snow_moving || audio_live || art_fading;
        let want_tick = active_screen && (non_morph_moving || summary.morph_moving);
        let base_step = st.settings.fps_cap.step_us().max(st.settings.shader_fps.step_us());
        let tick_us = if !st.window_focused && !summary.moving && !audio_live && !summary.ribbon_moving && summary.snow_moving {
            base_step.max(66_666)
        } else if (!summary.moving && !audio_live && !summary.ribbon_moving && !art_fading && summary.snow_moving) || (!non_morph_moving && summary.morph_moving) {
            base_step.max(33_333)
        } else {
            base_step
        };
        TICK_STEP_US.store(tick_us, Ordering::Relaxed);
        WANTS_TICK.store(want_tick, Ordering::Relaxed);
        let need_kick = want_tick && tick_us == 0;
        let ui_moving = active_screen && (st.ui_animating || st.menu_moving() || st.scroll_restore.is_some());
        self.animating = active_screen && (building || came_up || ui_moving || need_kick);
        self.fps_was_anim = self.animating;
        self.drew_own = !self.jobs.is_empty() || !self.layers.is_empty();
        if fps_on {
            self.log_fps(f.rt.clock);
        }

        if !self.layers.is_empty() {
            let fx = self.fx.get_or_insert_with(|| FxRenderer::new(device, f.format, FxOptions { dither: true }));
            fx.set_srgb_blend(srgb);
            fx.prepare_with_slots(device, queue, &FxFrame { viewport: [size.0, size.1], scale: 1.0, layers: &self.layers, backdrop: None, sources: &[] }, &self.placements);
        }

        let clear = f.rt.clear_color();
        let timing = self.prof.as_ref().is_some_and(|p| p.state == 0);
        let mut snap: Option<wgpu::TextureView> = None;
        let mut layer_snap: Option<(SharedPyr, wgpu::TextureView, [f32; 2], [u32; 2])> = None;
        gpu.ensure_noise_lut(device, queue);
        gpu.ensure_uniform_capacity(device, gpu.used() + 64);
        if let Some((buf, bytes)) = gpu.uniform_upload() {
            queue.write_buffer(buf, 0, bytes);
        }
        f.ui.prepare(device, queue, &mut f.rt.text.atlas, &f.rt.instances, size);
        let jobs = &self.jobs;
        let snaps = &self.snaps;
        let snap_plans = &self.snap_plans;
        let at = &self.at;
        let fx_opt = &mut self.fx;
        f.ui.draw_with_backdrop(f.encoder, f.target, clear, &mut |phase, s: &EffectSite<'_>| {
            if let Ok(snap_pos) = snaps.binary_search(&s.index) {
                if let EffectPhase::Backdrop(enc) = phase
                    && let Some(bd) = s.backdrop
                {
                    if s.in_layer {
                        if let Some(plan) = snap_plans.get(snap_pos).copied().flatten() {
                            // Rune copies an isolated layer into the pooled full-window backdrop at
                            // its window-pixel origin (`copy_rect::clamp_full_copy_rect`), so
                            // `plan.region` stays in window coordinates and `bounds` clamps taps to
                            // the copied layer rectangle so transparent padding never bleeds in.
                            let [ox, oy] = s.origin;
                            let bx0 = ox.ceil().max(0.0);
                            let by0 = oy.ceil().max(0.0);
                            let bx1 = (bx0 + s.size[0] as f32).min(pass_size[0] as f32);
                            let by1 = (by0 + s.size[1] as f32).min(pass_size[1] as f32);
                            if bx1 > bx0 + 1.0 && by1 > by0 + 1.0 {
                                let layer_tag = 16 + (snap_pos % 8) as u8;
                                let bounds = [bx0, by0, bx1, by1];
                                let down_u = gpu.upload_down_in_layer(device, queue, &plan.region, bounds);
                                let bounds_hash = (u64::from(bx0.to_bits()) << 32) ^ u64::from(by0.to_bits()) ^ (u64::from(bx1.to_bits()) << 16) ^ u64::from(by1.to_bits());
                                let layer_key =
                                    pyramid_key ^ region_hash(&plan.region) ^ bounds_hash ^ ((s.index as u64).wrapping_mul(0x517c_c1b7_2722_0a95)) ^ 0xa5a5_5a5a_f00d_beef;
                                if gpu.pyramid(device, enc, bd, down_u, &plan.region, layer_tag, layer_key) {
                                    layer_snap = Some((
                                        SharedPyr { dims: plan.region.dims, rect: plan.region.rect, tag: layer_tag, base_div: plan.region.base_div, used: gpu.frame_id() },
                                        bd.clone(),
                                        s.origin,
                                        s.size,
                                    ));
                                }
                            }
                        }
                    } else {
                        if let Some(plan) = snap_plans.get(snap_pos).copied().flatten() {
                            let snap_key = pyramid_key ^ region_hash(&plan.region) ^ ((s.index as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
                            if gpu.pyramid(device, enc, bd, plan.u, &plan.region, plan.tag, snap_key) {
                                gpu.record_shared_pyr(plan.region.dims, plan.region.rect, plan.tag, plan.region.base_div);
                            }
                        }
                        let next = snaps.iter().copied().find(|&n| n > s.index).unwrap_or(u32::MAX);
                        let start = jobs.partition_point(|(n, _)| *n <= s.index);
                        for (n, other) in &jobs[start..] {
                            if *n >= next {
                                break;
                            }
                            if !other.shared
                                && let Some(r) = &other.region
                            {
                                let _ = gpu.pyramid(device, enc, bd, other.u, r, other.tag, pyramid_key ^ region_hash(r));
                            }
                        }
                        snap = Some(bd.clone());
                    }
                }
                return;
            }
            if let Ok(pos) = jobs.binary_search_by_key(&s.index, |(n, _)| *n) {
                let job = &jobs[pos].1;
                if s.in_layer {
                    if job.pipe == Pipe::Veil {
                        return;
                    }
                    if let EffectPhase::Draw(pass) = phase
                        && gpu.ensure_layer_pipe(device, s.format, job.pipe)
                    {
                        let is_frosted_glass = job.pipe == Pipe::Glass || (job.pipe == Pipe::SurfaceGlass && job.shared);
                        let want = gpu.rect_of(job.u);
                        let (fb, layer_bd) = if is_frosted_glass {
                            let from_layer = layer_snap.as_ref().and_then(|(sp, bd, origin, lsize)| {
                                (*origin == s.origin
                                    && *lsize == s.size
                                    && sp.rect[0] <= want[0] + 2.0
                                    && sp.rect[1] <= want[1] + 2.0
                                    && sp.rect[2] >= want[2] - 2.0
                                    && sp.rect[3] >= want[3] - 2.0
                                    && gpu.has_pyr(sp.dims, sp.tag))
                                .then_some((*sp, bd))
                            });
                            if let Some((sp, bd)) = from_layer { (Some(sp), Some(bd)) } else { (gpu.pyr_covering(want), None) }
                        } else {
                            (None, None)
                        };
                        let fb_reg = fb.map(|sp| (sp.rect, gpu.pyr_levels(sp.dims, sp.tag).unwrap_or(1), sp.base_div));
                        let u = gpu.upload_in_layer(device, queue, job.u, s.origin, s.size, job.pipe, is_frosted_glass, fb_reg);
                        let b = Binds { bd: layer_bd, pyr: fb.map(|sp| sp.dims), tag: fb.map_or(0, |sp| sp.tag) };
                        gpu.draw(device, pass, s.format, job.pipe, u, b);
                    }
                    return;
                }
                if let EffectPhase::Draw(pass) = phase {
                    let is_frosted_glass = job.pipe == Pipe::Glass || (job.pipe == Pipe::SurfaceGlass && job.shared);
                    if job.pipe == Pipe::Veil {
                        if snap.is_none() || job.region.is_none_or(|r| !gpu.has_pyr(r.dims, job.tag)) {
                            return;
                        }
                        let b = Binds { bd: snap.as_ref(), pyr: job.region.map(|r| r.dims), tag: job.tag };
                        gpu.draw(device, pass, s.format, job.pipe, job.u, b);
                        return;
                    }
                    if is_frosted_glass {
                        let own_ready = job.region.filter(|r| gpu.has_pyr_rect(r.dims, job.tag, r.rect));
                        let (u, pyr_dims, tag, bd_ref) = if let Some(r) = own_ready {
                            (job.u, Some(r.dims), job.tag, snap.as_ref())
                        } else if let Some(sp) = gpu.pyr_covering(gpu.rect_of(job.u)) {
                            let levels = gpu.pyr_levels(sp.dims, sp.tag).unwrap_or(1);
                            let u = gpu.upload_with_region(device, queue, job.u, sp, levels, snap.is_some());
                            (u, Some(sp.dims), sp.tag, snap.as_ref())
                        } else {
                            let u = gpu.upload_without_backdrop(device, queue, job.u);
                            (u, None, 0, None)
                        };
                        let b = Binds { bd: bd_ref, pyr: pyr_dims, tag };
                        gpu.draw(device, pass, s.format, job.pipe, u, b);
                    } else {
                        let b = Binds { bd: None, pyr: None, tag: 0 };
                        gpu.draw(device, pass, s.format, job.pipe, job.u, b);
                    }
                }
                return;
            }
            let Ok(k) = at.binary_search(&s.index) else { return };
            let Some(fx) = fx_opt.as_mut() else { return };
            match phase {
                EffectPhase::Backdrop(enc) => {
                    if let Some(bd) = s.backdrop {
                        fx.blur_backdrop(device, queue, enc, bd, k);
                    }
                }
                EffectPhase::Draw(pass) => {
                    if s.in_layer && s.format != f.format {
                        fx.add_format(device, s.format);
                    }
                    fx.draw_layer_in(pass, s.format, s.origin, k);
                }
            }
        });
        gpu.finish(device, queue, pass_size);
        let evict_gen = f.rt.state.art_evict_gen;
        let moving = f.rt.state.menu_moving() || f.rt.state.is_resizing();
        if !moving && (evict_gen != self.last_art_evict_gen || f.rt.clock - self.last_atlas_rest >= 8.0) {
            f.rt.images.rest();
            f.rt.text.rest();
            self.last_art_evict_gen = evict_gen;
            self.last_atlas_rest = f.rt.clock;
        }
        let (pyrs, pyr_bytes, ubufs) = gpu.stats();
        STAT_PYR_COUNT.store(pyrs, Ordering::Relaxed);
        STAT_PYR_BYTES.store(pyr_bytes, Ordering::Relaxed);
        STAT_UBUFS.store(ubufs, Ordering::Relaxed);
        self.gpu = Some(gpu);
        if let (true, Some(p)) = (timing, self.prof.as_mut()) {
            f.encoder.write_timestamp(&p.set, 1);
            f.encoder.resolve_query_set(&p.set, 0..2, &p.resolve, 0);
            f.encoder.copy_buffer_to_buffer(&p.resolve, 0, &p.read, 0, 16);
            p.state = 1;
        }
    }

    fn prof_begin(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder) {
        let p = self.prof.get_or_insert_with(|| Prof {
            set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("frame time"), ty: wgpu::QueryType::Timestamp, count: 2 }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("frame time"),
                size: 16,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            read: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("frame time"),
                size: 16,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            pending: Default::default(),
            state: 0,
            sum_ms: 0.0,
            n: 0,
            max_ms: 0.0,
        });
        if p.state == 1 {
            let flag = p.pending.clone();
            p.read.slice(..).map_async(wgpu::MapMode::Read, move |_| flag.store(true, Ordering::Release));
            p.state = 2;
        }
        let _ = device.poll(wgpu::PollType::Poll);
        if p.state == 2 && p.pending.load(Ordering::Acquire) {
            let v: [u64; 2] = match p.read.slice(..).get_mapped_range() {
                Ok(data) => match data.split_first_chunk::<8>().and_then(|(a, rest)| rest.split_first_chunk::<8>().map(|(b, _)| (*a, *b))) {
                    Some((a, b)) => [u64::from_le_bytes(a), u64::from_le_bytes(b)],
                    None => [0, 0],
                },
                Err(_) => [0, 0],
            };
            p.read.unmap();
            p.state = 0;
            p.pending.store(false, Ordering::Release);
            let ms = v[1].saturating_sub(v[0]) as f64 * f64::from(queue.get_timestamp_period()) / 1.0e6;
            p.sum_ms += ms;
            p.n += 1;
            p.max_ms = p.max_ms.max(ms);
        }
        if p.state == 0 {
            encoder.write_timestamp(&p.set, 0);
        }
    }

    fn record_live_fps(&mut self, now: std::time::Instant, enabled: bool) {
        let reset_gen = FPS_RESET_GEN.load(Ordering::Relaxed);
        if reset_gen != self.fps_reset_seen {
            self.fps_reset_seen = reset_gen;
            self.fps_ring.clear();
            self.fps_last_draw = None;
            self.fps_last_pub = None;
        }
        if !enabled {
            self.fps_last_draw = None;
            if !self.fps_ring.is_empty() {
                self.fps_ring.clear();
            }
            return;
        }
        if let Some(prev) = self.fps_last_draw.replace(now) {
            let dt = now.duration_since(prev).as_secs_f32();
            let max_dt = if self.fps_was_anim { 2.0 } else { 0.12 };
            if dt > 0.0005 && dt <= max_dt {
                if self.fps_ring.len() >= 360 {
                    self.fps_ring.pop_front();
                }
                self.fps_ring.push_back((now, dt));
            }
        }
        let low_win = std::time::Duration::from_millis(1_500);
        while let Some(&(ts, _)) = self.fps_ring.front() {
            if now.duration_since(ts) > low_win {
                self.fps_ring.pop_front();
            } else {
                break;
            }
        }
        let pub_due = self.fps_last_pub.is_none_or(|p| now.duration_since(p) >= std::time::Duration::from_millis(120));
        if !pub_due || self.fps_ring.is_empty() {
            return;
        }
        self.fps_last_pub = Some(now);
        let avg_win = std::time::Duration::from_millis(1_000);
        let mut avg_sum = 0.0f32;
        let mut avg_n = 0usize;
        let mut buf = [0.0f32; 360];
        let mut low_count = 0usize;
        for &(ts, dt) in &self.fps_ring {
            if low_count < buf.len() {
                buf[low_count] = dt;
                low_count += 1;
            }
            if now.duration_since(ts) <= avg_win {
                avg_sum += dt;
                avg_n += 1;
            }
        }
        if avg_n == 0 {
            for &dt in &buf[..low_count] {
                avg_sum += dt;
            }
            avg_n = low_count;
        }
        let avg = if avg_sum > 0.0 { avg_n as f32 / avg_sum } else { 0.0 };
        let low_n = ((low_count as f32 * 0.01).ceil() as usize).max(1).min(low_count);
        let slice = &mut buf[..low_count];
        slice.select_nth_unstable_by(low_n - 1, |a, b| b.total_cmp(a));
        let low_sum: f32 = slice[..low_n].iter().copied().sum();
        let low1 = if low_sum > 0.0 { (low_n as f32 / low_sum).min(avg) } else { 0.0 };
        publish_fps(avg, low1);
    }

    fn log_fps(&mut self, clock: f64) {
        self.frames += 1;
        if clock - self.fps_at >= 1.0 {
            let gpu_ms = self.prof.as_ref().map_or(String::new(), |p| format!(" gpu {:.2} ms avg, {:.2} max over {} frames", p.sum_ms / f64::from(p.n.max(1)), p.max_ms, p.n));
            let n = f64::from(self.frames.max(1));
            eprintln!("fps {:.1} (drawn {}) runtime {:.2} ms, ours {:.2} ms per frame{gpu_ms}", n / (clock - self.fps_at), self.frames, self.upd_ms / n, self.cpu_ms / n);
            if let Some(p) = self.prof.as_mut() {
                (p.sum_ms, p.n, p.max_ms) = (0.0, 0, 0.0);
            }
            (self.frames, self.upd_ms, self.cpu_ms, self.fps_at) = (0, 0.0, 0.0, clock);
        }
    }
}
