//! Draws frames.

mod brush;
mod measure;
mod pace;
mod scene;
pub(crate) mod setup;

use alovira_core::backdrop::Measurement;
use alovira_core::context::{Command, FrameOutput, Viewport};
use alovira_core::text::TextEngine;
use alovira_core::{Id, ImageId};

use self::brush::Brush;
use self::measure::{Jobs, Meter};
use self::pace::{Governor, Timer};
use self::scene::{Scene, scene_format};
use self::setup::{Layouts, Pipelines, Storage, bind, make_sampler};
use crate::atlas::Atlas;
use crate::encode::{Again, Encoded, GpuFrame, Source, Surroundings};
use crate::images::Images;
use crate::plan::{Area, Plan, Planner};

/// How much work glass may be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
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
#[non_exhaustive]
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

/// Draws the output of a [`Context`](alovira_core::Context).
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Pipelines,
    layouts: Layouts,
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
    pictures: Images,
    scene: Option<Scene>,
    planner: Planner,
    encoded: Encoded,
    /// What the next frame needs to use the data of this one again.
    again: Again,
    /// The queue holds data that goes to the graphics card with the next commands.
    queued: bool,
    meter: Meter,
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
        let layouts = Layouts::new(device);
        let formats = (scene_format(see_through), target);
        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("alovira frame"),
            size: size_of::<GpuFrame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipelines: Pipelines::new(device, formats, &layouts),
            sampler: make_sampler(device),
            frame,
            shapes: Storage::new(device, "alovira shapes", 1 << 18),
            glasses: Storage::new(device, "alovira glass", 1 << 14),
            outlines: Storage::new(device, "alovira outlines", 1 << 14),
            masks: Storage::new(device, "alovira masks", 1 << 12),
            shape_binding: None,
            glass_binding: None,
            letters: Atlas::new(device, wgpu::TextureFormat::R8Unorm, 1024, 4096),
            colored: Atlas::new(device, wgpu::TextureFormat::Rgba8Unorm, 256, 4096),
            pictures: Images::new(device, queue, &layouts.picture),
            scene: None,
            planner: Planner::default(),
            encoded: Encoded::default(),
            again: Again::default(),
            queued: false,
            meter: Meter::new(device),
            timer: Timer::new(device, queue),
            governor: Governor::default(),
            ready: None,
            last_clear: None,
            last_scale: 0.0,
            gpu_ms: None,
            quality: Quality::Auto,
            full_redraw: std::env::var_os("ALOVIRA_FULL_REDRAW").is_some_and(|v| v != "0"),
            see_through,
            layouts,
            device: device.clone(),
            queue: queue.clone(),
        }
    }

    /// Carries out the commands of a frame that concern images. Other commands are for the
    /// window.
    pub fn apply(&mut self, command: &Command) {
        match command {
            Command::UploadImage { id, width, height, rgba } if id.value() != 0 => {
                self.pictures.upload(id.value(), (*width, *height), rgba);
            }
            Command::RemoveImage(id) if id.value() != 0 => {
                self.pictures.remove(id.value());
            }
            _ => {}
        }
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
        self.pictures.set_texture(id.value(), view);
    }

    /// Copies the images that another renderer got with [`Renderer::apply`], for another window
    /// that shows the same. Both have to use the same device.
    pub fn copy_images(&mut self, other: &Self) {
        self.pictures.copy_from(&other.pictures);
    }

    /// Hands out what was measured behind glass in an earlier frame. Give it to
    /// [`Context::set_measurement`](alovira_core::Context::set_measurement).
    pub fn take_measurements(&mut self, f: impl FnMut(Id, Measurement)) {
        // An error here means that the device is lost, which the next frame will notice.
        let _ = self.device.poll(wgpu::PollType::Poll);
        self.meter.take(f);
        if let Some(t) = &mut self.timer {
            let (governor, gpu_ms) = (&mut self.governor, &mut self.gpu_ms);
            t.take(|ms, counts| {
                *gpu_ms = Some(ms);
                if counts {
                    governor.observe(ms);
                }
            });
        }
    }

    /// Whether measurements are on their way.
    pub fn is_measuring(&self) -> bool {
        self.meter.is_waiting()
    }

    /// Whether the graphics card was too busy to measure something, which the next frame can make
    /// up for.
    pub fn needs_another_frame(&self) -> bool {
        self.meter.can_catch_up()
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
        if let Some((plan, _)) = self.ready.take() {
            // Nobody drew the last frame. The queue keeps what it got until there are commands, so
            // without them it would grow while something moves in a window that is covered.
            if std::mem::take(&mut self.queued) || self.pictures.is_queued() {
                self.queue.submit([]);
                self.pictures.submitted();
            }
            if !plan.redraw.is_empty() {
                // Its changes never arrived in the picture.
                self.planner.invalidate();
            }
        }
        if self.meter.can_catch_up() {
            // Glass only looks again at what is drawn again.
            self.planner.invalidate();
        }
        let scale = viewport.pixels_per_point;
        // Nothing is drawn beyond the largest texture.
        let most = self.device.limits().max_texture_dimension_2d;
        let px = |v: f32| ((v * scale).round() as u32).clamp(1, most);
        let window = (px(viewport.size.x), px(viewport.size.y));
        self.prepare_scene(window);
        self.pictures.next_frame();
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
            self.empty_atlases();
        }
        self.last_clear = Some((clear, thrift));
        self.last_scale = scale;
        self.encode(output, text, scale, thrift);

        let Some(scene) = &mut self.scene else { return false };
        let size = (scene.size.0 as i32, scene.size.1 as i32);
        let mut plan = self.planner.plan(size, &self.encoded.items);
        // A pass that has glass for the first time needs its backdrop, and that is empty.
        let created =
            scene.keep_backdrops(&self.device, &self.layouts.picture, &plan, &self.encoded);
        // Glass that did not change is still drawn again when the whole window is, and would
        // look at that empty backdrop outside what was copied.
        if created {
            self.planner.invalidate();
            plan = self.planner.plan(size, &self.encoded.items);
        }
        // The first blur reads one pixel past what is copied. Those pixels still show the last
        // frame until they are drawn again. Redrawn areas are whole tiles and do not touch, so
        // growing them by one pixel leaves them apart.
        if plan.captures.iter().any(|c| !c.areas.is_empty()) {
            let whole = scene.whole();
            for area in &mut plan.redraw {
                *area = area.grow(1).intersect(whole);
            }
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
        match &mut self.scene {
            Some(s) if s.size == Scene::size_for(window) => s.window = window,
            s => {
                let layout = &self.layouts.picture;
                *s = Some(Scene::new(&self.device, layout, window, self.see_through));
            }
        }
    }

    /// Encodes the frame, and makes room for its letters.
    fn encode(&mut self, output: &FrameOutput, text: &mut TextEngine, scale: f32, thrift: u32) {
        /// How often an atlas may grow or be emptied for one frame. One grows twice and the other
        /// one four times until they are as large as they get, and each may be emptied then.
        const ATTEMPTS: usize = 8;
        for attempt in 0.. {
            let mut env = Surroundings {
                queue: &self.queue,
                text,
                letters: &mut self.letters,
                colored: &mut self.colored,
                look: output.look,
                scale,
                thrift,
                image_version: &|id| self.pictures.get(id).map_or(0, |p| p.version),
            };
            let full = self.again.encode(&mut self.encoded, &output.draws, &mut env).is_err();
            if !full || attempt == ATTEMPTS {
                return;
            }
            let letters = self.letters.make_room(&self.device, &self.queue);
            let colored = self.colored.make_room(&self.device, &self.queue);
            self.shape_binding = None;
            if letters || colored {
                self.empty_atlases();
                self.planner.invalidate();
            }
        }
    }

    /// The first atlas notes which letters are in the other one, so neither can be emptied alone.
    fn empty_atlases(&mut self) {
        self.again.forget();
        self.letters.clear();
        self.colored.clear();
    }

    fn upload(&mut self, frame: GpuFrame, changed: bool) {
        if !changed && self.shape_binding.is_some() && self.glass_binding.is_some() {
            return;
        }
        self.queued = true;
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
            self.shape_binding = Some(bind(device, &self.layouts.shape, common.clone(), own));
        }
        if masks || glasses || outlines || self.glass_binding.is_none() {
            let own =
                [self.glasses.buffer.as_entire_binding(), self.outlines.buffer.as_entire_binding()];
            self.glass_binding = Some(bind(device, &self.layouts.glass, common, own));
        }
    }

    /// The second half of [`Renderer::render`]: draws what was prepared into `target`.
    pub fn draw(&mut self, target: &wgpu::TextureView) -> Stats {
        let (plan, thrift) = self.ready.take().unwrap_or_default();
        let glass = |s: &&Source| matches!(s, Source::Glass(_) | Source::Coated(_));
        let mut stats = Stats {
            thrift,
            gpu_ms: self.gpu_ms,
            glass: self.encoded.sources.iter().filter(glass).count() as u32,
            ..Stats::default()
        };
        let Some(whole) = self.scene.as_ref().map(Scene::whole) else { return stats };
        stats.redrawn = plan.redraw.iter().map(|a| a.pixels()).sum();

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("alovira") });
        self.pictures.finish(&mut encoder);
        let slot = self.timer.as_ref().and_then(Timer::free);
        let timer = self.timer.as_ref().filter(|_| slot.is_some());
        let jobs = self.draw_passes(&mut encoder, timer, &plan, &mut stats);
        self.present(&mut encoder, timer.map(|t| t.stamp(plan.redraw.is_empty(), true)), target);
        self.meter.finish(&mut encoder, jobs);
        if let (Some(slot), Some(t)) = (slot, &mut self.timer) {
            // Only frames that draw much say something about the quality.
            t.finish(slot, &mut encoder, stats.redrawn * 4 >= whole.pixels());
        }
        self.queue.submit([encoder.finish()]);
        self.queued = false;
        self.pictures.submitted();
        self.meter.submitted();
        if let Some(t) = &mut self.timer {
            t.submitted();
        }
        stats
    }

    /// Draws what has changed into the scene. Returns what was measured on the way.
    fn draw_passes(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timer: Option<&Timer>,
        plan: &Plan,
        stats: &mut Stats,
    ) -> Jobs {
        let (Some(scene), Some(shapes), Some(glass)) =
            (&self.scene, &self.shape_binding, &self.glass_binding)
        else {
            return Jobs::default();
        };
        let jobs = self.meter.jobs(&self.device, plan, &self.encoded, scene);
        if plan.redraw.is_empty() {
            return jobs;
        }
        stats.passes = plan.passes.len().max(1) as u32;
        let count = plan.passes.len().max(1);
        let backdrop = |pass: usize| scene.backdrops.get(pass).and_then(Option::as_ref);
        let looks = |pass: &usize| plan.captures.get(*pass).is_some_and(|c| !c.areas.is_empty());
        let mut next = 0;
        while next < count {
            let pass = next;
            // Glass that does not look again needs no pass of the graphics card for itself, and each
            // of those takes the processor longer than all that is drawn in it.
            next = (pass + 1..count).find(looks).unwrap_or(count);
            if let (Some(b), Some(c)) = (backdrop(pass), plan.captures.get(pass))
                && !c.areas.is_empty()
            {
                scene.capture(encoder, (&self.pipelines.halve, glass), b, c);
                let part = if c.sharp { 1 } else { 4 };
                stats.captured += c.areas.iter().map(|a| a.pixels()).sum::<u64>() / part;
            }

            // Nothing is cleared by the GPU itself: it may round the color differently than
            // a shader does, and redrawn parts would differ from the rest by a shade.
            let load = wgpu::LoadOp::Load;
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("alovira scene"),
                color_attachments: &[Some(color_target(&scene.view, load))],
                timestamp_writes: timer.filter(|_| pass == 0).map(|t| t.stamp(true, false)),
                ..Default::default()
            });
            // The areas do not overlap, so each can be finished before the next one.
            for area in &plan.redraw {
                scissor(&mut rp, *area);
                let mut brush = Brush::new(self, &mut rp, (shapes, glass));
                if pass == 0 {
                    brush.wipe();
                }
                for pass in pass..next {
                    brush.backdrop = backdrop(pass);
                    for &i in plan.passes.get(pass).map_or(&[][..], Vec::as_slice) {
                        if self.encoded.items[i as usize].bounds.overlaps(*area) {
                            brush.item(self.encoded.sources[i as usize]);
                        }
                    }
                }
                brush.flush();
                stats.shapes += brush.drawn;
            }
        }
        let measure = (&self.pipelines.measure, &self.layouts.measure);
        let found = (&jobs, scene.backdrops.as_slice());
        self.meter.measure(&self.device, encoder, measure, &self.sampler, found);
        jobs
    }

    /// Copies the scene into the target.
    fn present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
        target: &wgpu::TextureView,
    ) {
        let (Some(scene), Some(glass)) = (&self.scene, &self.glass_binding) else { return };
        let load = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("alovira present"),
            color_attachments: &[Some(color_target(target, load))],
            timestamp_writes,
            ..Default::default()
        });
        rp.set_pipeline(&self.pipelines.present);
        rp.set_bind_group(0, glass, &[]);
        rp.set_bind_group(1, &scene.binding, &[]);
        rp.draw(0..3, 0..1);
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    /// An emoji comes back, however often other emoji fill the atlas.
    #[test]
    fn emoji_come_back_after_their_atlas_was_full() {
        use alovira_core::paint::{Limits, Painter};
        use alovira_core::{Color, Context, TextStyle, rect, vec2};

        use crate::{Gpu, Power, read_pixels};

        let Ok(gpu) = pollster::block_on(Gpu::open(&Gpu::instance(), None, Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = Viewport::new(vec2(64.0, 64.0), 1.0);
        let mut renderer = Renderer::new(&gpu.device, &gpu.queue, format);
        // Room for one emoji at a time.
        renderer.colored = Atlas::new(&gpu.device, format, 64, 64);
        let mut ctx = Context::default();
        let mut show = |text: &str, time: f64| {
            let out = ctx.run(view, time, [], |ctx| {
                let layout = ctx.text.layout(text, &TextStyle::new(36.0), None);
                let mut painter = Painter::new(ctx.draw_list(), Limits::default());
                painter.fill(rect(0.0, 0.0, 64.0, 64.0), 0.0, Color::BLACK);
                painter.text(vec2(4.0, 4.0), &layout, Color::WHITE);
            });
            let texture = target.create_view(&wgpu::TextureViewDescriptor::default());
            renderer.render(&texture, view, &out, &mut ctx.text);
            read_pixels(&gpu.device, &gpu.queue, &target).expect("pixels")
        };
        let first = show("\u{1F600}", 0.1);
        if first.as_chunks::<4>().0.iter().all(|p| p[0] == p[2]) {
            eprintln!("skipped, there is no font with colored emoji");
            return;
        }
        show("\u{1F680}", 0.2);
        assert!(show("\u{1F600}", 0.3) == first, "the emoji is gone");
    }

    /// Both atlases have to grow several times for one frame, and nothing is missing in it.
    #[test]
    fn a_frame_full_of_new_letters_is_drawn_to_its_end() {
        use alovira_core::paint::{Limits, Painter};
        use alovira_core::{Color, Context, TextStyle, rect, vec2};

        use crate::{Gpu, Power, read_pixels};

        let Ok(gpu) = pollster::block_on(Gpu::open(&Gpu::instance(), None, Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = setup::make_texture(
            &gpu.device,
            "target",
            (640, 640),
            1,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let mut renderer = Renderer::new(&gpu.device, &gpu.queue, format);
        // They grow as often as the usual ones, and need less for it.
        renderer.letters = Atlas::new(&gpu.device, wgpu::TextureFormat::R8Unorm, 64, 256);
        renderer.colored = Atlas::new(&gpu.device, format, 64, 1024);
        let mut ctx = Context::default();
        let view = Viewport::new(vec2(640.0, 640.0), 1.0);
        let smile = ctx.text.layout("\u{1F600}", &TextStyle::new(120.0), None);
        let smile = smile.glyphs.first().and_then(|g| ctx.text.rasterize(g.key(1.0)));
        // Without a font for them, only the letters are tested.
        let count = if smile.is_some_and(|image| image.colored) { 30_u32 } else { 0 };
        let out = ctx.run(view, 0.1, [], |ctx| {
            let letters = ctx.text.layout("QWMGHKRS", &TextStyle::new(60.0), None);
            let emoji = (0..count).filter_map(|i| char::from_u32(0x1F600 + i));
            let emoji: Vec<_> = emoji
                .map(|c| ctx.text.layout(&c.to_string(), &TextStyle::new(120.0), None))
                .collect();
            let mut painter = Painter::new(ctx.draw_list(), Limits::default());
            painter.text(vec2(0.0, 0.0), &letters, Color::WHITE);
            for (i, e) in emoji.iter().enumerate() {
                painter.text(vec2(i as f32 * 20.0, 100.0), e, Color::WHITE);
            }
            painter.fill(rect(600.0, 600.0, 40.0, 40.0), 0.0, Color::GREEN);
        });
        let texture = target.create_view(&wgpu::TextureViewDescriptor::default());
        renderer.render(&texture, view, &out, &mut ctx.text);
        assert_eq!(renderer.letters.size, 256, "much room for letters");
        assert_eq!(renderer.colored.size, if count > 0 { 1024 } else { 64 }, "much room for emoji");
        let pixels = read_pixels(&gpu.device, &gpu.queue, &target).expect("pixels");
        let last = &pixels[(620 * 640 + 620) * 4..][..3];
        assert!(last[1] > 100 && last[1] > last[0], "the last shape is missing: {last:?}");
    }

    /// However drawings come, go and change, what is used again of the last frame is the same as
    /// what would be encoded from nothing.
    #[test]
    fn data_that_is_used_again_is_the_same_as_new_data() {
        use alovira_core::paint::{Limits, Mask, Outline, Painter};
        use alovira_core::{Color, Context, Finish, Glass, Icon, Material, TextStyle, rect, vec2};

        use crate::plan::mix;
        use crate::{Gpu, Power};

        /// One thing in the window.
        #[derive(Clone, Copy)]
        struct Thing {
            kind: usize,
            place: usize,
            color: usize,
            masked: usize,
        }

        let Ok(gpu) = pollster::block_on(Gpu::open(&Gpu::instance(), None, Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return;
        };
        let new = || Renderer::new(&gpu.device, &gpu.queue, wgpu::TextureFormat::Rgba8Unorm);
        let (mut quick, mut thorough) = (new(), new());
        let mut state = 1;
        let mut random = |most: usize| {
            state = mix(state, 13);
            (state % most as u64) as usize
        };
        let mut ctx = Context::default();
        let image = ctx.new_image();
        let mut things: Vec<Thing> = Vec::new();
        let (mut scale, mut fewer) = (1.0, 0);
        for round in 0..500 {
            // Most frames change little, and some nothing.
            for _ in 0..[0, 1, 1, 2, 30][random(5)] {
                let new = Thing {
                    kind: random(9),
                    place: random(40),
                    color: random(5),
                    masked: random(4),
                };
                let at = random(things.len() + 1);
                match random(4) {
                    0 if at < things.len() => _ = things.remove(at),
                    1 if at < things.len() => things[at].color = new.color,
                    2 if at < things.len() => things[at] = new,
                    _ => things.insert(at, new),
                }
            }
            match random(40) {
                0 => scale = [1.0, 1.5][random(2)],
                1 => ctx.theme.glass_tint = random(3) as f32 * 0.4,
                2 if round % 5 == 0 => things.clear(),
                3 => ctx.remove_image(image),
                4..8 => _ = ctx.update_image(image, 1, 1, vec![random(255) as u8; 4]),
                8 => quick.quality = [Quality::Full, Quality::Low][random(2)],
                _ => {}
            }
            thorough.quality = quick.quality;
            let view = Viewport::new(vec2(640.0, 480.0) / scale, scale);
            let out = ctx.run(view, f64::from(round) * 0.02, [], |ctx| {
                let text = ctx.text.layout("Same again\nand more", &TextStyle::new(14.0), None);
                for t in &things {
                    let r =
                        rect((t.place % 8) as f32 * 70.0, (t.place / 8) as f32 * 80.0, 60.0, 50.0);
                    let color = Color::from_hsv(t.color as f32 * 0.2, 0.7, 0.9);
                    let mut limits = Limits::default();
                    for m in 0..t.masked.saturating_sub(1) {
                        limits
                            .masks
                            .push(Mask::inside(Outline::new(r.expand(4.0 * m as f32), 9.0)));
                    }
                    let mut p = Painter::new(ctx.draw_list(), limits);
                    match t.kind {
                        0 | 1 => p.fill(r, 6.0, color),
                        2 => p.text(r.min, &text, color),
                        3 => p.icon(r.center(), 24.0, Icon::ALL[t.color], color),
                        4 => p.image(r, 4.0, image),
                        5 => p.line(r.min, r.max, 2.0, color),
                        6 => {
                            let glass = Material::REGULAR.made_of(Finish::ALL[t.color].1);
                            p.glass(Glass::new(Outline::new(r, 12.0), glass));
                        }
                        7 => {
                            let mut glass = Glass::new(Outline::new(r, 12.0), Material::THICK);
                            glass.measure = Some(Id::new(t.place));
                            p.glass(glass);
                        }
                        _ => p.shadow(r, 5.0, 8.0, color),
                    }
                }
            });
            for r in [&mut quick, &mut thorough] {
                out.commands.iter().for_each(|c| r.apply(c));
            }
            thorough.again.forget();
            quick.prepare(view, &out, &mut ctx.text);
            thorough.prepare(view, &out, &mut ctx.text);
            let (a, b) = (&quick.encoded, &thorough.encoded);
            let bytes = |e: &Encoded| {
                let glasses = bytemuck::cast_slice::<_, u8>(&e.glasses).to_vec();
                (bytemuck::cast_slice::<_, u8>(&e.shapes).to_vec(), glasses)
            };
            assert!(bytes(a) == bytes(b), "round {round}");
            assert!(a.outlines == b.outlines && a.masks == b.masks, "round {round}");
            assert_eq!(a.items, b.items, "round {round}");
            assert_eq!(format!("{:?}", a.sources), format!("{:?}", b.sources), "round {round}");
            assert_eq!(format!("{:?}", a.measures), format!("{:?}", b.measures), "round {round}");
            fewer += usize::from(things.len() > 20);
        }
        assert!(fewer > 200, "only {fewer} frames had many things");
    }

    /// A second window shows the images that the first one got, and keeps them on its own.
    #[test]
    fn images_are_copied_to_the_renderer_of_another_window() {
        use alovira_core::context::Command;
        use alovira_core::paint::{Limits, Painter};
        use alovira_core::{Context, rect, vec2};

        use crate::{Gpu, Power, read_pixels};

        let Ok(gpu) = pollster::block_on(Gpu::open(&Gpu::instance(), None, Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = Viewport::new(vec2(64.0, 64.0), 1.0);
        let new = || Renderer::new(&gpu.device, &gpu.queue, format);
        let (mut first, mut second, mut without) = (new(), new(), new());
        let mut ctx = Context::default();
        let id = ctx.new_image();
        let green = [0, 255, 0, 255].repeat(16);
        first.apply(&Command::UploadImage { id, width: 4, height: 4, rgba: green });
        second.copy_images(&first);
        first.apply(&Command::RemoveImage(id));
        let mut middle = |renderer: &mut Renderer, time: f64| {
            let out = ctx.run(view, time, [], |ctx| {
                let mut painter = Painter::new(ctx.draw_list(), Limits::default());
                painter.image(rect(0.0, 0.0, 64.0, 64.0), 0.0, id);
            });
            let texture = target.create_view(&wgpu::TextureViewDescriptor::default());
            renderer.render(&texture, view, &out, &mut ctx.text);
            let pixels = read_pixels(&gpu.device, &gpu.queue, &target).expect("pixels");
            pixels[(32 * 64 + 32) * 4..][..3].to_vec()
        };
        assert_eq!(middle(&mut second, 0.1), [0, 255, 0]);
        assert_ne!(middle(&mut without, 0.2), [0, 255, 0]);
        assert_ne!(middle(&mut first, 0.3), [0, 255, 0], "it was removed there");
    }
}
