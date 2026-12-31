mod pipelines;
mod resources;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bytemuck::{Pod, Zeroable};
use rune::compose::DeviceKey;
use rune::wgpu;

pub use pipelines::Pipe;

pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const BIND_KEEP: u64 = 8;
const INITIAL_U_SLOTS: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub struct U {
    pub rect: [f32; 4],
    pub bounds: [f32; 4],
    pub clip: [f32; 4],
    pub fade: [u32; 4],
    pub radii: [f32; 4],
    pub region: [f32; 4],
    pub view: [f32; 4],
    pub misc: [f32; 4],
    pub p0: [f32; 4],
    pub p1: [f32; 4],
    pub p2: [f32; 4],
    pub p3: [f32; 4],
    pub tint: [f32; 4],
    pub ink: [f32; 4],
    pub p4: [f32; 4],
}

fn make_ubuf(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, stride: u32, cap: usize) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("glint uniforms"),
        size: (cap as u64) * u64::from(stride),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glint uniforms"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buf, offset: 0, size: wgpu::BufferSize::new(size_of::<U>() as u64) }),
        }],
    });
    (buf, bind)
}

pub struct Gpu {
    pub key: DeviceKey,
    u_layout: wgpu::BindGroupLayout,
    t_layout: wgpu::BindGroupLayout,
    gfx_layout: wgpu::PipelineLayout,
    pipe_cache: wgpu::PipelineCache,
    cache_path: Option<PathBuf>,
    cache_dirty: bool,
    pipes: HashMap<(wgpu::TextureFormat, Pipe), wgpu::RenderPipeline>,
    warm: Vec<std::sync::mpsc::Receiver<((wgpu::TextureFormat, Pipe), wgpu::RenderPipeline)>>,
    queued: HashSet<(wgpu::TextureFormat, Pipe)>,
    sampler: wgpu::Sampler,
    noise_smp: wgpu::Sampler,
    noise_lut: Option<wgpu::TextureView>,
    dummy: wgpu::TextureView,
    wave: Option<(wgpu::Texture, wgpu::TextureView)>,
    snow_tex: Option<(wgpu::Texture, wgpu::TextureView)>,
    snow_valid: bool,
    shadow: Vec<U>,
    shadow_bytes: Vec<u8>,
    ubuf: wgpu::Buffer,
    ubind: wgpu::BindGroup,
    ustride: u32,
    ucap: usize,
    used: usize,
    binds: Vec<(wgpu::TextureView, wgpu::TextureView, wgpu::BindGroup, u64)>,
    frame: u64,
    size: [u32; 2],
    submitted: u64,
    completed: Arc<AtomicU64>,
}

impl Gpu {
    pub fn new(device: &wgpu::Device, key: DeviceKey, cache_path: Option<PathBuf>) -> Gpu {
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let smp = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let align = device.limits().min_uniform_buffer_offset_alignment.max(1);
        let ustride = (size_of::<U>() as u32).div_ceil(align) * align;
        let u_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glint uniforms"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(size_of::<U>() as u64) },
                count: None,
            }],
        });
        let (ubuf, ubind) = make_ubuf(device, &u_layout, ustride, INITIAL_U_SLOTS);
        let t_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("glint textures"), entries: &[tex(0), tex(1), smp(2), tex(3), smp(4)] });
        let gfx_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("glint gfx"), bind_group_layouts: &[Some(&u_layout), Some(&t_layout)], immediate_size: 0 });
        let pipe_cache = match cache_path.as_deref().and_then(|p| std::fs::read(p).ok()) {
            Some(bytes) if !bytes.is_empty() => {
                // SAFETY: bytes were persisted by glint from `PipelineCache::get_data()`;
                // rune-gpu validates backend headers and falls back cleanly on mismatch.
                unsafe { device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor { label: Some("glint-pipes"), data: Some(&bytes), fallback: true }) }
            }
            _ => device.create_empty_pipeline_cache(Some("glint-pipes")),
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glint linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let noise_smp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glint noise repeat"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let dummy = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("glint stand-in"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: HDR,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        Gpu {
            key,
            u_layout,
            t_layout,
            gfx_layout,
            pipe_cache,
            cache_path,
            cache_dirty: false,
            pipes: HashMap::new(),
            warm: Vec::new(),
            queued: HashSet::new(),
            sampler,
            noise_smp,
            noise_lut: None,
            dummy,
            wave: None,
            snow_tex: None,
            snow_valid: false,
            shadow: Vec::new(),
            shadow_bytes: Vec::new(),
            ubuf,
            ubind,
            ustride,
            ucap: INITIAL_U_SLOTS,
            used: 0,
            binds: Vec::new(),
            frame: 0,
            size: [0, 0],
            submitted: 0,
            completed: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn flush_pipe_cache(&mut self) {
        if !self.cache_dirty || !self.warm.is_empty() {
            return;
        }
        self.cache_dirty = false;
        let Some(path) = self.cache_path.clone() else { return };
        let Some(data) = self.pipe_cache.get_data() else { return };
        if data.is_empty() {
            return;
        }
        let _ = std::thread::Builder::new().name("glint-pipe-cache".into()).spawn(move || {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, &data).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        });
    }

    pub fn begin(&mut self) {
        self.frame += 1;
        self.used = 0;
    }

    pub fn finish(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) {
        let frame = self.frame;
        let same_size = self.size == size;
        let keep = if same_size { BIND_KEEP } else { 1 };
        self.size = size;
        self.binds.retain(|(_, _, _, used)| frame.saturating_sub(*used) < keep);
        self.submitted += 1;
        let done = self.completed.clone();
        queue.on_submitted_work_done(move || {
            done.fetch_add(1, Ordering::Release);
        });
        let limit = 2;
        if self.submitted.saturating_sub(self.completed.load(Ordering::Acquire)) > limit {
            let _ = device.poll(wgpu::PollType::Poll);
            for _ in 0..20 {
                if self.submitted.saturating_sub(self.completed.load(Ordering::Acquire)) <= limit {
                    break;
                }
                let wait = wgpu::PollType::Wait { submission_index: None, timeout: Some(std::time::Duration::from_millis(50)) };
                match device.poll(wait) {
                    Ok(_) | Err(wgpu::PollError::Timeout) => {}
                    Err(_) => break,
                }
            }
        }
    }

    pub fn stats(&self) -> (u32, u64, u32) {
        (0, 0, self.used as u32)
    }

    pub fn used(&self) -> usize {
        self.used
    }

    pub fn ensure_uniform_capacity(&mut self, device: &wgpu::Device, need: usize) {
        if need <= self.ucap {
            return;
        }
        let mut cap = self.ucap.max(INITIAL_U_SLOTS);
        while cap < need {
            cap *= 2;
        }
        let (buf, bind) = make_ubuf(device, &self.u_layout, self.ustride, cap);
        self.ubuf = buf;
        self.ubind = bind;
        self.ucap = cap;
    }

    pub fn uniform_upload(&self) -> Option<(&wgpu::Buffer, &[u8])> {
        let len = self.used * self.ustride as usize;
        (len > 0).then_some((&self.ubuf, &self.shadow_bytes[..len]))
    }

    fn upload_dynamic(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, v: &U) -> usize {
        let old_cap = self.ucap;
        let slot = self.stage(device, v);
        if self.ucap != old_cap {
            queue.write_buffer(&self.ubuf, 0, &self.shadow_bytes[..self.used * self.ustride as usize]);
        } else {
            queue.write_buffer(&self.ubuf, slot as u64 * u64::from(self.ustride), bytemuck::bytes_of(v));
        }
        slot
    }

    pub fn upload_in_layer(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, u: usize, origin: [f32; 2], size: [u32; 2]) -> usize {
        let mut v = self.shadow.get(u).copied().unwrap_or_default();
        v.rect[0] -= origin[0];
        v.rect[1] -= origin[1];
        v.bounds = [v.bounds[0] - origin[0], v.bounds[1] - origin[1], v.bounds[2] - origin[0], v.bounds[3] - origin[1]];
        v.misc[0] = origin[0];
        v.misc[1] = origin[1];
        v.view[0] = size[0] as f32;
        v.view[1] = size[1] as f32;
        self.upload_dynamic(device, queue, &v)
    }

    pub fn stage(&mut self, device: &wgpu::Device, u: &U) -> usize {
        let slot = self.used;
        if self.shadow.len() <= slot {
            self.shadow.resize(slot + 1, U::default());
        }
        self.shadow[slot] = *u;
        let stride = self.ustride as usize;
        let end = (slot + 1) * stride;
        if self.shadow_bytes.len() < end {
            self.shadow_bytes.resize(end, 0);
        }
        let src = bytemuck::bytes_of(u);
        self.shadow_bytes[slot * stride..slot * stride + src.len()].copy_from_slice(src);
        self.ensure_uniform_capacity(device, slot + 1);
        self.used += 1;
        slot
    }

    pub fn draw(&mut self, device: &wgpu::Device, pass: &mut wgpu::RenderPass<'_>, format: wgpu::TextureFormat, pipe: Pipe, u: usize) {
        let Some(pipeline) = self.pipes.get(&(format, pipe)) else { return };
        let (bd, pyr): (&wgpu::TextureView, &wgpu::TextureView) = match pipe {
            Pipe::Bars => (&self.dummy, self.wave.as_ref().map_or(&self.dummy, |h| &h.1)),
            Pipe::Snow => (&self.dummy, self.snow_tex.as_ref().map_or(&self.dummy, |h| &h.1)),
            Pipe::Wave | Pipe::Morph | Pipe::Mood | Pipe::Ribbon => (&self.dummy, &self.dummy),
        };
        let bind_idx = if let Some(idx) = self.binds.iter().position(|(a, c, _, _)| a == bd && c == pyr) {
            self.binds[idx].3 = self.frame;
            idx
        } else {
            let view = |binding, v| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) };
            let lut = self.noise_lut.as_ref().unwrap_or(&self.dummy);
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glint textures"),
                layout: &self.t_layout,
                entries: &[
                    view(0, bd),
                    view(1, pyr),
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                    view(3, lut),
                    wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.noise_smp) },
                ],
            });
            self.binds.push((bd.clone(), pyr.clone(), group, self.frame));
            self.binds.len() - 1
        };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.ubind, &[u as u32 * self.ustride]);
        pass.set_bind_group(1, &self.binds[bind_idx].2, &[]);
        pass.draw(0..4, 0..1);
    }
}
