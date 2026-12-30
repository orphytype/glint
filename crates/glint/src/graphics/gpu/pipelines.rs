use rune::render::CLIP_WGSL;
use rune::wgpu;

use super::{Gpu, HDR, PYR_FMT};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pipe {
    Field,
    Glass,
    SurfaceGlass,
    Veil,
    Morph,
    Bars,
    Stage,
    Wave,
    Mood,
    Ribbon,
    Butterfly,
    Ripple,
    Snow,
    Down0,
    Down,
}

impl Pipe {
    fn entry(self) -> &'static str {
        match self {
            Pipe::Field => "fs_field",
            Pipe::Glass => "fs_glass",
            Pipe::SurfaceGlass => "fs_surface_glass",
            Pipe::Veil => "fs_veil",
            Pipe::Morph => "fs_morph",
            Pipe::Bars => "fs_bars",
            Pipe::Wave => "fs_wave_stage",
            Pipe::Mood => "fs_mood",
            Pipe::Ribbon => "fs_ribbon",
            Pipe::Butterfly => "fs_butterfly",
            Pipe::Ripple => "fs_ripple",
            Pipe::Snow => "fs_snow",
            Pipe::Stage => "fs_stage",
            Pipe::Down0 => "fs_down0",
            Pipe::Down => "fs_down",
        }
    }

    fn is_down(self) -> bool {
        matches!(self, Pipe::Down0 | Pipe::Down)
    }

    fn module_key(self) -> Pipe {
        self
    }

    fn opaque(self) -> bool {
        matches!(self, Pipe::Down0 | Pipe::Down)
    }
}

const LAYER: wgpu::TextureFormat = HDR;
const LAYER_PIPES: [Pipe; 12] =
    [Pipe::Field, Pipe::Glass, Pipe::SurfaceGlass, Pipe::Morph, Pipe::Bars, Pipe::Wave, Pipe::Mood, Pipe::Ribbon, Pipe::Butterfly, Pipe::Stage, Pipe::Ripple, Pipe::Snow];

fn shader_source(pipe: Pipe) -> String {
    const COMMON: &str = include_str!("../../shaders/prelude.wgsl");
    const GFX_HEAD: &str = include_str!("../../shaders/surface_bindings.wgsl");
    const BLUR: &str = include_str!("../../shaders/blur_sampling.wgsl");
    const NOISE: &str = include_str!("../../shaders/noise_field.wgsl");
    const SHAPE_HELPERS: &str = include_str!("../../shaders/geometry_sdf.wgsl");
    if pipe == Pipe::Down0 {
        return include_str!("../../shaders/pyramid_first.wgsl").to_owned();
    }
    if pipe == Pipe::Down {
        return include_str!("../../shaders/pyramid_step.wgsl").to_owned();
    }
    let body = match pipe {
        Pipe::Field => include_str!("../../shaders/ambient_field.wgsl"),
        Pipe::Glass => include_str!("../../shaders/liquid_glass.wgsl"),
        Pipe::SurfaceGlass => include_str!("../../shaders/surface_glass.wgsl"),
        Pipe::Veil => include_str!("../../shaders/edge_veil.wgsl"),
        Pipe::Morph => include_str!("../../shaders/play_matrix.wgsl"),
        Pipe::Bars => include_str!("../../shaders/seek_waveform.wgsl"),
        Pipe::Wave => include_str!("../../shaders/wave_fluid.wgsl"),
        Pipe::Mood => include_str!("../../shaders/mood_shapes.wgsl"),
        Pipe::Ribbon => include_str!("../../shaders/station_ribbon.wgsl"),
        Pipe::Butterfly => include_str!("../../shaders/butterfly_wing.wgsl"),
        Pipe::Ripple => include_str!("../../shaders/press_ripple.wgsl"),
        Pipe::Snow => include_str!("../../shaders/winter_snow.wgsl"),
        Pipe::Stage => include_str!("../../shaders/player_stage.wgsl"),
        Pipe::Down0 | Pipe::Down => unreachable!(),
    };
    let mut src = format!("{CLIP_WGSL}\n{COMMON}\n{GFX_HEAD}\n");
    if matches!(pipe, Pipe::Glass | Pipe::SurfaceGlass | Pipe::Veil) {
        src.push_str(BLUR);
        src.push('\n');
    }
    if matches!(pipe, Pipe::Mood | Pipe::Butterfly) {
        src.push_str(NOISE);
        src.push('\n');
    }
    if matches!(pipe, Pipe::Glass | Pipe::SurfaceGlass | Pipe::Morph | Pipe::Wave | Pipe::Mood | Pipe::Ribbon | Pipe::Butterfly) {
        src.push_str(SHAPE_HELPERS);
        src.push('\n');
    }
    src.push_str(body);
    src
}

fn build_pipe(device: &wgpu::Device, module: &wgpu::ShaderModule, layout: &wgpu::PipelineLayout, vertex: &str, pipe: Pipe, target: wgpu::TextureFormat) -> wgpu::RenderPipeline {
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
            targets: &[Some(wgpu::ColorTargetState {
                format: target,
                blend: if pipe.opaque() { None } else { Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING) },
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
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
        let mut need_down = false;
        for &p in wanted {
            if matches!(p, Pipe::Glass | Pipe::SurfaceGlass | Pipe::Veil) {
                need_down = true;
            }
            let target = if p.is_down() { PYR_FMT } else { format };
            push_one(target, p);
            if target != LAYER && matches!(p, Pipe::Glass | Pipe::SurfaceGlass | Pipe::Morph | Pipe::Bars | Pipe::Ribbon) {
                push_one(LAYER, p);
            }
        }
        if need_down {
            push_one(PYR_FMT, Pipe::Down0);
            push_one(PYR_FMT, Pipe::Down);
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
                            let label = match pipe {
                                Pipe::Down0 => "glint down0",
                                Pipe::Down => "glint down",
                                _ => pipe.entry(),
                            };
                            let m = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(shader_source(pipe).into()) });
                            &cached_module.insert((mod_key, m)).1
                        }
                    };
                    let (layout, vertex) = match pipe {
                        Pipe::Down0 | Pipe::Down => (&self.down_layout, "vs_full"),
                        Pipe::Wave => (&self.gfx_layout, "vs_wave"),
                        _ => (&self.gfx_layout, "vs"),
                    };
                    let built = build_pipe(device, module, layout, vertex, pipe, target);
                    self.pipes.entry((target, pipe)).or_insert(built);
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
            let (device, gfx_layout, down_layout) = (device.clone(), self.gfx_layout.clone(), self.down_layout.clone());
            let spawned = std::thread::Builder::new().name("glint-pipelines".into()).spawn(move || {
                let mut cached_module: Option<(Pipe, wgpu::ShaderModule)> = None;
                for (target, pipe) in chunk {
                    let mod_key = pipe.module_key();
                    let module = match &cached_module {
                        Some((k, m)) if *k == mod_key => m,
                        _ => {
                            let label = match pipe {
                                Pipe::Down0 => "glint down0",
                                Pipe::Down => "glint down",
                                _ => pipe.entry(),
                            };
                            let m = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(shader_source(pipe).into()) });
                            &cached_module.insert((mod_key, m)).1
                        }
                    };
                    let (layout, vertex) = match pipe {
                        Pipe::Down0 | Pipe::Down => (&down_layout, "vs_full"),
                        Pipe::Wave => (&gfx_layout, "vs_wave"),
                        _ => (&gfx_layout, "vs"),
                    };
                    let t0 = std::time::Instant::now();
                    let built = build_pipe(&device, module, layout, vertex, pipe, target);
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

    pub fn ensure_glass(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        self.ensure_pipes(device, format, &[Pipe::Glass, Pipe::SurfaceGlass]);
    }

    pub fn ready(&self) -> bool {
        self.warm.is_empty()
    }

    pub fn glass_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Glass)) && self.pipes.contains_key(&(PYR_FMT, Pipe::Down0)) && self.pipes.contains_key(&(PYR_FMT, Pipe::Down))
    }

    pub fn surface_glass_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::SurfaceGlass)) && self.pipes.contains_key(&(PYR_FMT, Pipe::Down0)) && self.pipes.contains_key(&(PYR_FMT, Pipe::Down))
    }

    pub fn wave_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Wave))
    }

    pub fn stage_ready(&self, format: wgpu::TextureFormat) -> bool {
        self.pipes.contains_key(&(format, Pipe::Stage))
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

    pub fn has_pipe(&mut self, format: wgpu::TextureFormat, pipe: Pipe) -> bool {
        self.take_warm();
        self.pipes.contains_key(&(format, pipe))
    }

    pub fn ensure_layer_pipe(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, pipe: Pipe) -> bool {
        self.take_warm();
        if self.pipes.contains_key(&(format, pipe)) {
            return true;
        }
        if format != LAYER || !LAYER_PIPES.contains(&pipe) {
            return false;
        }
        if self.queued.insert((format, pipe)) {
            self.queue_pairs(device, vec![(format, pipe)]);
        }
        self.pipes.contains_key(&(format, pipe))
    }

    pub(super) fn take_warm(&mut self) {
        let pipes = &mut self.pipes;
        self.warm.retain(|rx| {
            loop {
                match rx.try_recv() {
                    Ok((k, p)) => {
                        pipes.entry(k).or_insert(p);
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break true,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break false,
                }
            }
        });
    }
}
