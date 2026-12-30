//! What a graphics card draws into the window.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use alovira_wgpu::{Gpu, Quality, Renderer, Stats, wgpu};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use super::window::size_of;
use super::{Error, ErrorKind};
use crate::{Options, drawable};

/// Why a frame could not be shown.
pub enum Missed {
    /// The surface no longer fits the window, and will next time.
    Stale,
    /// Nobody can see the window, or the system is busy.
    Unseen,
}

/// What draws into the window.
pub struct Picture {
    /// A phone takes it away while it shows another program.
    surface: Option<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    pub renderer: Renderer,
    /// The graphics card is gone.
    gone: Arc<AtomicBool>,
    /// How often in a row the surface was lost.
    losses: u32,
    /// The surface no longer fits the window.
    pub stale: bool,
    /// The next frame is shown even if it looks like the last one.
    pub expose: bool,
}

impl Picture {
    /// Prepares drawing into a window of this size.
    pub fn new(
        surface: wgpu::Surface<'static>,
        gpu: Gpu,
        size: PhysicalSize<u32>,
        (vsync, quality, see_through): (bool, Quality, bool),
    ) -> Result<Self, Error> {
        let (width, height) = drawable(&gpu.device, size.into());
        let mut config =
            surface.get_default_config(&gpu.adapter, width, height).ok_or_else(|| {
                let text = "the graphics card cannot draw into this window";
                Error::new(ErrorKind::GraphicsCard, text)
            })?;
        // Colors are mixed as they are, so the surface must not convert them.
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        let wanted = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];
        let known = if cfg!(target_family = "wasm") {
            // The browser would have to copy every frame of any other than its first one.
            formats.iter().copied().find(|f| wanted.contains(f))
        } else {
            wanted.into_iter().find(|f| formats.contains(f))
        };
        if let Some(f) = known {
            config.format = f;
        }
        config.present_mode =
            if vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        config.desired_maximum_frame_latency = 1;
        let mode = gpu.see_through_mode(&surface).filter(|_| see_through);
        let new = if mode.is_some() { Renderer::see_through } else { Renderer::new };
        config.alpha_mode = mode.unwrap_or(config.alpha_mode);
        let mut renderer = new(&gpu.device, &gpu.queue, config.format);
        renderer.quality = quality;
        surface.configure(&gpu.device, &config);
        let gone = Arc::default();
        let surface = Some(surface);
        Ok(Self { surface, config, gpu, renderer, gone, losses: 0, stale: false, expose: true })
    }

    /// What draws into another window with the same graphics card and the same images.
    pub fn beside(&self, window: &Arc<Window>, o: &Options) -> Result<Self, Error> {
        let gpu = self.gpu.clone();
        let surface = gpu.instance.create_surface(window.clone());
        let surface = surface.map_err(|e| Error::new(ErrorKind::GraphicsCard, e))?;
        let kind = (o.vsync, o.quality, o.see_through);
        let mut new = Self::new(surface, gpu, size_of(window), kind)?;
        new.renderer.copy_images(&self.renderer);
        new.gone = self.gone.clone();
        Ok(new)
    }

    /// Lets go of the window, which the system takes away.
    #[cfg(target_os = "android")]
    pub fn leave(&mut self) {
        self.surface = None;
    }

    /// Draws into the window that the system gave back. Returns whether that is possible.
    #[cfg(target_os = "android")]
    pub fn come_back(&mut self, window: &Arc<Window>) -> bool {
        self.surface = self.gpu.instance.create_surface(window.clone()).ok();
        self.stale = true;
        self.surface.is_some()
    }

    /// Calls `wake` when the graphics card is gone, so that a window at rest notices it too.
    pub fn watch(&self, wake: impl Fn() + Send + 'static) {
        watch(&self.gpu.device, self.gone.clone(), wake);
    }

    /// Takes the graphics card away, to test what happens then.
    #[cfg(alovira_lose_card)]
    pub fn lose_card(&self) {
        self.gpu.device.destroy();
    }

    /// Whether nothing can be drawn any more, until the graphics card is opened again.
    pub fn is_lost(&self) -> bool {
        /// A surface that is lost may come back with a new size or mode.
        const PATIENCE: u32 = 3;
        self.losses >= PATIENCE || self.gone.load(Ordering::Acquire)
    }

    /// Like [`Picture::is_lost`], and knows it for sure. Ask this before something new is made on
    /// the card, because drawing with what is made on one that is gone ends the program.
    pub fn is_lost_by_now(&self) -> bool {
        finish(&self.gpu.device);
        self.is_lost()
    }

    /// Makes the surface as large as the window.
    pub fn fit(&mut self, size: PhysicalSize<u32>) {
        let size = drawable(&self.gpu.device, size.into());
        if self.stale || (self.config.width, self.config.height) != size {
            (self.config.width, self.config.height) = size;
            if let Some(s) = &self.surface {
                s.configure(&self.gpu.device, &self.config);
            }
            (self.stale, self.expose) = (false, true);
        }
    }

    /// The texture to draw the next frame into.
    pub fn texture(&mut self) -> Result<wgpu::SurfaceTexture, Missed> {
        use wgpu::CurrentSurfaceTexture as Current;
        let Some(surface) = &self.surface else { return Err(Missed::Unseen) };
        let current = surface.get_current_texture();
        self.losses = if matches!(current, Current::Lost) { self.losses + 1 } else { 0 };
        match current {
            Current::Success(t) => Ok(t),
            Current::Suboptimal(t) => {
                self.stale = true;
                Ok(t)
            }
            Current::Outdated | Current::Lost => {
                self.stale = true;
                Err(Missed::Stale)
            }
            _ => Err(Missed::Unseen),
        }
    }

    /// Draws a frame into a picture of its own, with this many pixels for each point.
    #[cfg(feature = "mcp")]
    pub fn shoot(
        &mut self,
        look: (alovira_core::Vec2, f32),
        out: &alovira_core::context::FrameOutput,
        text: &mut alovira_core::TextEngine,
    ) -> crate::Picture {
        // The window has to show its own again.
        self.expose = true;
        crate::headless::shoot(&self.gpu, &mut self.renderer, self.config.format, look, out, text)
    }

    /// Draws the prepared frame and shows it.
    pub fn show(&mut self, texture: wgpu::SurfaceTexture, window: &Window) -> Stats {
        let view = texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let stats = self.renderer.draw(&view);
        self.expose = false;
        window.pre_present_notify();
        self.gpu.queue.present(texture);
        stats
    }
}

/// Notes in `gone` when the graphics card is lost, and calls `wake`.
fn watch(device: &wgpu::Device, gone: Arc<AtomicBool>, wake: impl Fn() + Send + 'static) {
    device.set_device_lost_callback(move |_, _| {
        gone.store(true, Ordering::Release);
        wake();
    });
}

/// Waits for what the graphics card still has to do. Before that, it may not tell that it is gone.
fn finish(device: &wgpu::Device) {
    // A card that hangs must not take the window with it.
    let timeout = Some(Duration::from_secs(1));
    // An error means that it hangs or is lost, and the latter was told by now.
    _ = device.poll(wgpu::PollType::Wait { submission_index: None, timeout });
}

#[cfg(test)]
mod tests {
    use alovira_wgpu::Power;

    use super::*;

    #[test]
    fn a_card_that_is_lost_while_it_works_is_noticed() {
        const SIZE: u64 = 16 << 20;
        let Ok(gpu) = pollster::block_on(Gpu::without_window(Power::Low)) else {
            eprintln!("skipped, there is no graphics card");
            return;
        };
        let gone = Arc::new(AtomicBool::new(false));
        watch(&gpu.device, gone.clone(), || {});
        finish(&gpu.device);
        assert!(!gone.load(Ordering::Acquire), "it is still there");

        let buffer = || {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: SIZE,
                usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let (a, b) = (buffer(), buffer());
        let mut work = gpu.device.create_command_encoder(&Default::default());
        for _ in 0..8 {
            work.copy_buffer_to_buffer(&a, 0, &b, 0, SIZE);
            work.copy_buffer_to_buffer(&b, 0, &a, 0, SIZE);
        }
        gpu.queue.submit([work.finish()]);
        gpu.device.destroy();
        finish(&gpu.device);
        assert!(gone.load(Ordering::Acquire), "it told after its work");
    }
}
