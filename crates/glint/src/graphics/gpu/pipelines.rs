use rune::render::CLIP_WGSL;
use rune::wgpu;

use super::{Gpu, HDR};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pipe {
    Morph,
    Bars,
    Wave,
    Mood,
    Ribbon,
    Snow,
    LiquidGlass,
    Blit,
}

impl Pipe {
    pub fn is_instanced(self) -> bool {
        matches!(self, Pipe::Mood | Pipe::LiquidGlass | Pipe::Morph | Pipe::Ribbon)
    }

    fn entry(self) -> &'static str {
        match self {
            Pipe::Morph => "fs_morph",
            Pipe::Bars => "fs_bars",
            Pipe::Wave => "fs_wave_stage",
            Pipe::Mood => "fs_mood",
            Pipe::Ribbon => "fs_ribbon",
            Pipe::Snow => "fs_snow",
            Pipe::LiquidGlass => "fs_liquid_glass",
            Pipe::Blit => "fs_blit",
        }
    }

    fn vertex_entry(self) -> &'static str {
        match self {
            Pipe::Wave => "vs_wave",
            Pipe::Morph => "vs_morph",
            Pipe::Mood | Pipe::LiquidGlass | Pipe::Ribbon => "vs_inst",
            _ => "vs",
        }
    }

    fn module_key(self) -> Pipe {
        self
    }
}

const LAYER: wgpu::TextureFormat = HDR;
const LAYER_PIPES: [Pipe; 6] = [Pipe::Morph, Pipe::Bars, Pipe::Wave, Pipe::Mood, Pipe::Ribbon, Pipe::LiquidGlass];

fn shader_source(pipe: Pipe) -> String {
    const COMMON: &str = include_str!("../../shaders/prelude.wgsl");
    const GFX_HEAD: &str = include_str!("../../shaders/surface_bindings.wgsl");
    const NOISE: &str = include_str!("../../shaders/noise_field.wgsl");
    const SHAPE_HELPERS: &str = include_str!("../../shaders/geometry_sdf.wgsl");
    let body = match pipe {
        Pipe::Morph => include_str!("../../shaders/play_matrix.wgsl"),
        Pipe::Bars => include_str!("../../shaders/seek_waveform.wgsl"),
        Pipe::Wave => include_str!("../../shaders/wave_fluid.wgsl"),
        Pipe::Mood => include_str!("../../shaders/mood_shapes.wgsl"),
        Pipe::Ribbon => include_str!("../../shaders/station_ribbon.wgsl"),
        Pipe::Snow => include_str!("../../shaders/winter_snow.wgsl"),
        Pipe::LiquidGlass => include_str!("../../shaders/liquid_glass_rim.wgsl"),
        Pipe::Blit => include_str!("../../shaders/blit_scaled.wgsl"),
    };
    let mut src = format!("{CLIP_WGSL}\n{COMMON}\n{GFX_HEAD}\n");
    if matches!(pipe, Pipe::Mood) {
        src.push_str(NOISE);
        src.push('\n');
    }
    if matches!(pipe, Pipe::Morph | Pipe::Wave | Pipe::Mood | Pipe::Ribbon | Pipe::LiquidGlass) {
        src.push_str(SHAPE_HELPERS);
        src.push('\n');
    }
    src.push_str(body);
    src
}

fn build_pipe(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    cache: &wgpu::PipelineCache,
    vertex: &str,
    pipe: Pipe,
    target: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(pipe.entry()),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some(vertex), compilation_options: Default::default(), buffers: &[] },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(pipe.entry()),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: target, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: Some(cache),
    })
}

impl Gpu {
    pub fn ensure_pipes(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, wanted: &[Pipe]) {
        self.take_warm();
        let mut missing: Vec<(wgpu::TextureFormat, Pipe)> = Vec::new();
        let mut push_one = |target: wgpu::TextureFormat, pipe: Pipe| {
            let key = (target, pipe);
            if !self.pipes.contains_key(&key) && self.queued.insert(key) {
                missing.push(key);
            }
        };
        for &p in wanted {
            push_one(format, p);
        }
        if missing.is_empty() {
            return;
        }
        self.queue_pairs(device, missing);
    }

    fn queue_pairs(&mut self, device: &wgpu::Device, missing: Vec<(wgpu::TextureFormat, Pipe)>) {
        let mut jobs: Vec<Vec<(wgpu::TextureFormat, Pipe)>> = Vec::with_capacity(missing.len());
        for pair in missing {
            let key = pair.1.module_key();
            if let Some(group) = jobs.iter_mut().find(|g| g[0].1.module_key() == key) {
                group.push(pair);
            } else {
                jobs.push(vec![pair]);
            }
        }
        if crate::app::is_headless() {
            for job in jobs {
                let mut cached_module: Option<(Pipe, wgpu::ShaderModule)> = None;
                for (target, pipe) in job {
                    let mod_key = pipe.module_key();
                    let module = match &cached_module {
                        Some((k, m)) if *k == mod_key => m,
                        _ => {
                            let m = device
                                .create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(pipe.entry()), source: wgpu::ShaderSource::Wgsl(shader_source(pipe).into()) });
                            &cached_module.insert((mod_key, m)).1
                        }
                    };
                    let built = build_pipe(device, module, &self.gfx_layout, &self.pipe_cache, pipe.vertex_entry(), pipe, target);
                    self.pipes.entry((target, pipe)).or_insert(built);
                    self.cache_dirty = true;
                }
            }
            return;
        }
        let max_threads = 2;
        let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get).clamp(1, max_threads).min(jobs.len());
        let mut chunks: Vec<Vec<(wgpu::TextureFormat, Pipe)>> = vec![Vec::new(); threads];
        for (i, job) in jobs.drain(..).enumerate() {
            chunks[i % threads].extend(job);
        }
        for chunk in chunks.into_iter().filter(|c| !c.is_empty()) {
            let (tx, rx) = std::sync::mpsc::channel();
            let (device, gfx_layout, pipe_cache) = (device.clone(), self.gfx_layout.clone(), self.pipe_cache.clone());
            let spawned = std::thread::Builder::new().name("glint-pipelines".into()).spawn(move || {
                let mut cached_module: Option<(Pipe, wgpu::ShaderModule)> = None;
                for (target, pipe) in chunk {
                    let mod_key = pipe.module_key();
                    let module = match &cached_module {
                        Some((k, m)) if *k == mod_key => m,
                        _ => {
                            let m = device
                                .create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(pipe.entry()), source: wgpu::ShaderSource::Wgsl(shader_source(pipe).into()) });
                            &cached_module.insert((mod_key, m)).1
                        }
                    };
                    let t0 = std::time::Instant::now();
                    let built = build_pipe(&device, module, &gfx_layout, &pipe_cache, pipe.vertex_entry(), pipe, target);
                    if std::env::var_os("GLINT_PIPE_TIMES").is_some() {
                        eprintln!("PIPE {:?} {:?} {:.0} ms", pipe, target, t0.elapsed().as_secs_f64() * 1000.0);
                    }
                    if tx.send(((target, pipe), built)).is_err() {
                        return;
                    }
                }
            });
            if spawned.is_ok() {
                self.warm.push(rx);
            }
        }
    }

    pub fn ensure_pipe(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, pipe: Pipe) {
        self.ensure_pipes(device, format, &[pipe]);
    }

    pub fn ready(&self) -> bool {
        self.warm.is_empty()
    }

    pub fn wave_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Wave))
    }

    pub fn bars_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Bars))
    }

    pub fn mood_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Mood))
    }

    pub fn ribbon_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Ribbon))
    }

    pub fn surface_glass_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::LiquidGlass))
    }

    pub fn has_pipe(&mut self, format: wgpu::TextureFormat, pipe: Pipe) -> bool {
        self.take_warm();
        self.pipes.contains_key(&(format, pipe))
    }

    pub fn ensure_layer_pipe(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, pipe: Pipe) -> bool {
        self.take_warm();
        if self.pipes.contains_key(&(format, pipe)) {
            return true;
        }
        if format != LAYER || (!LAYER_PIPES.contains(&pipe) && pipe != Pipe::Snow) {
            return false;
        }
        if self.queued.insert((format, pipe)) {
            self.queue_pairs(device, vec![(format, pipe)]);
        }
        self.pipes.contains_key(&(format, pipe))
    }

    pub(super) fn take_warm(&mut self) {
        let pipes = &mut self.pipes;
        let dirty = &mut self.cache_dirty;
        self.warm.retain(|rx| {
            loop {
                match rx.try_recv() {
                    Ok((k, p)) => {
                        pipes.entry(k).or_insert(p);
                        *dirty = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break true,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break false,
                }
            }
        });
    }
}
