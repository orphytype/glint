mod pipelines;
mod resources;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bytemuck::{Pod, Zeroable};
use rune::compose::DeviceKey;
use rune::wgpu;

pub use pipelines::Pipe;
pub use resources::Region;

pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub const PYR_FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

const BIND_KEEP: u64 = 8;
const MAX_SHARED_PYRS: usize = 16;
const SHARED_PYR_KEEP: u64 = 32;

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

#[derive(Default, Clone, Copy)]
pub struct Binds<'a> {
    pub bd: Option<&'a wgpu::TextureView>,
    pub pyr: Option<[u32; 2]>,
    pub tag: u8,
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

#[derive(Clone, Copy)]
pub(crate) struct SharedPyr {
    pub dims: [u32; 2],
    pub rect: [f32; 4],
    pub tag: u8,
    pub base_div: u32,
    pub used: u64,
}

pub struct Gpu {
    pub key: DeviceKey,
    u_layout: wgpu::BindGroupLayout,
    t_layout: wgpu::BindGroupLayout,
    down_bgl: wgpu::BindGroupLayout,
    gfx_layout: wgpu::PipelineLayout,
    down_layout: wgpu::PipelineLayout,
    pipes: HashMap<(wgpu::TextureFormat, Pipe), wgpu::RenderPipeline>,
    warm: Vec<std::sync::mpsc::Receiver<((wgpu::TextureFormat, Pipe), wgpu::RenderPipeline)>>,
    queued: HashSet<(wgpu::TextureFormat, Pipe)>,
    sampler: wgpu::Sampler,
    noise_smp: wgpu::Sampler,
    noise_lut: Option<wgpu::TextureView>,
    dummy: wgpu::TextureView,
    art: Option<wgpu::TextureView>,
    art_tex: Option<(wgpu::Texture, u32, u32)>,
    art_now: Vec<u8>,
    art_from: Vec<u8>,
    art_to: Vec<u8>,
    art_t: f32,
    art_last_w: u32,
    wave: Option<(wgpu::Texture, wgpu::TextureView)>,
    snow_tex: Option<(wgpu::Texture, wgpu::TextureView)>,
    snow_valid: bool,
    shadow: Vec<U>,
    shadow_bytes: Vec<u8>,
    art_id: usize,
    ubuf: wgpu::Buffer,
    ubind: wgpu::BindGroup,
    ustride: u32,
    ucap: usize,
    used: usize,
    binds: Vec<(wgpu::TextureView, wgpu::TextureView, wgpu::BindGroup, u64)>,
    first_binds: Vec<(wgpu::TextureView, wgpu::BindGroup, u64)>,
    pyrs: HashMap<(u32, u32, u8), resources::Pyr>,
    shared_pyrs: Vec<SharedPyr>,
    frame: u64,
    size: [u32; 2],
    submitted: u64,
    completed: Arc<AtomicU64>,
}

impl Gpu {
    pub fn new(device: &wgpu::Device, key: DeviceKey) -> Gpu {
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
        let down_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("glint pyramid"), entries: &[tex(0), smp(1)] });
        let gfx_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("glint gfx"), bind_group_layouts: &[Some(&u_layout), Some(&t_layout)], immediate_size: 0 });
        let down_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glint down"),
            bind_group_layouts: &[Some(&u_layout), Some(&down_bgl)],
            immediate_size: 0,
        });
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
            down_bgl,
            gfx_layout,
            down_layout,
            pipes: HashMap::new(),
            warm: Vec::new(),
            queued: HashSet::new(),
            sampler,
            noise_smp,
            noise_lut: None,
            dummy,
            art: None,
            art_tex: None,
            art_now: Vec::new(),
            art_from: Vec::new(),
            art_to: Vec::new(),
            art_t: 1.0,
            art_last_w: u32::MAX,
            wave: None,
            snow_tex: None,
            snow_valid: false,
            shadow: Vec::new(),
            shadow_bytes: Vec::new(),
            art_id: 0,
            ubuf,
            ubind,
            ustride,
            ucap: INITIAL_U_SLOTS,
            used: 0,
            binds: Vec::new(),
            first_binds: Vec::new(),
            pyrs: HashMap::new(),
            shared_pyrs: Vec::new(),
            frame: 0,
            size: [0, 0],
            submitted: 0,
            completed: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn begin(&mut self) {
        self.frame += 1;
        self.used = 0;
    }

    pub fn frame_id(&self) -> u64 {
        self.frame
    }

    pub fn record_shared_pyr(&mut self, dims: [u32; 2], rect: [f32; 4], tag: u8, base_div: u32) {
        let sp = SharedPyr { dims, rect, tag, base_div, used: self.frame };
        if let Some(existing) = self.shared_pyrs.iter_mut().find(|e| e.tag == tag) {
            *existing = sp;
            return;
        }
        if self.shared_pyrs.len() >= MAX_SHARED_PYRS
            && let Some((oldest_idx, _)) = self.shared_pyrs.iter().enumerate().min_by_key(|(_, e)| e.used)
        {
            self.shared_pyrs.swap_remove(oldest_idx);
        }
        self.shared_pyrs.push(sp);
    }

    pub fn finish(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) {
        let frame = self.frame;
        let same_size = self.size == size;
        let keep = if same_size { BIND_KEEP } else { 1 };
        self.size = size;
        if !same_size {
            self.shared_pyrs.clear();
        } else {
            self.shared_pyrs.retain(|sp| frame.saturating_sub(sp.used) < SHARED_PYR_KEEP);
        }
        let shared = &self.shared_pyrs;
        self.pyrs.retain(|k, p| frame.saturating_sub(p.used) < keep || shared.iter().any(|sp| (sp.dims[0], sp.dims[1], sp.tag) == *k));
        let pyrs = &self.pyrs;
        self.shared_pyrs.retain(|sp| pyrs.contains_key(&(sp.dims[0], sp.dims[1], sp.tag)));
        self.binds.retain(|(_, _, _, used)| frame.saturating_sub(*used) < keep);
        self.first_binds.retain(|(_, _, used)| frame.saturating_sub(*used) < keep);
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
        let mut pyr_bytes = 0u64;
        for (&(w, h, _), p) in &self.pyrs {
            for m in 0..p.mips.len() as u32 {
                let mw = u64::from((w >> m).max(1));
                let mh = u64::from((h >> m).max(1));
                pyr_bytes = pyr_bytes.saturating_add(mw * mh * 4);
            }
        }
        (self.pyrs.len() as u32, pyr_bytes, self.used as u32)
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

    pub fn has_pyr(&self, dims: [u32; 2], tag: u8) -> bool {
        self.pyrs.contains_key(&(dims[0], dims[1], tag))
    }

    pub fn has_pyr_rect(&self, dims: [u32; 2], tag: u8, rect: [f32; 4]) -> bool {
        self.pyrs.get(&(dims[0], dims[1], tag)).is_some_and(|p| p.rect == rect)
    }

    pub fn pyr_covering(&self, want: [f32; 4]) -> Option<SharedPyr> {
        let mut best: Option<(SharedPyr, f32)> = None;
        for &sp in &self.shared_pyrs {
            if sp.rect[0] <= want[0] + 2.0
                && sp.rect[1] <= want[1] + 2.0
                && sp.rect[2] >= want[2] - 2.0
                && sp.rect[3] >= want[3] - 2.0
                && self.pyrs.contains_key(&(sp.dims[0], sp.dims[1], sp.tag))
            {
                let area = ((sp.rect[2] - sp.rect[0]).max(1.0)) * ((sp.rect[3] - sp.rect[1]).max(1.0));
                let replace = match best {
                    None => true,
                    Some((prev, prev_area)) => sp.used > prev.used + 1 || (sp.used + 1 >= prev.used && area < prev_area),
                };
                if replace {
                    best = Some((sp, area));
                }
            }
        }
        best.map(|(sp, _)| sp)
    }

    pub fn rect_of(&self, slot: usize) -> [f32; 4] {
        let r = self.shadow.get(slot).map_or([0.0; 4], |u| u.rect);
        [r[0], r[1], r[0] + r[2], r[1] + r[3]]
    }

    pub fn pyr_levels(&self, dims: [u32; 2], tag: u8) -> Option<u32> {
        self.pyrs.get(&(dims[0], dims[1], tag)).map(|p| p.mips.len() as u32)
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

    pub fn upload_down_in_layer(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, region: &Region, bounds: [f32; 4]) -> usize {
        let v = U { bounds, region: region.rect, p3: [0.0, 0.0, 0.0, region.base_div as f32], ..U::default() };
        self.upload_dynamic(device, queue, &v)
    }

    pub fn upload_with_region(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, u: usize, sp: SharedPyr, levels: u32, has_bd: bool) -> usize {
        let mut v = self.shadow.get(u).copied().unwrap_or_default();
        v.region = sp.rect;
        v.p3[0] = levels as f32;
        v.p3[3] = sp.base_div as f32;
        if !has_bd && v.p0[3] >= 0.0 {
            v.p0[3] = v.p0[3].max(0.85 * sp.base_div.max(2) as f32);
        }
        self.upload_dynamic(device, queue, &v)
    }

    pub fn upload_without_backdrop(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, u: usize) -> usize {
        let mut v = self.shadow.get(u).copied().unwrap_or_default();
        v.p0[0] = 0.0;
        v.p0[3] = -1.0;
        self.upload_dynamic(device, queue, &v)
    }

    #[expect(clippy::too_many_arguments, reason = "GPU upload passes device/queue + layer rect geometry")]
    pub fn upload_in_layer(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        u: usize,
        origin: [f32; 2],
        size: [u32; 2],
        pipe: Pipe,
        is_frosted: bool,
        layer_region: Option<([f32; 4], u32, u32)>,
    ) -> usize {
        let mut v = self.shadow.get(u).copied().unwrap_or_default();
        v.rect[0] -= origin[0];
        v.rect[1] -= origin[1];
        v.bounds = [v.bounds[0] - origin[0], v.bounds[1] - origin[1], v.bounds[2] - origin[0], v.bounds[3] - origin[1]];
        v.misc[0] = origin[0];
        v.misc[1] = origin[1];
        v.view[0] = size[0] as f32;
        v.view[1] = size[1] as f32;
        if is_frosted {
            if let Some((reg, levels, base_div)) = layer_region {
                v.region = reg;
                v.p3[0] = levels as f32;
                v.p3[3] = base_div as f32;
                let min_sigma = 0.85 * base_div.max(2) as f32;
                if v.p0[3] <= 0.0 {
                    v.p0[3] = (24.0 * v.misc[3].max(1.0)).max(min_sigma);
                } else {
                    v.p0[3] = v.p0[3].max(min_sigma);
                }
            } else {
                v.p0[0] = 0.0;
                v.p0[3] = -1.0;
            }
        }
        if pipe == Pipe::Glass && v.p4[2] > 0.5 {
            v.p4[0] -= origin[0];
            v.p4[1] -= origin[1];
        }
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

    pub fn patch_region(&mut self, slot: usize, rect: [f32; 4], levels: u32, base_div: u32) {
        if let Some(u) = self.shadow.get_mut(slot) {
            u.region = rect;
            u.p3[0] = levels as f32;
            u.p3[3] = base_div as f32;
            let stride = self.ustride as usize;
            let off = slot * stride;
            if off + size_of::<U>() <= self.shadow_bytes.len() {
                self.shadow_bytes[off..off + size_of::<U>()].copy_from_slice(bytemuck::bytes_of(u));
            }
        }
    }

    pub fn disable_backdrop(&mut self, slot: usize) {
        if let Some(u) = self.shadow.get_mut(slot) {
            u.p0[0] = 0.0;
            u.p0[3] = -1.0;
            let stride = self.ustride as usize;
            let off = slot * stride;
            if off + size_of::<U>() <= self.shadow_bytes.len() {
                self.shadow_bytes[off..off + size_of::<U>()].copy_from_slice(bytemuck::bytes_of(u));
            }
        }
    }

    pub fn draw(&mut self, device: &wgpu::Device, pass: &mut wgpu::RenderPass<'_>, format: wgpu::TextureFormat, pipe: Pipe, u: usize, b: Binds<'_>) {
        let Some(pipeline) = self.pipes.get(&(format, pipe)) else { return };
        let (bd, pyr): (&wgpu::TextureView, &wgpu::TextureView) = match pipe {
            Pipe::Stage => (self.art.as_ref().unwrap_or(&self.dummy), &self.dummy),
            Pipe::Bars => (&self.dummy, self.wave.as_ref().map_or(&self.dummy, |h| &h.1)),
            Pipe::Snow => (&self.dummy, self.snow_tex.as_ref().map_or(&self.dummy, |h| &h.1)),
            Pipe::Glass | Pipe::SurfaceGlass | Pipe::Veil => {
                let level = b.pyr.and_then(|d| self.pyrs.get(&(d[0], d[1], b.tag))).map_or(&self.dummy, |p| &p.full);
                (b.bd.unwrap_or(&self.dummy), level)
            }
            Pipe::Wave | Pipe::Field | Pipe::Morph | Pipe::Mood | Pipe::Ribbon | Pipe::Butterfly | Pipe::Ripple | Pipe::Down0 | Pipe::Down => (&self.dummy, &self.dummy),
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
