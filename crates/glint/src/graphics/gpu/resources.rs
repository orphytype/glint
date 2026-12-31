use rune::wgpu;

use super::{Gpu, HDR};

impl Gpu {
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
