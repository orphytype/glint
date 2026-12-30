use rune::wgpu;

use super::{Gpu, HDR, PYR_FMT, Pipe};

const MAX_LEVELS: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub rect: [f32; 4],
    pub dims: [u32; 2],
    pub levels: u32,
    pub base_div: u32,
}

impl Region {
    pub fn plan_scaled(want: [f32; 4], pass: [u32; 2], sigma: f32, base_div: u32) -> Option<Region> {
        let x0 = want[0].floor().clamp(0.0, pass[0] as f32);
        let y0 = want[1].floor().clamp(0.0, pass[1] as f32);
        let x1 = want[2].ceil().clamp(0.0, pass[0] as f32);
        let y1 = want[3].ceil().clamp(0.0, pass[1] as f32);
        let (w, h) = (x1 - x0, y1 - y0);
        if w < 8.0 || h < 8.0 {
            return None;
        }
        let base_div = base_div.max(2);
        let small = ((w / base_div as f32).ceil() as u32).min((h / base_div as f32).ceil() as u32);
        let by_size = (u32::BITS - small.leading_zeros()).clamp(1, MAX_LEVELS);
        let needed = (sigma / (0.79 * base_div as f32)).max(1.0).log2().floor() as u32 + 2;
        let levels = by_size.min(needed.max(1));
        let grid = (base_div << levels.saturating_sub(1)).clamp(base_div, 64) as f32;
        let (x0, y0) = ((x0 / grid).floor() * grid, (y0 / grid).floor() * grid);
        let (x1, y1) = ((x1 / grid).ceil() * grid, (y1 / grid).ceil() * grid);
        let dims = [((x1 - x0) / base_div as f32).round().max(1.0) as u32, ((y1 - y0) / base_div as f32).round().max(1.0) as u32];
        Some(Region { rect: [x0, y0, x1, y1], dims, levels, base_div })
    }
}

pub(super) struct Pyr {
    _tex: wgpu::Texture,
    pub(super) full: wgpu::TextureView,
    pub(super) mips: Vec<wgpu::TextureView>,
    pub(super) binds: Vec<wgpu::BindGroup>,
    pub(super) used: u64,
    pub(super) source_key: u64,
    pub(super) rect: [f32; 4],
    pub(super) base_div: u32,
}

impl Gpu {
    fn make_pyr(&self, device: &wgpu::Device, region: &Region) -> Pyr {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("blur pyramid"),
            size: wgpu::Extent3d { width: region.dims[0], height: region.dims[1], depth_or_array_layers: 1 },
            mip_level_count: region.levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PYR_FMT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let full = tex.create_view(&Default::default());
        let mips: Vec<wgpu::TextureView> =
            (0..region.levels).map(|m| tex.create_view(&wgpu::TextureViewDescriptor { base_mip_level: m, mip_level_count: Some(1), ..Default::default() })).collect();
        let binds = (0..region.levels.saturating_sub(1) as usize).map(|k| self.dbind_tex(device, &mips[k])).collect();
        Pyr { _tex: tex, full, mips, binds, used: self.frame, source_key: u64::MAX, rect: region.rect, base_div: region.base_div }
    }

    fn dbind_tex(&self, device: &wgpu::Device, src: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glint pyramid"),
            layout: &self.down_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(src) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        })
    }

    #[expect(clippy::too_many_arguments, reason = "each is a different resource of the same pass")]
    pub fn pyramid(&mut self, device: &wgpu::Device, enc: &mut wgpu::CommandEncoder, src: &wgpu::TextureView, u: usize, region: &Region, tag: u8, source_key: u64) -> bool {
        let key = (region.dims[0], region.dims[1], tag);
        let frame = self.frame;
        if let Some(p) = self.pyrs.get_mut(&key)
            && p.mips.len() == region.levels as usize
            && p.base_div == region.base_div
            && p.source_key == source_key
            && p.rect == region.rect
        {
            p.used = frame;
            return true;
        }
        if !self.has_pipe(PYR_FMT, Pipe::Down0) || (region.levels > 1 && !self.has_pipe(PYR_FMT, Pipe::Down)) {
            return false;
        }
        if self.pyrs.get(&key).is_none_or(|p| p.mips.len() != region.levels as usize || p.base_div != region.base_div) {
            self.pyrs.retain(|k, p| k.2 != tag || frame.saturating_sub(p.used) <= 1);
            let p = self.make_pyr(device, region);
            self.pyrs.insert(key, p);
        }
        let first_idx = if let Some(idx) = self.first_binds.iter().position(|(v, _, _)| v == src) {
            self.first_binds[idx].2 = frame;
            idx
        } else {
            let group = self.dbind_tex(device, src);
            self.first_binds.push((src.clone(), group, frame));
            self.first_binds.len() - 1
        };
        let Some(p) = self.pyrs.get_mut(&key) else { return false };
        p.used = frame;
        p.source_key = source_key;
        p.rect = region.rect;
        p.base_div = region.base_div;
        let first_bind = &self.first_binds[first_idx].1;
        for k in 0..region.levels as usize {
            let (pipe, bind) = if k == 0 { (Pipe::Down0, first_bind) } else { (Pipe::Down, &p.binds[k - 1]) };
            let pipeline = &self.pipes[&(PYR_FMT, pipe)];
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blur pyramid"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &p.mips[k],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        #[allow(clippy::undocumented_unsafe_blocks)]
                        load: wgpu::LoadOp::DontCare(unsafe { wgpu::LoadOpDontCare::enabled() }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.ubind, &[u as u32 * self.ustride]);
            pass.set_bind_group(1, bind, &[]);
            pass.draw(0..4, 0..1);
        }
        true
    }

    pub fn set_wave(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, now: &[f32], from: &[f32]) {
        let w = (crate::fx::WAVE_N / 4) as u32;
        let (tex, _) = self.wave.get_or_insert_with(|| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("waveform"),
                size: wgpu::Extent3d { width: w, height: 2, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: HDR,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        });
        let mut data = [0u16; crate::fx::WAVE_N * 2];
        for i in 0..crate::fx::WAVE_N {
            data[i] = half(now.get(i).copied().unwrap_or(0.0));
            data[crate::fx::WAVE_N + i] = half(from.get(i).copied().unwrap_or(0.0));
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(&data),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * w), rows_per_image: Some(2) },
            wgpu::Extent3d { width: w, height: 2, depth_or_array_layers: 1 },
        );
    }

    pub fn ensure_noise_lut(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.noise_lut.is_some() {
            return;
        }
        const N: u32 = 128;
        const P_LOW: i32 = 16;
        const P_HI: i32 = 32;
        let hash_tile = |ix: i32, iy: i32, period: i32, seed: u32| -> f32 {
            let x = ix.rem_euclid(period) as u32;
            let y = iy.rem_euclid(period) as u32;
            let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b) ^ seed;
            h ^= h >> 16;
            h = h.wrapping_mul(0x7feb_352d);
            h ^= h >> 15;
            h = h.wrapping_mul(0x846c_a68b);
            h ^= h >> 16;
            (h & 0x00ff_ffff) as f32 * (1.0 / 16_777_216.0)
        };
        let sample_val_grad = |u: f32, v: f32, period: i32, seed: u32| -> (f32, f32, f32) {
            let px = u * period as f32;
            let py = v * period as f32;
            let ix = px.floor() as i32;
            let iy = py.floor() as i32;
            let fx = px - ix as f32;
            let fy = py - iy as f32;
            let sx = fx * fx * (3.0 - 2.0 * fx);
            let sy = fy * fy * (3.0 - 2.0 * fy);
            let dsx = 6.0 * fx * (1.0 - fx);
            let dsy = 6.0 * fy * (1.0 - fy);
            let a = hash_tile(ix, iy, period, seed);
            let b = hash_tile(ix + 1, iy, period, seed);
            let c = hash_tile(ix, iy + 1, period, seed);
            let d = hash_tile(ix + 1, iy + 1, period, seed);
            let k1 = b - a;
            let k2 = c - a;
            let k3 = a - b - c + d;
            let val = a + k1 * sx + k2 * sy + k3 * sx * sy;
            let gx = dsx * (k1 + k3 * sy);
            let gy = dsy * (k2 + k3 * sx);
            (val, gx, gy)
        };
        let mut rgba = vec![0u8; (N * N * 4) as usize];
        for y in 0..N {
            let v = (y as f32 + 0.5) / N as f32;
            for x in 0..N {
                let u = (x as f32 + 0.5) / N as f32;
                let (val, gx, gy) = sample_val_grad(u, v, P_LOW, 0x1234_5678);
                let (fine, _, _) = sample_val_grad(u, v, P_HI, 0x9abc_def0);
                let o = ((y * N + x) * 4) as usize;
                rgba[o] = (val.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                rgba[o + 1] = ((gx * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                rgba[o + 2] = ((gy * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                rgba[o + 3] = (fine.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glint noise lut"),
            size: wgpu::Extent3d { width: N, height: N, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * N), rows_per_image: Some(N) },
            wgpu::Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        );
        self.noise_lut = Some(tex.create_view(&wgpu::TextureViewDescriptor::default()));
        // Clear any bind groups that were created with dummy before the LUT existed.
        self.binds.clear();
    }

    pub fn has_snow_tex(&self) -> bool {
        self.snow_tex.is_some() && self.snow_valid
    }

    pub fn set_snow_sim(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, texels: &[[f32; 4]; crate::fx::snow_sim::PUFF_MAX], active_puffs: usize) {
        if active_puffs == 0 && self.snow_tex.is_some() && self.snow_valid {
            return;
        }
        let w = crate::fx::snow_sim::PUFF_MAX as u32;
        let (tex, _) = self.snow_tex.get_or_insert_with(|| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("snow puffs"),
                size: wgpu::Extent3d { width: w, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: HDR,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        });
        let mut data = [0u16; crate::fx::snow_sim::PUFF_MAX * 4];
        for (i, t) in texels.iter().take(active_puffs).enumerate() {
            for c in 0..4 {
                data[i * 4 + c] = half(t[c]);
            }
        }
        self.snow_valid = true;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(&data),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * w), rows_per_image: Some(1) },
            wgpu::Extent3d { width: w, height: 1, depth_or_array_layers: 1 },
        );
    }

    pub fn has_art(&self) -> bool {
        self.art.is_some()
    }

    pub fn set_art(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, id: usize, thumb: &crate::art::Thumb) -> bool {
        if id == self.art_id && self.art.is_some() {
            return false;
        }
        let first = self.art.is_none();
        let same_size = self.art_tex.as_ref().is_some_and(|&(_, w, h)| w == thumb.width && h == thumb.height) && self.art_now.len() == thumb.rgba.len();
        if !first && same_size {
            std::mem::swap(&mut self.art_from, &mut self.art_now);
            self.art_now.clear();
            self.art_now.extend_from_slice(&self.art_from);
            self.art_to.clear();
            self.art_to.extend_from_slice(&thumb.rgba);
            self.art_t = 0.0;
            self.art_last_w = u32::MAX;
        } else {
            let (tex, view) = Self::art_texture(device, queue, thumb.width, thumb.height, &thumb.rgba);
            self.art_tex = Some((tex, thumb.width, thumb.height));
            self.art_now.clear();
            self.art_now.extend_from_slice(&thumb.rgba);
            self.art_t = 1.0;
            self.art_last_w = 256;
            self.art = Some(view);
        }
        self.art_id = id;
        !first
    }

    pub fn step_art(&mut self, queue: &wgpu::Queue, dt: f32, reduced: bool) -> bool {
        const ART_FADE: f32 = 0.8;
        if self.art_t >= 1.0 {
            return false;
        }
        let Some((tex, w, h)) = &self.art_tex else { return false };
        self.art_t = if reduced { 1.0 } else { (self.art_t + dt / ART_FADE).min(1.0) };
        let m = self.art_t * self.art_t * (3.0 - 2.0 * self.art_t);
        let weight = (m * 256.0).round() as u32;
        if weight != self.art_last_w {
            self.art_last_w = weight;
            let inv = 256 - weight;
            for ((now, &from), &to) in self.art_now.iter_mut().zip(&self.art_from).zip(&self.art_to) {
                *now = ((u32::from(from) * inv + u32::from(to) * weight + 128) >> 8) as u8;
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &self.art_now,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(*h) },
                wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 },
            );
        }
        self.art_t < 1.0
    }

    fn art_texture(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32, rgba: &[u8]) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cover"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }
}

fn half(x: f32) -> u16 {
    let b = x.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let e = ((b >> 23) & 0xff) as i32 - 127 + 15;
    if e <= 0 {
        return sign;
    }
    if e >= 31 {
        return sign | 0x7c00;
    }
    sign | ((e as u16) << 10) | (((b & 0x7f_ffff) >> 13) as u16)
}
