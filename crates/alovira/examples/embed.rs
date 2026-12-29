//! A game with its own window and its own wgpu, and a menu made with Alovira on top. The glass of
//! the menu bends the picture of the game.
//!
//! `cargo run --release -p alovira --example embed --features unstable`

use std::error::Error;
use std::sync::Arc;
use std::time::Instant;

use alovira::context::Command;
use alovira::prelude::*;
use alovira::wgpu::{Gpu, wgpu};
use alovira::winit::application::ApplicationHandler;
use alovira::winit::dpi::LogicalSize;
use alovira::winit::event::{ElementState, WindowEvent};
use alovira::winit::event_loop::{ActiveEventLoop, EventLoop};
use alovira::winit::keyboard::{KeyCode, PhysicalKey};
use alovira::winit::window::{Window as SystemWindow, WindowId};
use alovira::{Embedded, Power, cursor_icon};

/// Hills that pass by below a moon.
const SCENE: &str = "
struct Game { size: vec2f, way: f32, height: f32, night: f32 }
@group(0) @binding(0) var<uniform> game: Game;

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, 1.0 - f32(i >> 1u) * 4.0, 0.0, 1.0);
}

fn hill(x: f32) -> f32 {
    return 0.5 * sin(x) + 0.27 * sin(2.3 * x + 1.0) + 0.12 * sin(5.1 * x + 2.0);
}

@fragment fn fragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = vec2f(at.x - 0.5 * game.size.x, 0.5 * game.size.y - at.y) / game.size.y;
    let high = mix(vec3f(0.36, 0.71, 0.74), vec3f(0.03, 0.09, 0.14), game.night);
    let low = mix(vec3f(0.98, 0.87, 0.66), vec3f(0.16, 0.36, 0.35), game.night);
    var color = mix(low, high, smoothstep(-0.2, 0.5, p.y));
    let moon = length(p - vec2f(0.45, 0.24));
    color = mix(color, vec3f(1.0, 0.97, 0.86), smoothstep(0.075, 0.072, moon));
    color += vec3f(0.22, 0.2, 0.14) * exp(-7.0 * moon);
    for (var i = 0; i < 5; i++) {
        let n = f32(i);
        let x = p.x * (3.4 - 0.45 * n) + game.way * (0.25 + 0.3 * n) + 7.0 * n;
        let top = 0.05 - 0.1 * n + 0.1 * hill(x) - 0.12 * game.height * (0.3 + 0.2 * n);
        let near = n / 4.0;
        let day = mix(vec3f(0.55, 0.74, 0.62), vec3f(0.04, 0.3, 0.23), near);
        let dark = mix(vec3f(0.12, 0.29, 0.29), vec3f(0.01, 0.06, 0.06), near);
        color = mix(color, mix(day, dark, game.night), smoothstep(0.002, -0.002, p.y - top));
    }
    return vec4f(color, 1.0);
}";

/// What the program already has: a window, a device and its own way to draw.
struct Game {
    window: Arc<SystemWindow>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// The game is drawn in here, so that glass can look at it.
    picture: wgpu::TextureView,
    ui: Embedded,
    menu: Menu,
    last: Instant,
    keys: [bool; 2],
}

struct Menu {
    open: bool,
    speed: f32,
    night: f32,
    way: f32,
    height: f32,
}

impl Default for Menu {
    fn default() -> Self {
        Self { open: true, speed: 0.6, night: 0.15, way: 0.0, height: 0.0 }
    }
}

impl Program for Menu {
    fn ui(&mut self, ui: &mut Ui) {
        let screen = ui.ctx.screen();
        Panel::new("speed", rect(20.0, 20.0, 170.0, 44.0))
            .corners(22.0)
            .padding((18.0, 12.0))
            .show(ui, |ui| ui.strong(format!("{:.0} km/h", self.speed * 300.0)));
        let menu = Rect::from_center_size(screen.center(), vec2(320.0, 290.0));
        if !self.open {
            ui.at(Id::new("open"), rect(screen.max.x - 64.0, 20.0, 44.0, 44.0), |ui| {
                self.open = ui.icon_button(Icon::Pause).clicked();
            });
            return;
        }
        Panel::new("menu", menu).corners(30.0).padding(24.0).show(ui, |ui| {
            ui.heading("Over the hills");
            ui.secondary("Speed");
            ui.slider("Speed", &mut self.speed, 0.0..=1.0);
            ui.secondary("Night");
            ui.slider("Night", &mut self.night, 0.0..=1.0);
            ui.row_right(|ui| {
                if ui.prominent_button("Fly").clicked() {
                    self.open = false;
                }
                if ui.button("Quit").clicked() {
                    ui.ctx.command(Command::Close);
                }
            });
            ui.caption("The arrow keys change the height");
        });
    }
}

impl Game {
    fn new(events: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
        let options = SystemWindow::default_attributes()
            .with_title("Over the hills")
            .with_inner_size(LogicalSize::new(960.0, 600.0));
        let window = Arc::new(events.create_window(options)?);
        // Any device will do. This is a short way to get one.
        let (instance, power) = (Gpu::quick_instance(), Power::Screen);
        let (surface, gpu) =
            pollster::block_on(Gpu::for_window(instance, window.clone(), power, None, false))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("the card cannot draw into the window")?;
        // Alovira mixes colors as they are, so the target must not convert them.
        let plain = config.format.remove_srgb_suffix();
        if surface.get_capabilities(&gpu.adapter).formats.contains(&plain) {
            config.format = plain;
        }
        // Other modes draw frames that nobody sees.
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device, &config);

        let device = &gpu.device;
        let pipeline = Self::pipeline(device, config.format);
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });
        let picture = Self::picture(&gpu, &config);
        let ui = Embedded::new(&gpu.device, &gpu.queue, config.format);
        Ok(Self {
            window,
            surface,
            config,
            pipeline,
            uniforms,
            group,
            picture,
            ui,
            gpu,
            menu: Menu::default(),
            last: Instant::now(),
            keys: [false; 2],
        })
    }

    /// What draws the hills into a target of this format.
    fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
        let code = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SCENE.into()),
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &code,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &code,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn picture(gpu: &Gpu, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        texture.create_view(&Default::default())
    }

    fn resize(&mut self) {
        let size = self.window.inner_size();
        (self.config.width, self.config.height) = (size.width.max(1), size.height.max(1));
        self.surface.configure(&self.gpu.device, &self.config);
        self.picture = Self::picture(&self.gpu, &self.config);
    }

    /// Draws the game as if there was no Alovira.
    fn draw_game(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let m = &mut self.menu;
        if !m.open {
            m.way += dt * m.speed * 2.0;
            let climb = f32::from(self.keys[0]) - f32::from(self.keys[1]);
            m.height = (m.height + climb * dt).clamp(-0.6, 1.0);
        }
        let (width, height) = (self.config.width as f32, self.config.height as f32);
        let values = [width, height, m.way, m.height, m.night, 0.0, 0.0, 0.0];
        let bytes: Vec<u8> = values.into_iter().flat_map(f32::to_ne_bytes).collect();
        self.gpu.queue.write_buffer(&self.uniforms, 0, &bytes);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.picture,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations::default(),
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.gpu.queue.submit([encoder.finish()]);
    }

    /// Draws a frame. Returns `false` when the user wants to quit.
    fn draw(&mut self) -> bool {
        let shown = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.resize();
                return true;
            }
            _ => return true,
        };
        self.draw_game();

        // All that Alovira needs: the picture of the game, and where to draw.
        self.ui.set_backdrop(Some(&self.picture));
        let target = shown.texture.create_view(&Default::default());
        let size = (self.config.width, self.config.height);
        let scale = self.window.scale_factor() as f32;
        let painted = self.ui.draw(&target, size, scale, &mut self.menu);
        self.gpu.queue.present(shown);

        self.window.set_cursor(cursor_icon(painted.cursor));
        !painted.commands.contains(&Command::Close)
    }
}

#[derive(Default)]
struct Host(Option<Game>);

impl ApplicationHandler for Host {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.0.is_some() {
            return;
        }
        match Game::new(events) {
            Ok(game) => self.0 = Some(game),
            Err(e) => {
                eprintln!("{e}");
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(game) = &mut self.0 else { return };
        // Alovira sees every event first, and tells whether it was meant for it.
        let taken = game.ui.window_event(&e, game.window.scale_factor());
        match e {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(_) => game.resize(),
            WindowEvent::RedrawRequested => {
                if !game.draw() {
                    events.exit();
                }
                game.window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                let PhysicalKey::Code(key) = event.physical_key else { return };
                match key {
                    // A key that was let go must never stay down.
                    KeyCode::ArrowUp => game.keys[0] = down && !taken,
                    KeyCode::ArrowDown => game.keys[1] = down && !taken,
                    KeyCode::Escape if down && !taken => game.menu.open = !game.menu.open,
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let events = EventLoop::new()?;
    events.run_app(&mut Host::default())?;
    Ok(())
}
