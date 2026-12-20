//! Draws frames.

use std::borrow::Cow;
use std::collections::HashMap;

use alovira_core::backdrop::Measurement;
use alovira_core::context::{Command, FrameOutput, Viewport};
use alovira_core::text::TextEngine;
use alovira_core::{Id, ImageId};
use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use crate::atlas::Atlas;
use crate::encode::{Encoded, GpuFrame, Source, Surroundings};
use crate::plan::{Area, Capture, Plan, Planner, TILE};
use crate::readback::Readback;

/// Format of the scene: one with fine steps of color, and one that also has them for opacity.
const fn scene_format(see_through: bool) -> wgpu::TextureFormat {
    if see_through { wgpu::TextureFormat::Rgba16Float } else { wgpu::TextureFormat::Rgb10a2Unorm }
}

/// Sizes of the blurred backdrop, from the full size down to 1/32.
const LEVELS: u32 = 6;
/// Frames after which the memory of a backdrop that nobody needs is freed.
const KEPT: u32 = 600;
const MOST_MEASURED: usize = 512;

/// How much work glass may be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    /// Full quality, with less as long as the GPU cannot keep up.
    #[default]
    Auto,
    /// Everything.
    Full,
    /// Glass without shadows.
    Reduced,
    /// Also without color fringes and soft light.
    Low,
}

/// What a frame took.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    /// Times the window was drawn over, one more than the deepest stack of glass.
    pub passes: u32,
    /// Shapes, letters and images.
    pub shapes: u32,
    /// Pieces of glass.
    pub glass: u32,
    /// Pixels that were drawn again.
    pub redrawn: u64,
    /// Pixels that were copied for glass to look at.
    pub captured: u64,
    /// Steps of quality that were left out, 0 to 2.
    pub thrift: u32,
    /// Milliseconds the GPU needed for a recent frame, if it can tell.
    pub gpu_ms: Option<f32>,
}

struct Picture {
    binding: wgpu::BindGroup,
    /// The pixels, unless they belong to the program around.
    texture: Option<wgpu::Texture>,
    /// Never the same for two contents.
    version: u64,
}

struct Backdrop {
    /// The whole backdrop, for glass.
    binding: wgpu::BindGroup,
    view: wgpu::TextureView,
    texture: wgpu::Texture,
    /// The first level it has: 0, or 1 when nobody looks at it in its full size. That takes a
    /// quarter of the memory.
    first: u32,
    /// Frames since it was used, and since its full size was.
    idle: (u32, u32),
    /// One view of each level to draw into, and one to read from.
    targets: Vec<wgpu::TextureView>,
    sources: Vec<wgpu::BindGroup>,
}

struct Scene {
    window: (u32, u32),
    /// Multiples of the tile size, so every level has whole pixels.
    size: (u32, u32),
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    binding: wgpu::BindGroup,
    backdrops: Vec<Option<Backdrop>>,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct GpuJob {
    area: [f32; 4],
    scene: [f32; 2],
    window: [f32; 2],
    level: f32,
    slot: u32,
    spare: [u32; 2],
}

struct Storage {
    label: &'static str,
    buffer: wgpu::Buffer,
}

impl Storage {
    fn new(device: &wgpu::Device, label: &'static str, size: u64) -> Self {
        Self { label, buffer: Self::buffer(device, label, size) }
    }

    fn buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Writes the data and returns whether the buffer had to be replaced by a larger one.
    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8]) -> bool {
        let grows = data.len() as u64 > self.buffer.size();
        if grows {
            let size = (data.len() as u64).next_power_of_two();
            self.buffer = Self::buffer(device, self.label, size);
        }
        if !data.is_empty() {
            queue.write_buffer(&self.buffer, 0, data);
        }
        grows
    }
}

struct Pipelines {
    shape: wgpu::RenderPipeline,
    glass: wgpu::RenderPipeline,
    coated: wgpu::RenderPipeline,
    solid: wgpu::RenderPipeline,
    halve: wgpu::RenderPipeline,
    wipe: wgpu::RenderPipeline,
    present: wgpu::RenderPipeline,
    measure: wgpu::ComputePipeline,
}

struct Timer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    results: Readback<u64>,
    /// Nanoseconds per tick.
    period: f32,
}

/// Lowers the quality while the GPU is too slow, and raises it again.
#[derive(Default)]
struct Governor {
    thrift: u32,
    slow: u32,
    fast: u32,
}

impl Governor {
    const TOO_SLOW: f32 = 14.0;

    fn observe(&mut self, ms: f32) {
        if ms > Self::TOO_SLOW {
            (self.slow, self.fast) = (self.slow + 1, 0);
        } else if ms < Self::TOO_SLOW / 1.8 {
            (self.slow, self.fast) = (0, self.fast + 1);
        } else {
            (self.slow, self.fast) = (0, 0);
        }
        if self.slow >= 3 && self.thrift < 2 {
            *self = Self { thrift: self.thrift + 1, ..Self::default() };
        } else if self.fast >= 120 && self.thrift > 0 {
            *self = Self { thrift: self.thrift - 1, ..Self::default() };
        }
    }
}

/// Draws the output of a [`Context`](alovira_core::Context).
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Pipelines,
    shape_layout: wgpu::BindGroupLayout,
    glass_layout: wgpu::BindGroupLayout,
    picture_layout: wgpu::BindGroupLayout,
    measure_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    frame: wgpu::Buffer,
    shapes: Storage,
    glasses: Storage,
    outlines: Storage,
    masks: Storage,
    shape_binding: Option<wgpu::BindGroup>,
    glass_binding: Option<wgpu::BindGroup>,
    letters: Atlas,
    colored: Atlas,
    pictures: HashMap<u64, Picture>,
    image_version: u64,
    scene: Option<Scene>,
    planner: Planner,
    encoded: Encoded,
    measured: wgpu::Buffer,
    measurements: Readback<Vec<Id>>,
    timer: Option<Timer>,
    governor: Governor,
    /// What [`Renderer::prepare`] found and nobody has drawn yet.
    ready: Option<(Plan, u32)>,
    last_clear: Option<([f32; 4], u32)>,
    last_scale: f32,
    gpu_ms: Option<f32>,
    /// How much work glass may be.
    pub quality: Quality,
    /// Draws the whole window in every frame, to look for errors.
    pub full_redraw: bool,
    see_through: bool,
}

impl Renderer {
    /// A renderer for targets of this format. It should not be an sRGB format, because colors
    /// are mixed as they are, the way window systems do it.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, target: wgpu::TextureFormat) -> Self {
        Self::with_opacity(device, queue, target, false)
    }

    /// Like [`Renderer::new`], for targets that show what lies below them where nothing is
    /// drawn. The colors in the target are multiplied with their opacity.
    pub fn see_through(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: wgpu::TextureFormat,
    ) -> Self {
        Self::with_opacity(device, queue, target, true)
    }

    fn with_opacity(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: wgpu::TextureFormat,
        see_through: bool,
    ) -> Self {
        let (device, queue) = (device.clone(), queue.clone());
        let shape_layout = layout(
            &device,
            "alovira shapes",
            &[uniform(0), sampler_entry(1), storage(2), storage(3), texture(4), texture(5)],
        );
        let glass_layout = layout(
            &device,
            "alovira glass",
            &[uniform(0), sampler_entry(1), storage(2), storage(3), storage(4)],
        );
        let picture_layout = layout(&device, "alovira picture", &[texture(0)]);
        let results = wgpu::BindGroupLayoutEntry {
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            ..storage(3)
        };
        let measure_layout = layout(
            &device,
            "alovira measure",
            &[texture(0), sampler_entry(1), storage(2), results].map(|e| {
                wgpu::BindGroupLayoutEntry { visibility: wgpu::ShaderStages::COMPUTE, ..e }
            }),
        );
        let pipelines = Pipelines::new(
            &device,
            (scene_format(see_through), target),
            [&shape_layout, &glass_layout, &picture_layout, &measure_layout],
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("alovira"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("alovira frame"),
            size: size_of::<GpuFrame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let result_bytes = (MOST_MEASURED * 8) as u64;
        let measured = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("alovira measured"),
            size: result_bytes,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let timer = device.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| Timer {
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("alovira time"),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("alovira time"),
                size: 16,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            results: Readback::new(&device, "alovira time", 16, 1),
            period: queue.get_timestamp_period(),
        });
        let mut pictures = HashMap::new();
        let white = make_picture(&device, &queue, &picture_layout, (1, 1), &[255; 4]);
        pictures.insert(0, white);
        Self {
            pipelines,
            sampler,
            frame,
            shapes: Storage::new(&device, "alovira shapes", 1 << 18),
            glasses: Storage::new(&device, "alovira glass", 1 << 14),
            outlines: Storage::new(&device, "alovira outlines", 1 << 14),
            masks: Storage::new(&device, "alovira masks", 1 << 12),
            shape_binding: None,
            glass_binding: None,
            letters: Atlas::new(&device, wgpu::TextureFormat::R8Unorm, 1024, 4096),
            colored: Atlas::new(&device, wgpu::TextureFormat::Rgba8Unorm, 256, 4096),
            pictures,
            image_version: 0,
            scene: None,
            planner: Planner::default(),
            encoded: Encoded::default(),
            measured,
            measurements: Readback::new(&device, "alovira measured", result_bytes, 3),
            timer,
            governor: Governor::default(),
            ready: None,
            last_clear: None,
            last_scale: 0.0,
            gpu_ms: None,
            quality: Quality::Auto,
            full_redraw: std::env::var_os("ALOVIRA_FULL_REDRAW").is_some_and(|v| v != "0"),
            see_through,
            shape_layout,
            glass_layout,
            picture_layout,
            measure_layout,
            device,
            queue,
        }
    }

    /// Carries out the commands of a frame that concern images. Other commands are for the
    /// window.
    pub fn apply(&mut self, command: &Command) {
        match command {
            Command::UploadImage { id, width, height, rgba } => {
                self.upload_image(*id, *width, *height, rgba);
            }
            Command::RemoveImage(id) if id.value() != 0 => {
                self.pictures.remove(&id.value());
            }
            _ => {}
        }
    }

    fn upload_image(&mut self, id: ImageId, width: u32, height: u32, rgba: &[u8]) {
        let most = self.device.limits().max_texture_dimension_2d;
        let bytes = u64::from(width) * u64::from(height) * 4;
        if bytes == 0 || bytes != rgba.len() as u64 || id.value() == 0 {
            return;
        }
        // Images are multiplied with their alpha, so transparent pixels do not leave a dark or
        // colored edge when the image is scaled.
        let (mut size, mut pixels) = ((width, height), Cow::Borrowed(rgba));
        if rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 255) {
            for p in pixels.to_mut().as_chunks_mut::<4>().0 {
                let a = u32::from(p[3]);
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * a + 127) / 255) as u8;
                }
            }
        }
        while size.0.max(size.1) > most {
            let (smaller, data) = halved(size, &pixels);
            (size, pixels) = (smaller, data.into());
        }
        self.image_version += 1;
        // Films bring a picture of the same size again and again.
        if let Some(p) = self.pictures.get_mut(&id.value())
            && let Some(t) = p.texture.as_ref().filter(|t| (t.width(), t.height()) == size)
        {
            fill_picture(&self.queue, t, size, &pixels);
            p.version = self.image_version;
            return;
        }
        let mut picture =
            make_picture(&self.device, &self.queue, &self.picture_layout, size, &pixels);
        picture.version = self.image_version;
        self.pictures.insert(id.value(), picture);
    }

    /// Shows a texture of the program around as an image, such as the picture of a game or of a
    /// camera. Get the name from [`Context::new_image`](alovira_core::Context::new_image).
    ///
    /// The view has to be of the device of this renderer, with a format whose values are floats
    /// that can be filtered, and its texture needs the usage `TEXTURE_BINDING`. As everywhere
    /// here, colors are taken as they are, so use a view that is not sRGB. They have to be
    /// multiplied with their opacity. Call it again whenever the texture has a new content.
    pub fn set_texture(&mut self, id: ImageId, view: &wgpu::TextureView) {
        if id.value() == 0 {
            return;
        }
        self.image_version += 1;
        let binding = bind_picture(&self.device, &self.picture_layout, view);
        let picture = Picture { binding, texture: None, version: self.image_version };
        self.pictures.insert(id.value(), picture);
    }

    /// Hands out what was measured behind glass in an earlier frame. Give it to
    /// [`Context::set_measurement`](alovira_core::Context::set_measurement).
    pub fn take_measurements(&mut self, mut f: impl FnMut(Id, Measurement)) {
        // An error here means that the device is lost, which the next frame will notice.
        let _ = self.device.poll(wgpu::PollType::Poll);
        self.measurements.take(|ids, data| {
            let values: &[[f32; 2]] = bytemuck::cast_slice(data);
            for (id, v) in ids.into_iter().zip(values) {
                f(id, Measurement { mean: v[0], deviation: v[1] });
            }
        });
        if let Some(t) = &mut self.timer {
            let (governor, gpu_ms) = (&mut self.governor, &mut self.gpu_ms);
            t.results.take(|counts, data| {
                let v: &[u64] = bytemuck::cast_slice(data);
                if let [start, end] = v {
                    let ms = end.saturating_sub(*start) as f32 * t.period / 1e6;
                    *gpu_ms = Some(ms);
                    if counts == 1 {
                        governor.observe(ms);
                    }
                }
            });
        }
    }

    /// Whether measurements are on their way.
    pub fn is_measuring(&self) -> bool {
        self.measurements.is_waiting()
    }

    /// Draws a frame into `target`, which has the size of the viewport in physical pixels.
    pub fn render(
        &mut self,
        target: &wgpu::TextureView,
        viewport: Viewport,
        output: &FrameOutput,
        text: &mut TextEngine,
    ) -> Stats {
        self.prepare(viewport, output, text);
        self.draw(target)
    }

    /// The first half of [`Renderer::render`]. Returns whether the picture differs from the one
    /// drawn last. When it does not, a window can go on showing that one and skip
    /// [`Renderer::draw`].
    pub fn prepare(
        &mut self,
        viewport: Viewport,
        output: &FrameOutput,
        text: &mut TextEngine,
    ) -> bool {
        if self.ready.take().is_some_and(|(plan, _)| !plan.redraw.is_empty()) {
            // The changes of the last frame never arrived in the picture.
            self.planner.invalidate();
        }
        let scale = viewport.pixels_per_point;
        let px = |v: f32| ((v * scale).round() as u32).max(1);
        let window = (px(viewport.size.x), px(viewport.size.y));
        self.prepare_scene(window);
        let thrift = match self.quality {
            Quality::Auto => self.governor.thrift,
            Quality::Full => 0,
            Quality::Reduced => 1,
            Quality::Low => 2,
        };
        let mut clear = output.look.clear.to_array();
        if !self.see_through {
            clear[3] = 1.0;
        }
        if self.full_redraw || self.last_clear != Some((clear, thrift)) || self.last_scale != scale
        {
            self.planner.invalidate();
        }
        if self.last_scale != scale {
            self.letters.clear();
            self.colored.clear();
        }
        self.last_clear = Some((clear, thrift));
        self.last_scale = scale;

        for attempt in 0.. {
            let mut env = Surroundings {
                queue: &self.queue,
                text,
                letters: &mut self.letters,
                colored: &mut self.colored,
                look: output.look,
                scale,
                thrift,
                image_version: &|id| self.pictures.get(&id).map_or(0, |p| p.version),
            };
            let full = self.encoded.encode(&output.draws, &mut env).is_err();
            if !full || attempt == 5 {
                break;
            }
            let letters = self.letters.make_room(&self.device, &self.queue);
            let colored = self.colored.make_room(&self.device, &self.queue);
            self.shape_binding = None;
            if letters || colored {
                self.planner.invalidate();
            }
        }

        let Some(scene) = &mut self.scene else { return false };
        let size = (scene.size.0 as i32, scene.size.1 as i32);
        let mut plan = self.planner.plan(size, &self.encoded.items);
        // A pass that has glass for the first time needs its backdrop, and that is empty.
        let mut created = false;
        if scene.backdrops.len() < plan.passes.len() {
            scene.backdrops.resize_with(plan.passes.len(), || None);
        }
        for (pass, slot) in scene.backdrops.iter_mut().enumerate() {
            let list = plan.passes.get(pass).map_or(&[][..], Vec::as_slice);
            let mut reads = list.iter().filter_map(|i| self.encoded.items[*i as usize].glass);
            let (glass, sharp) = match reads.next() {
                Some(r) => (true, r.sharp || reads.any(|r| r.sharp)),
                None => (false, false),
            };
            let mut first = u32::from(!sharp);
            if let Some(b) = slot {
                b.idle = (
                    if glass { 0 } else { b.idle.0 + 1 },
                    if sharp { 0 } else { b.idle.1.saturating_add(1) },
                );
                if b.idle.0 > KEPT {
                    *slot = None;
                } else if b.first < first && b.idle.1 <= KEPT {
                    first = b.first;
                }
            }
            if glass && slot.as_ref().is_none_or(|b| b.first != first) {
                let kind = (scene.size, scene_format(self.see_through));
                *slot = Some(Backdrop::new(&self.device, &self.picture_layout, kind, first));
                created = true;
            }
        }
        if created && plan.redraw.first() != Some(&Area::new(0, 0, size.0, size.1)) {
            self.planner.invalidate();
            plan = self.planner.plan(size, &self.encoded.items);
        }

        let changed = !plan.redraw.is_empty();
        let frame = GpuFrame {
            scene: [size.0 as f32, size.1 as f32],
            window: [window.0 as f32, window.1 as f32],
            clear,
            scale,
            thrift,
            see_through: u32::from(self.see_through),
            spare: 0,
        };
        self.upload(frame, changed);
        self.ready = Some((plan, thrift));
        changed
    }

    fn prepare_scene(&mut self, window: (u32, u32)) {
        if self.scene.as_ref().is_some_and(|s| s.window == window) {
            return;
        }
        self.planner.invalidate();
        let tile = TILE as u32;
        let size = (window.0.next_multiple_of(tile), window.1.next_multiple_of(tile));
        if let Some(s) = &mut self.scene
            && s.size == size
        {
            s.window = window;
            return;
        }
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC;
        let texture = make_texture(
            &self.device,
            "alovira scene",
            size,
            1,
            scene_format(self.see_through),
            usage,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let binding = bind_picture(&self.device, &self.picture_layout, &view);
        self.scene = Some(Scene { window, size, texture, view, binding, backdrops: Vec::new() });
    }

    fn upload(&mut self, frame: GpuFrame, changed: bool) {
        if !changed && self.shape_binding.is_some() && self.glass_binding.is_some() {
            return;
        }
        let (device, queue, e) = (&self.device, &self.queue, &self.encoded);
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        let masks = self.masks.write(device, queue, bytemuck::cast_slice(&e.masks));
        let shapes = self.shapes.write(device, queue, bytemuck::cast_slice(&e.shapes));
        let glasses = self.glasses.write(device, queue, bytemuck::cast_slice(&e.glasses));
        let outlines = self.outlines.write(device, queue, bytemuck::cast_slice(&e.outlines));
        let common = [
            self.frame.as_entire_binding(),
            wgpu::BindingResource::Sampler(&self.sampler),
            self.masks.buffer.as_entire_binding(),
        ];
        if masks || shapes || self.shape_binding.is_none() {
            let own = [
                self.shapes.buffer.as_entire_binding(),
                wgpu::BindingResource::TextureView(&self.letters.view),
                wgpu::BindingResource::TextureView(&self.colored.view),
            ];
            self.shape_binding = Some(bind(device, &self.shape_layout, common.clone(), own));
        }
        if masks || glasses || outlines || self.glass_binding.is_none() {
            let own =
                [self.glasses.buffer.as_entire_binding(), self.outlines.buffer.as_entire_binding()];
            self.glass_binding = Some(bind(device, &self.glass_layout, common, own));
        }
    }

    /// The second half of [`Renderer::render`]: draws what was prepared into `target`.
    pub fn draw(&mut self, target: &wgpu::TextureView) -> Stats {
        let (plan, thrift) = self.ready.take().unwrap_or_default();
        self.draw_plan(target, &plan, thrift)
    }

    fn draw_plan(&mut self, target: &wgpu::TextureView, plan: &Plan, thrift: u32) -> Stats {
        let mut stats = Stats { thrift, gpu_ms: self.gpu_ms, ..Stats::default() };
        let glass = |s: &&Source| matches!(s, Source::Glass(_) | Source::Coated(_));
        stats.glass = self.encoded.sources.iter().filter(glass).count() as u32;
        let (Some(scene), Some(shape_binding), Some(glass_binding)) =
            (&self.scene, &self.shape_binding, &self.glass_binding)
        else {
            return stats;
        };
        let whole = Area::new(0, 0, scene.size.0 as i32, scene.size.1 as i32);
        stats.redrawn = plan.redraw.iter().map(|a| a.pixels()).sum();

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("alovira") });
        let timing = self.timer.as_ref().and_then(|t| t.results.free().map(|slot| (t, slot)));
        let stamp = |begin: bool, end: bool| {
            timing.map(|(t, _)| wgpu::RenderPassTimestampWrites {
                query_set: &t.queries,
                beginning_of_pass_write_index: begin.then_some(0),
                end_of_pass_write_index: end.then_some(1),
            })
        };
        let mut started = false;

        let jobs = self.measuring_jobs(plan, scene);
        let job_buffer = (!jobs.data.is_empty()).then(|| {
            self.device.create_buffer_init(&BufferInitDescriptor {
                label: Some("alovira jobs"),
                contents: &jobs.data,
                usage: wgpu::BufferUsages::STORAGE,
            })
        });

        if !plan.redraw.is_empty() {
            stats.passes = plan.passes.len().max(1) as u32;
            for pass in 0..plan.passes.len().max(1) {
                let backdrop = scene.backdrops.get(pass).and_then(Option::as_ref);
                if let (Some(b), Some(c)) = (backdrop, plan.captures.get(pass))
                    && !c.areas.is_empty()
                {
                    self.capture(&mut encoder, scene, b, c);
                    let size = if c.sharp { 1 } else { 4 };
                    stats.captured += c.areas.iter().map(|a| a.pixels()).sum::<u64>() / size;
                    if let (Some(buffer), Some(range)) = (&job_buffer, jobs.passes.get(pass)) {
                        self.measure(&mut encoder, b, buffer, range);
                    }
                }

                // Nothing is cleared by the GPU itself: it may round the color differently than
                // a shader does, and redrawn parts would differ from the rest by a shade.
                let load = wgpu::LoadOp::Load;
                let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("alovira scene"),
                    color_attachments: &[Some(color_target(&scene.view, load))],
                    timestamp_writes: stamp(!started, false).filter(|_| !started),
                    ..Default::default()
                });
                started = true;
                let items = plan.passes.get(pass).map_or(&[][..], Vec::as_slice);
                for area in &plan.redraw {
                    scissor(&mut rp, *area);
                    let mut brush = Brush {
                        renderer: self,
                        pass: &mut rp,
                        shape_binding,
                        glass_binding,
                        backdrop,
                        shapes: None,
                        glass: false,
                        picture: None,
                        drawn: 0,
                    };
                    if pass == 0 {
                        brush.wipe();
                    }
                    for &i in items {
                        if self.encoded.items[i as usize].bounds.overlaps(*area) {
                            brush.item(self.encoded.sources[i as usize]);
                        }
                    }
                    brush.flush();
                    stats.shapes += brush.drawn;
                }
            }
        }

        {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alovira present"),
                color_attachments: &[Some(color_target(
                    target,
                    wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                ))],
                timestamp_writes: stamp(!started, true),
                ..Default::default()
            });
            rp.set_pipeline(&self.pipelines.present);
            rp.set_bind_group(0, glass_binding, &[]);
            rp.set_bind_group(1, &scene.binding, &[]);
            rp.draw(0..3, 0..1);
        }

        if let (Some(slot), false) = (self.measurements.free(), jobs.ids.is_empty()) {
            let bytes = jobs.ids.len() as u64 * 8;
            self.measurements.copy(slot, &mut encoder, &self.measured, bytes, jobs.ids);
        }
        if let Some((_, slot)) = timing
            && let Some(t) = &mut self.timer
        {
            encoder.resolve_query_set(&t.queries, 0..2, &t.resolve, 0);
            // Only frames that draw much say something about the quality.
            let counts = u64::from(stats.redrawn * 4 >= whole.pixels());
            t.results.copy(slot, &mut encoder, &t.resolve, 16, counts);
        }
        self.queue.submit([encoder.finish()]);
        self.measurements.submitted();
        if let Some(t) = &mut self.timer {
            t.results.submitted();
        }
        stats
    }

    /// Copies what lies below the glass of a pass and blurs it into smaller and smaller sizes.
    fn capture(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &Scene,
        backdrop: &Backdrop,
        Capture { areas, level, sharp }: &Capture,
    ) {
        for a in areas.iter().filter(|_| *sharp) {
            let origin = wgpu::Origin3d { x: a.x0 as u32, y: a.y0 as u32, z: 0 };
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo { origin, ..scene.texture.as_image_copy() },
                wgpu::TexelCopyTextureInfo { origin, ..backdrop.texture.as_image_copy() },
                wgpu::Extent3d {
                    width: a.width() as u32,
                    height: a.height() as u32,
                    depth_or_array_layers: 1,
                },
            );
        }
        for l in 1..=(*level).min(LEVELS - 1) {
            // Without the full size, the first blur is made from the scene itself.
            let source = match l {
                1 if !sharp => &scene.binding,
                _ => &backdrop.sources[(l - 1 - backdrop.first) as usize],
            };
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alovira blur"),
                color_attachments: &[Some(color_target(
                    &backdrop.targets[(l - backdrop.first) as usize],
                    wgpu::LoadOp::Load,
                ))],
                ..Default::default()
            });
            rp.set_pipeline(&self.pipelines.halve);
            rp.set_bind_group(0, self.glass_binding.as_ref(), &[]);
            rp.set_bind_group(1, source, &[]);
            for a in areas {
                let s = |v: i32| v >> l;
                scissor(&mut rp, Area::new(s(a.x0), s(a.y0), s(a.x1), s(a.y1)));
                rp.draw(0..3, 0..1);
            }
        }
    }

    fn measuring_jobs(&self, plan: &Plan, scene: &Scene) -> Jobs {
        let mut jobs = Jobs { passes: vec![(0, 0); plan.passes.len()], ..Jobs::default() };
        if self.encoded.measures.is_empty() || self.measurements.free().is_none() {
            return jobs;
        }
        let align = self.device.limits().min_storage_buffer_offset_alignment as usize;
        for (pass, list) in plan.passes.iter().enumerate() {
            jobs.data.resize(jobs.data.len().next_multiple_of(align), 0);
            let start = jobs.data.len();
            let mut count = 0;
            for m in &self.encoded.measures {
                if !plan.rereads[m.item as usize]
                    || !list.contains(&m.item)
                    || jobs.ids.len() >= MOST_MEASURED
                {
                    continue;
                }
                let a = m.area;
                let long = a.width().max(a.height()).max(1) as f32;
                let job = GpuJob {
                    area: [a.x0 as f32, a.y0 as f32, a.x1 as f32, a.y1 as f32],
                    scene: [scene.size.0 as f32, scene.size.1 as f32],
                    window: [scene.window.0 as f32, scene.window.1 as f32],
                    level: (long / 8.0).log2().clamp(0.0, 4.0),
                    slot: jobs.ids.len() as u32,
                    spare: [0; 2],
                };
                jobs.data.extend_from_slice(bytemuck::bytes_of(&job));
                jobs.ids.push(m.id);
                count += 1;
            }
            jobs.passes[pass] = (start as u64, count);
        }
        if jobs.ids.is_empty() {
            jobs.data.clear();
        }
        jobs
    }

    fn measure(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        backdrop: &Backdrop,
        jobs: &wgpu::Buffer,
        &(offset, count): &(u64, u32),
    ) {
        if count == 0 {
            return;
        }
        let size = u64::from(count) * size_of::<GpuJob>() as u64;
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("alovira measure"),
            layout: &self.measure_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&backdrop.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: jobs,
                        offset,
                        size: std::num::NonZeroU64::new(size),
                    }),
                },
                wgpu::BindGroupEntry { binding: 3, resource: self.measured.as_entire_binding() },
            ],
        });
        let mut cp = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        cp.set_pipeline(&self.pipelines.measure);
        cp.set_bind_group(0, &group, &[]);
        cp.dispatch_workgroups(count, 1, 1);
    }
}

#[derive(Default)]
struct Jobs {
    data: Vec<u8>,
    /// Offset and number of the jobs of each pass.
    passes: Vec<(u64, u32)>,
    ids: Vec<Id>,
}

/// Draws items one after the other and joins shapes that can be drawn together.
struct Brush<'a, 'p> {
    renderer: &'a Renderer,
    pass: &'a mut wgpu::RenderPass<'p>,
    shape_binding: &'a wgpu::BindGroup,
    glass_binding: &'a wgpu::BindGroup,
    backdrop: Option<&'a Backdrop>,
    /// Shapes that were not drawn yet, with their image.
    shapes: Option<(u32, u32, u64)>,
    /// Which pipeline is set.
    glass: bool,
    picture: Option<u64>,
    drawn: u32,
}

impl Brush<'_, '_> {
    fn item(&mut self, source: Source) {
        match source {
            Source::Shapes { first, count, image } => {
                if image != 0 && !self.renderer.pictures.contains_key(&image) {
                    return;
                }
                if let Some((_, end, old)) = &mut self.shapes
                    && *end == first
                    && (*old == image || image == 0 || *old == 0)
                {
                    *end += count;
                    *old = (*old).max(image);
                    return;
                }
                self.flush();
                self.shapes = Some((first, first + count, image));
            }
            Source::Glass(index) | Source::Coated(index) | Source::Solid(index) => {
                self.flush();
                let pipelines = &self.renderer.pipelines;
                let (pipeline, behind) = match source {
                    // Its shader is never asked for a backdrop, but something has to be there.
                    Source::Solid(_) => {
                        (&pipelines.solid, self.renderer.pictures.get(&0).map(|p| &p.binding))
                    }
                    Source::Coated(_) => (&pipelines.coated, self.backdrop.map(|b| &b.binding)),
                    _ => (&pipelines.glass, self.backdrop.map(|b| &b.binding)),
                };
                let Some(behind) = behind else { return };
                self.pass.set_pipeline(pipeline);
                self.pass.set_bind_group(0, self.glass_binding, &[]);
                self.pass.set_bind_group(1, behind, &[]);
                self.pass.draw(0..4, index..index + 1);
                (self.glass, self.picture) = (true, None);
            }
        }
    }

    fn flush(&mut self) {
        let Some((start, end, image)) = self.shapes.take() else { return };
        if self.glass || self.picture.is_none() {
            self.pass.set_pipeline(&self.renderer.pipelines.shape);
            self.pass.set_bind_group(0, self.shape_binding, &[]);
            self.glass = false;
        }
        if self.picture != Some(image)
            && let Some(p) = self.renderer.pictures.get(&image)
        {
            self.pass.set_bind_group(1, &p.binding, &[]);
            self.picture = Some(image);
        }
        self.pass.draw(0..4, start..end);
        self.drawn += end - start;
    }

    /// Fills the area with the color behind everything.
    fn wipe(&mut self) {
        let Some(white) = self.renderer.pictures.get(&0) else { return };
        self.pass.set_pipeline(&self.renderer.pipelines.wipe);
        self.pass.set_bind_group(0, self.glass_binding, &[]);
        self.pass.set_bind_group(1, &white.binding, &[]);
        self.pass.draw(0..3, 0..1);
        self.picture = None;
    }
}

impl Backdrop {
    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        (size, format): ((u32, u32), wgpu::TextureFormat),
        first: u32,
    ) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST;
        let (size, levels) = ((size.0 >> first, size.1 >> first), LEVELS - first);
        let texture = make_texture(device, "alovira backdrop", size, levels, format, usage);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let targets: Vec<_> = (0..levels)
            .map(|l| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: l,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let sources = targets.iter().map(|v| bind_picture(device, layout, v)).collect();
        let binding = bind_picture(device, layout, &view);
        Self { binding, view, texture, first, idle: (0, 0), targets, sources }
    }
}

impl Pipelines {
    fn new(
        device: &wgpu::Device,
        (scene, target): (wgpu::TextureFormat, wgpu::TextureFormat),
        [shape, glass, picture, measure]: [&wgpu::BindGroupLayout; 4],
    ) -> Self {
        const COMMON: &str = include_str!("shaders/common.wgsl");
        const FINISH: &str = include_str!("shaders/finish.wgsl");
        let module = |label, parts: &[&str]| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(parts.concat().into()),
            })
        };
        let shape_code = module("alovira shape", &[COMMON, include_str!("shaders/shape.wgsl")]);
        let glass_code =
            module("alovira glass", &[COMMON, include_str!("shaders/glass.wgsl"), FINISH]);
        let screen_code = module("alovira screen", &[COMMON, include_str!("shaders/screen.wgsl")]);
        let measure_code = module("alovira measure", &[include_str!("shaders/measure.wgsl")]);

        let pipeline_layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("alovira"),
                bind_group_layouts: groups,
                ..Default::default()
            })
        };
        let shape_group = pipeline_layout(&[Some(shape), Some(picture)]);
        let glass_group = pipeline_layout(&[Some(glass), Some(picture)]);
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let render = |label, layout, code, entries: (&str, &str), format, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: code,
                    entry_point: Some(entries.0),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: code,
                    entry_point: Some(entries.1),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let screen = "screen_vertex";
        Self {
            shape: render(
                "alovira shape",
                &shape_group,
                &shape_code,
                ("shape_vertex", "shape_fragment"),
                scene,
                over,
            ),
            glass: render(
                "alovira glass",
                &glass_group,
                &glass_code,
                ("glass_vertex", "glass_fragment"),
                scene,
                over,
            ),
            coated: render(
                "alovira coated glass",
                &glass_group,
                &glass_code,
                ("glass_vertex", "coated_fragment"),
                scene,
                over,
            ),
            solid: render(
                "alovira solid",
                &glass_group,
                &glass_code,
                ("glass_vertex", "solid_fragment"),
                scene,
                over,
            ),
            halve: render(
                "alovira blur",
                &glass_group,
                &screen_code,
                (screen, "halve_fragment"),
                scene,
                None,
            ),
            wipe: render(
                "alovira wipe",
                &glass_group,
                &screen_code,
                (screen, "wipe_fragment"),
                scene,
                None,
            ),
            present: render(
                "alovira present",
                &glass_group,
                &screen_code,
                (screen, "present_fragment"),
                target,
                None,
            ),
            measure: device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("alovira measure"),
                layout: Some(&pipeline_layout(&[Some(measure)])),
                module: &measure_code,
                entry_point: Some("measure"),
                compilation_options: Default::default(),
                cache: None,
            }),
        }
    }
}

// ---- Small helpers ----

fn scissor(pass: &mut wgpu::RenderPass<'_>, a: Area) {
    pass.set_scissor_rect(a.x0 as u32, a.y0 as u32, a.width() as u32, a.height() as u32);
}

fn color_target(
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
    }
}

fn layout(
    device: &wgpu::Device,
    label: &str,
    entries: &[wgpu::BindGroupLayoutEntry],
) -> wgpu::BindGroupLayout {
    device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    let visibility = wgpu::ShaderStages::VERTEX_FRAGMENT;
    wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }
}

fn buffer_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
    )
}

fn uniform(binding: u32) -> wgpu::BindGroupLayoutEntry {
    buffer_entry(binding, wgpu::BufferBindingType::Uniform)
}

fn storage(binding: u32) -> wgpu::BindGroupLayoutEntry {
    buffer_entry(binding, wgpu::BufferBindingType::Storage { read_only: true })
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(binding, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))
}

fn texture(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
    )
}

fn make_texture(
    device: &wgpu::Device,
    label: &str,
    (width, height): (u32, u32),
    levels: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Binds resources in order, starting at 0.
fn bind<'a, const N: usize, const M: usize>(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    common: [wgpu::BindingResource<'a>; N],
    own: [wgpu::BindingResource<'a>; M],
) -> wgpu::BindGroup {
    let entries: Vec<_> = (0..)
        .zip(common.into_iter().chain(own))
        .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("alovira"),
        layout,
        entries: &entries,
    })
}

fn bind_picture(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("alovira picture"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(view),
        }],
    })
}

/// Uploads an image together with smaller versions of it.
fn make_picture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    size: (u32, u32),
    pixels: &[u8],
) -> Picture {
    let levels = size.0.max(size.1).ilog2() + 1;
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = make_texture(device, "alovira image", size, levels, format, usage);
    fill_picture(queue, &texture, size, pixels);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    Picture { binding: bind_picture(device, layout, &view), texture: Some(texture), version: 0 }
}

/// Writes an image and all smaller versions of it into a texture.
fn fill_picture(queue: &wgpu::Queue, texture: &wgpu::Texture, mut size: (u32, u32), pixels: &[u8]) {
    let (mut data, levels) = (Cow::Borrowed(pixels), texture.mip_level_count());
    for level in 0..levels {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { mip_level: level, ..texture.as_image_copy() },
            &data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.0 * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        );
        if level + 1 < levels {
            let (smaller, pixels) = halved(size, &data);
            (size, data) = (smaller, pixels.into());
        }
    }
}

/// An image at half its size, each pixel the mean of up to four.
fn halved((w, h): (u32, u32), pixels: &[u8]) -> ((u32, u32), Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    let row = |y: u32| pixels[(y * w * 4) as usize..][..(w * 4) as usize].as_chunks::<4>().0;
    let mean = |a: [u8; 4], b: [u8; 4], c: [u8; 4], d: [u8; 4]| {
        let sum = |i: usize| u32::from(a[i]) + u32::from(b[i]) + u32::from(c[i]) + u32::from(d[i]);
        std::array::from_fn::<u8, 4, _>(|i| ((sum(i) + 2) / 4) as u8)
    };
    for y in 0..nh {
        let (top, bottom) = (row(y * 2), row((y * 2 + 1).min(h - 1)));
        if w == 1 {
            out.extend(mean(top[0], top[0], bottom[0], bottom[0]));
            continue;
        }
        let pairs = top.as_chunks::<2>().0.iter().zip(bottom.as_chunks::<2>().0);
        out.extend(pairs.flat_map(|([a, b], [c, d])| mean(*a, *b, *c, *d)));
    }
    ((nw, nh), out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_follows_the_speed_of_the_gpu() {
        let mut g = Governor::default();
        for _ in 0..2 {
            g.observe(20.0);
        }
        g.observe(10.0);
        g.observe(20.0);
        assert_eq!(g.thrift, 0, "single slow frames do not count");
        for _ in 0..20 {
            g.observe(20.0);
        }
        assert_eq!(g.thrift, 2);
        for _ in 0..119 {
            g.observe(5.0);
        }
        assert_eq!(g.thrift, 2);
        g.observe(5.0);
        assert_eq!(g.thrift, 1);
    }

    #[test]
    fn smaller_images_keep_their_mean() {
        let pixels = [0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 255];
        assert_eq!(halved((2, 2), &pixels), ((1, 1), vec![50, 0, 0, 64]));
        assert_eq!(halved((4, 1), &[8; 16]).0, (2, 1));
    }
}
