use rune::wgpu;

use super::{Gpu, HDR};

const NOISE_LUT_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/noise_lut.bin"));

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
        let n_now = now.len().min(crate::fx::WAVE_N);
        let n_from = from.len().min(crate::fx::WAVE_N);
        crate::fx::zerolang_kernels::pack_f32_to_f16(&now[..n_now], &mut data[..n_now]);
        crate::fx::zerolang_kernels::pack_f32_to_f16(&from[..n_from], &mut data[crate::fx::WAVE_N..crate::fx::WAVE_N + n_from]);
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
            NOISE_LUT_BYTES,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * N), rows_per_image: Some(N) },
            wgpu::Extent3d { width: N, height: N, depth_or_array_layers: 1 },
        );
        self.noise_lut = Some(tex.create_view(&wgpu::TextureViewDescriptor::default()));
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
        let flat: &[f32] = bytemuck::cast_slice(&texels[..active_puffs.min(texels.len())]);
        crate::fx::zerolang_kernels::pack_f32_to_f16(flat, &mut data[..flat.len()]);
        self.snow_valid = true;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(&data),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * w), rows_per_image: Some(1) },
            wgpu::Extent3d { width: w, height: 1, depth_or_array_layers: 1 },
        );
    }
}
