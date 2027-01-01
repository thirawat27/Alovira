//! Runs a program without a window.

#[cfg(feature = "mcp")]
use alovira_core::Vec2;
use alovira_core::context::{Command, FrameOutput, Repaint, Viewport};
use alovira_core::input::Event;
use alovira_core::paint::Op;
use alovira_core::{Color, Context, TextEngine};
use alovira_wgpu::{Gpu, Power, Quality, Renderer, Stats, read_pixels, wgpu};

use crate::time::Instant;
use crate::{Error, Program, drawable, viewport};

/// Pixels of a frame: 8 bit RGBA, row by row from the top.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Picture {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The pixels.
    pub rgba: Vec<u8>,
}

impl Picture {
    /// Color of one pixel, or `None` outside.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = (y as usize * self.width as usize + x as usize) * 4;
        self.rgba.get(at..at + 4)?.try_into().ok()
    }
}

/// Draws a frame of a window of this size, with this many pixels for each point.
#[cfg(feature = "mcp")]
pub(crate) fn shoot(
    gpu: &Gpu,
    renderer: &mut Renderer,
    format: wgpu::TextureFormat,
    (size, scale): (Vec2, f32),
    out: &FrameOutput,
    text: &mut TextEngine,
) -> Picture {
    let px = |v: f32| (v * scale).round() as u32;
    let (width, height) = drawable(&gpu.device, (px(size.x), px(size.y)));
    let target = target(gpu, format, (width, height));
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    renderer.render(&view, viewport((width, height), scale), out, text);
    let mut rgba = read_pixels(&gpu.device, &gpu.queue, &target).unwrap_or_default();
    if format == wgpu::TextureFormat::Bgra8Unorm {
        rgba.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
    }
    Picture { width, height, rgba }
}

/// A picture of at least one pixel, and no larger than the graphics card can draw.
fn target(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32)) -> wgpu::Texture {
    let (width, height) = drawable(&gpu.device, size);
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("alovira picture"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Runs a program with a simulated clock, for tests and pictures.
pub struct Headless {
    /// State of the interface.
    pub ctx: Context,
    renderer: Renderer,
    /// Commands for the window that nobody carried out.
    pub commands: Vec<Command>,
    /// What the last frame took.
    pub stats: Stats,
    gpu: Gpu,
    target: wgpu::Texture,
    viewport: Viewport,
    /// The one of the last frame, which may have had another zoom.
    shown: Viewport,
    time: f64,
    repaint: Repaint,
    /// A program was already set up.
    ready: bool,
    /// What the last frame returned.
    pub output: Option<FrameOutput>,
}

impl Headless {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    /// Prepares pictures of this size in pixels, with `scale` pixels per point.
    pub fn new(width: u32, height: u32, scale: f32) -> Result<Self, Error> {
        Self::with_opacity(width, height, scale, false)
    }

    /// Like [`Headless::new`], for pictures that are transparent where nothing is drawn. Their
    /// colors are multiplied with their opacity.
    pub fn transparent(width: u32, height: u32, scale: f32) -> Result<Self, Error> {
        let mut new = Self::with_opacity(width, height, scale, true)?;
        new.ctx.clear = Color::TRANSPARENT;
        Ok(new)
    }

    fn with_opacity(width: u32, height: u32, scale: f32, see_through: bool) -> Result<Self, Error> {
        if cfg!(target_family = "wasm") {
            let text = "a browser only draws into its page, not into pictures";
            return Err(Error::new(crate::ErrorKind::GraphicsCard, text));
        }
        // Fonts and graphics card take their time, so they start together.
        let text = std::thread::spawn(TextEngine::new);
        let gpu = pollster::block_on(Gpu::without_window(Power::Low))?;
        let text = text.join().unwrap_or_else(|_| TextEngine::new());
        let new = if see_through { Renderer::see_through } else { Renderer::new };
        let mut renderer = new(&gpu.device, &gpu.queue, Self::FORMAT);
        renderer.quality = Quality::Full;
        let target = target(&gpu, Self::FORMAT, (width, height));
        let size = (target.width(), target.height());
        Ok(Self {
            ctx: Context::new(text),
            renderer,
            commands: Vec::new(),
            stats: Stats::default(),
            gpu,
            target,
            viewport: viewport(size, scale),
            shown: viewport(size, scale),
            time: 0.0,
            repaint: Repaint::Now,
            ready: false,
            output: None,
        })
    }

    /// Changes the size, as when a window is resized.
    pub fn resize(&mut self, width: u32, height: u32, scale: f32) {
        self.target = target(&self.gpu, Self::FORMAT, (width, height));
        self.viewport = viewport((self.target.width(), self.target.height()), scale);
    }

    /// Width and height in pixels, and pixels per point.
    pub(crate) fn size(&self) -> ((u32, u32), f32) {
        ((self.target.width(), self.target.height()), self.viewport.pixels_per_point)
    }

    /// Pixels per point of the last frame, with its zoom.
    pub(crate) fn scale(&self) -> f32 {
        self.shown.pixels_per_point
    }

    /// What the next picture shows.
    pub(crate) fn viewport(&self) -> Viewport {
        self.viewport.zoomed(self.ctx.zoom())
    }

    /// Seconds since the beginning.
    #[cfg(feature = "mcp")]
    pub(crate) fn time(&self) -> f64 {
        self.time
    }

    /// The last frame with this many pixels for each point.
    #[cfg(feature = "mcp")]
    pub(crate) fn picture_at(&mut self, scale: f32) -> Picture {
        let Some(out) = &self.output else { return self.picture() };
        let (gpu, size) = (&self.gpu, self.shown.size);
        shoot(gpu, &mut self.renderer, Self::FORMAT, (size, scale), out, &mut self.ctx.text)
    }

    /// The pixels of a frame as they are behind its text.
    pub(crate) fn picture_without_text(&mut self, out: &mut FrameOutput) -> Picture {
        let whole = out.draws.clone();
        out.draws.draws.retain(|d| !matches!(d.op, Op::Text { .. }));
        let view = self.target.create_view(&wgpu::TextureViewDescriptor::default());
        let viewport = self.shown;
        self.renderer.render(&view, viewport, out, &mut self.ctx.text);
        out.draws = whole;
        self.picture()
    }

    /// Draws the frames.
    #[cfg(feature = "unstable")]
    pub fn renderer(&mut self) -> &mut Renderer {
        &mut self.renderer
    }

    /// Name of the graphics card and how it is used.
    pub fn describe(&self) -> String {
        let info = self.gpu.adapter.get_info();
        format!("{} ({})", info.name, info.backend)
    }

    /// Runs one frame `dt` seconds after the last one. Before the first frame, the program gets
    /// its [`Program::setup`], as in a window.
    pub fn step(
        &mut self,
        program: &mut impl Program,
        dt: f64,
        events: impl IntoIterator<Item = Event>,
    ) {
        if !std::mem::replace(&mut self.ready, true) {
            program.setup(&mut self.ctx);
        }
        self.time += dt;
        let start = Instant::now();
        let viewport = self.viewport();
        let out = self
            .ctx
            .run(viewport, self.time, events, |ctx| alovira_widgets::run(ctx, |ui| program.ui(ui)));
        let ui_time = start.elapsed();
        out.commands.iter().for_each(|c| self.renderer.apply(c));
        let view = self.target.create_view(&wgpu::TextureViewDescriptor::default());
        self.stats = self.renderer.render(&view, viewport, &out, &mut self.ctx.text);
        let encode_time = start.elapsed() - ui_time;
        // Waiting makes every run the same.
        _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        self.repaint = out.repaint;
        self.shown = viewport;
        let mut changed = false;
        self.renderer.take_measurements(|id, m| changed |= self.ctx.set_measurement(id, m));
        if changed {
            self.repaint = Repaint::Now;
        }
        crate::performance::record(&mut self.ctx.performance, ui_time, encode_time, dt, self.stats);
        self.commands.extend(
            out.commands
                .iter()
                .filter(|c| !matches!(c, Command::UploadImage { .. } | Command::RemoveImage(_)))
                .cloned(),
        );
        self.output = Some(out);
    }

    /// Runs frames until nothing moves any more, at most for `seconds` of simulated time.
    /// Returns whether everything came to rest.
    pub fn settle(&mut self, program: &mut impl Program, seconds: f64) -> bool {
        self.settle_in(program, seconds, 1.0 / 60.0)
    }

    /// Like [`Headless::settle`], with frames that are this many seconds apart.
    pub(crate) fn settle_in(
        &mut self,
        program: &mut impl Program,
        seconds: f64,
        frame: f64,
    ) -> bool {
        let end = self.time + seconds;
        let mut calm = 0;
        while calm < 6 {
            if self.time >= end {
                return false;
            }
            self.step(program, frame, []);
            calm = if self.repaint == Repaint::Now { 0 } else { calm + 1 };
        }
        true
    }

    /// When the program wants its next frame.
    pub fn repaint(&self) -> Repaint {
        self.repaint
    }

    /// Reads the pixels of the last frame.
    pub fn picture(&self) -> Picture {
        let (width, height) = (self.target.width(), self.target.height());
        let rgba = read_pixels(&self.gpu.device, &self.gpu.queue, &self.target);
        Picture { width, height, rgba: rgba.unwrap_or_default() }
    }
}
