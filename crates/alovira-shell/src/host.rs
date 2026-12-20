//! Runs a program in a window.

use std::fmt;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit_winit::{Adapter, WindowEvent as AccessEvent};
use alovira_core::context::{Command, Performance, Repaint, Viewport, Waker};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Context, Cursor, Id, Rect, Theme, Ui, vec2};
use alovira_wgpu::{Gpu, Power, Quality, Renderer, Stats, wgpu};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{
    ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, StartCause, TouchPhase, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as WinitKey, NamedKey};
use winit::window::{CursorIcon, Icon, Window, WindowId};

use crate::{Options, Program, TitleBarColors, access};

/// Why a window could not be opened.
#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn error(what: &str, e: impl fmt::Display) -> Error {
    Error(format!("{what}: {e}"))
}

/// A window for a program.
///
/// ```no_run
/// # fn main() -> Result<(), alovira_shell::Error> {
/// let mut count = 0;
/// alovira_shell::App::new("Counter").size(400.0, 300.0).run(move |ui: &mut alovira_core::Ui| {
///     count += 1;
/// })
/// # }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a window only opens with `run`"]
pub struct App(Options);

impl App {
    /// A window with a title.
    pub fn new(title: impl Into<String>) -> Self {
        Self(Options { title: title.into(), ..Options::default() })
    }

    /// Size in points. Smaller screens get a smaller window.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.0.size = (width, height);
        self
    }

    /// Smallest size in points.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.0.min_size = (width, height);
        self
    }

    /// Colors, sizes and materials to start with.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.0.theme = theme;
        self
    }

    /// Whether frames wait for the screen. On unless changed.
    pub fn vsync(mut self, on: bool) -> Self {
        self.0.vsync = on;
        self
    }

    /// Which graphics card to use on machines with two. The one that saves energy unless
    /// changed.
    pub fn power(mut self, power: Power) -> Self {
        self.0.power = power;
        self
    }

    /// How much work glass may be.
    pub fn quality(mut self, quality: Quality) -> Self {
        self.0.quality = quality;
        self
    }

    /// Starts without showing the window, until [`Command::ShowWindow`].
    pub fn hidden(mut self) -> Self {
        self.0.visible = false;
        self
    }

    /// Icon of the window: 8 bit RGBA, row by row. Windows have the one of Alovira without it.
    pub fn icon(mut self, width: u32, height: u32, rgba: Vec<u8>) -> Self {
        self.0.icon = Some((width, height, rgba));
        self
    }

    /// Colors of the title bar in a light and in a dark window, on Windows 11.
    pub fn title_bar(mut self, colors: TitleBarColors) -> Self {
        self.0.title_bar = Some(colors);
        self
    }

    /// Opens the window, describes it with `ui` for every frame, and returns when it is closed.
    pub fn run(self, ui: impl FnMut(&mut Ui)) -> Result<(), Error> {
        self.run_program(ui)
    }

    /// Like [`App::run`], for a [`Program`] that also takes part in the start and the end.
    pub fn run_program(self, program: impl Program) -> Result<(), Error> {
        let events = EventLoop::<Message>::with_user_event()
            .build()
            .map_err(|e| error("no connection to the window system", e))?;
        let proxy = events.create_proxy();
        let mut ctx = Context::default();
        ctx.theme = self.0.theme.clone();
        let wake = proxy.clone();
        // It can only fail when the program is ending anyway.
        ctx.waker = Some(Waker::new(move || _ = wake.send_event(Message::Wake)));
        let trace = std::env::var_os("ALOVIRA_TRACE").and_then(|p| std::fs::File::create(p).ok());
        let mut host = Host {
            options: self.0,
            program,
            ctx,
            proxy,
            events: Vec::new(),
            open: None,
            start: Instant::now(),
            dirty: true,
            wake_at: None,
            clipboard: None,
            trace,
            failed: None,
        };
        events.run_app(&mut host).map_err(|e| error("the window system stopped", e))?;
        host.failed.map_or(Ok(()), Err)
    }
}

enum Message {
    Wake,
    Access(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for Message {
    fn from(e: accesskit_winit::Event) -> Self {
        Self::Access(e)
    }
}

/// Everything that exists while the window does. The surface has to go before the window.
struct Open {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    stale: bool,
    gpu: Gpu,
    renderer: Renderer,
    access: Adapter,
    window: Arc<Window>,
    modifiers: Modifiers,
    cursor: Cursor,
    caret: Option<Rect>,
    dark: Option<bool>,
    occluded: bool,
    last_frame: Option<Instant>,
}

struct Host<P> {
    options: Options,
    program: P,
    ctx: Context,
    proxy: EventLoopProxy<Message>,
    events: Vec<(Event, Instant)>,
    open: Option<Open>,
    start: Instant,
    /// A frame is needed.
    dirty: bool,
    wake_at: Option<Instant>,
    clipboard: Option<arboard::Clipboard>,
    trace: Option<std::fs::File>,
    failed: Option<Error>,
}

/// Icons for the title bar and the task bar. Programs without their own get the one of
/// Alovira.
fn icons(own: Option<&(u32, u32, Vec<u8>)>) -> [Option<Icon>; 2] {
    let icon = |w, h, rgba: &[u8]| Icon::from_rgba(rgba.to_vec(), w, h).ok();
    match own {
        Some((w, h, rgba)) => [icon(*w, *h, rgba), icon(*w, *h, rgba)],
        None => [
            icon(32, 32, include_bytes!("../icon/32.rgba")),
            icon(128, 128, include_bytes!("../icon/128.rgba")),
        ],
    }
}

impl<P: Program> Host<P> {
    /// How often to look for results of the graphics card while nothing else happens.
    const POLL: Duration = Duration::from_millis(8);

    fn create(&mut self, events: &ActiveEventLoop) -> Result<(), Error> {
        let o = &self.options;
        let [icon, large] = icons(o.icon.as_ref());
        let attributes = Window::default_attributes()
            .with_title(&o.title)
            .with_inner_size(LogicalSize::new(o.size.0, o.size.1))
            .with_min_inner_size(LogicalSize::new(o.min_size.0, o.min_size.1))
            .with_window_icon(icon)
            .with_visible(false);
        #[cfg(windows)]
        let attributes = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attributes.with_taskbar_icon(large)
        };
        #[cfg(not(windows))]
        drop(large);
        let window = events.create_window(attributes).map_err(|e| error("no window", e))?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        fit(&window);

        let instance = Gpu::instance();
        let surface =
            instance.create_surface(window.clone()).map_err(|e| error("no surface", e))?;
        let gpu = pollster::block_on(Gpu::open(&instance, Some(&surface), o.power))
            .map_err(|e| Error(e.to_string()))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| Error("the graphics card cannot draw into this window".into()))?;
        // Colors are mixed as they are, so the surface must not convert them.
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        let wanted = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];
        if let Some(f) = wanted.into_iter().find(|f| formats.contains(f)) {
            config.format = f;
        }
        config.present_mode =
            if o.vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        config.desired_maximum_frame_latency = 1;
        let mut renderer = Renderer::new(&gpu.device, &gpu.queue, config.format);
        renderer.quality = o.quality;

        self.program.window_created(&window);
        self.program.setup(&mut self.ctx);
        let visible = self.options.visible;
        self.open = Some(Open {
            surface,
            config,
            stale: true,
            gpu,
            renderer,
            access,
            window: window.clone(),
            modifiers: Modifiers::default(),
            cursor: Cursor::Arrow,
            caret: None,
            dark: None,
            occluded: false,
            last_frame: None,
        });
        // The first frame is ready before the window appears, so it never flashes.
        self.draw(events);
        if visible {
            window.set_visible(true);
        }
        self.dirty = true;
        Ok(())
    }

    fn push(&mut self, e: Event) {
        self.events.push((e, Instant::now()));
        self.dirty = true;
    }

    fn draw(&mut self, events: &ActiveEventLoop) {
        let Some(open) = &mut self.open else { return };
        let size = open.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if open.stale || (open.config.width, open.config.height) != (size.width, size.height) {
            (open.config.width, open.config.height) = (size.width, size.height);
            open.surface.configure(&open.gpu.device, &open.config);
            open.stale = false;
        }
        self.dirty = false;
        self.wake_at = None;
        let begin = Instant::now();
        let interval = open.last_frame.map(|t| begin - t).unwrap_or_default();

        open.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let scale = open.window.scale_factor() as f32;
        let viewport = Viewport {
            size: vec2(size.width as f32, size.height as f32) / scale,
            pixels_per_point: scale,
        };
        let time = (begin - self.start).as_secs_f64();
        let input = std::mem::take(&mut self.events);
        let cause = input.first().map(|(e, t)| (name_of(e), *t));
        let program = &mut self.program;
        let out = self.ctx.run(viewport, time, input.into_iter().map(|e| e.0), |ctx| {
            alovira_widgets::run(ctx, |ui| program.ui(ui));
        });
        let ui_time = begin.elapsed();

        if let Some(nodes) = &out.access {
            let tree = || access::tree(&self.options.title, viewport, nodes, out.focus);
            open.access.update_if_active(tree);
        }
        open.sync_caret(out.text_caret);
        out.commands.iter().for_each(|c| open.renderer.apply(c));

        let texture = match open.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => Some(t),
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                open.stale = true;
                Some(t)
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                open.stale = true;
                self.dirty = true;
                None
            }
            // Nobody can see the window, or the system is busy.
            _ => {
                self.dirty = !open.occluded && open.window.is_minimized() != Some(true);
                None
            }
        };
        if let Some(texture) = texture {
            let view = texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let stats = open.renderer.render(&view, viewport, &out, &mut self.ctx.text);
            open.window.pre_present_notify();
            open.gpu.queue.present(texture);
            let encode_time = begin.elapsed() - ui_time;
            let p = &mut self.ctx.performance;
            record(p, ui_time, encode_time, interval.as_secs_f64(), stats);
            if let Some(file) = &mut self.trace {
                trace(file, time, *p, cause);
            }
        }

        if open.cursor != out.cursor {
            open.cursor = out.cursor;
            open.window.set_cursor(match out.cursor {
                Cursor::Arrow => CursorIcon::Default,
                Cursor::Hand => CursorIcon::Pointer,
                Cursor::Grab => CursorIcon::Grab,
                Cursor::Text => CursorIcon::Text,
                Cursor::ResizeHorizontal => CursorIcon::EwResize,
                Cursor::Crosshair => CursorIcon::Crosshair,
                Cursor::Forbidden => CursorIcon::NotAllowed,
            });
        }
        open.sync_title_bar(self.ctx.theme.dark, self.options.title_bar);
        open.last_frame = (out.repaint == Repaint::Now).then_some(begin);
        match out.repaint {
            Repaint::Now => self.dirty = true,
            Repaint::After(wait) => self.wake_at = Some(begin + wait),
            Repaint::Wait => {}
        }
        for c in out.commands {
            self.command(events, c);
        }
    }

    fn command(&mut self, events: &ActiveEventLoop, c: Command) {
        let Some(open) = &self.open else { return };
        match c {
            Command::Copy(text) => {
                if let Some(c) = clipboard(&mut self.clipboard) {
                    // Another program may hold the clipboard. There is nobody to tell.
                    _ = c.set_text(text);
                }
            }
            Command::Paste => self.paste(),
            Command::OpenUrl(url) => open_url(&url),
            Command::Close => events.exit(),
            Command::HideWindow => open.window.set_visible(false),
            Command::ShowWindow => {
                open.window.set_visible(true);
                open.window.set_minimized(false);
                open.window.focus_window();
                self.dirty = true;
            }
            Command::SetTitle(title) => {
                open.window.set_title(&title);
                self.options.title = title;
            }
            _ => {}
        }
    }

    fn paste(&mut self) {
        let text = clipboard(&mut self.clipboard).and_then(|c| c.get_text().ok());
        if let Some(t) = text {
            self.push(Event::Paste(t));
        }
    }

    fn key(&mut self, e: KeyEvent) {
        if e.state != ElementState::Pressed {
            return;
        }
        let modifiers = self.open.as_ref().map(|o| o.modifiers).unwrap_or_default();
        let key = match &e.logical_key {
            WinitKey::Named(n) => named(*n),
            WinitKey::Character(s) => s.chars().next().map(|c| Key::Char(c.to_ascii_lowercase())),
            _ => None,
        };
        // Layouts without Latin letters still have the usual shortcuts, by the place of the
        // key: on a Thai keyboard the C key types another letter.
        let key = match key {
            Some(Key::Char(c)) if modifiers.command && !c.is_ascii() => latin(&e).or(key),
            other => other,
        };
        if modifiers.command && key == Some(Key::Char('v')) {
            self.paste();
            return;
        }
        if let Some(k) = key {
            self.push(Event::Key(k));
        }
        // AltGr is reported as Control and Alt together, and does type text.
        let shortcut = modifiers.command && !modifiers.alt;
        if let Some(t) = e.text.filter(|t| !shortcut && t.chars().any(|c| !c.is_control())) {
            self.push(Event::Text(t.to_string()));
        }
    }

    fn access(&mut self, e: AccessEvent) {
        self.dirty = true;
        match e {
            AccessEvent::InitialTreeRequested => self.ctx.set_accessibility(true),
            AccessEvent::AccessibilityDeactivated => self.ctx.set_accessibility(false),
            AccessEvent::ActionRequested(r) => {
                if let Some((id, what)) = access::request(r) {
                    self.ctx.access_request(Id::from_value(id), what);
                }
            }
        }
    }
}

impl Open {
    fn sync_caret(&mut self, caret: Option<Rect>) {
        if caret == self.caret {
            return;
        }
        if caret.is_some() != self.caret.is_some() {
            self.window.set_ime_allowed(caret.is_some());
        }
        if let Some(r) = caret {
            self.window.set_ime_cursor_area(
                LogicalPosition::new(r.min.x, r.min.y),
                LogicalSize::new(r.width().max(1.0), r.height().max(1.0)),
            );
        }
        self.caret = caret;
    }

    fn sync_title_bar(&mut self, dark: bool, colors: Option<TitleBarColors>) {
        if self.dark == Some(dark) {
            return;
        }
        self.dark = Some(dark);
        let theme = if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light };
        self.window.set_theme(Some(theme));
        #[cfg(windows)]
        if let Some(colors) = colors {
            use winit::platform::windows::{Color, WindowExtWindows};
            let c = colors[usize::from(dark)].to_array().map(|v| (v * 255.0).round() as u8);
            self.window.set_title_background_color(Some(Color::from_rgb(c[0], c[1], c[2])));
            let text = if dark { 255 } else { 0 };
            self.window.set_title_text_color(Color::from_rgb(text, text, text));
        }
        #[cfg(not(windows))]
        let _ = colors;
    }
}

impl<P: Program> ApplicationHandler<Message> for Host<P> {
    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. })
            && self.wake_at.is_some_and(|t| t <= Instant::now())
        {
            self.dirty = true;
        }
    }

    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_none()
            && let Err(e) = self.create(events)
        {
            self.failed = Some(e);
            events.exit();
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, m: Message) {
        match m {
            Message::Wake => self.dirty = true,
            Message::Access(e) => self.access(e.window_event),
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(open) = &mut self.open else { return };
        open.access.process_event(&open.window, &e);
        let scale = open.window.scale_factor();
        let at = |p: PhysicalPosition<f64>| vec2((p.x / scale) as f32, (p.y / scale) as f32);
        match e {
            WindowEvent::RedrawRequested => self.draw(events),
            WindowEvent::CloseRequested => {
                self.dirty = true;
                if self.program.close_requested(&mut self.ctx) {
                    events.exit();
                }
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.dirty = true,
            WindowEvent::Occluded(hidden) => {
                open.occluded = hidden;
                self.dirty |= !hidden;
            }
            WindowEvent::ThemeChanged(_) => self.dirty = true,
            WindowEvent::CursorMoved { position, .. } => {
                self.push(Event::PointerMoved(at(position)));
            }
            WindowEvent::CursorLeft { .. } => self.push(Event::PointerLeft),
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => self.push(Event::PointerDown),
                (MouseButton::Left, ElementState::Released) => self.push(Event::PointerUp),
                (MouseButton::Right, ElementState::Pressed) => self.push(Event::SecondaryClick),
                _ => {}
            },
            WindowEvent::Touch(t) => {
                self.push(Event::PointerMoved(at(t.location)));
                match t.phase {
                    TouchPhase::Started => self.push(Event::PointerDown),
                    TouchPhase::Moved => {}
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.push(Event::PointerUp);
                        self.push(Event::PointerLeft);
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(x, y) => vec2(x, y) * 56.0,
                    MouseScrollDelta::PixelDelta(p) => at(p),
                };
                self.push(Event::Scroll(d));
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                let command =
                    if cfg!(target_os = "macos") { s.super_key() } else { s.control_key() };
                let m = Modifiers {
                    shift: s.shift_key(),
                    ctrl: s.control_key(),
                    alt: s.alt_key(),
                    command,
                };
                open.modifiers = m;
                self.push(Event::Modifiers(m));
            }
            WindowEvent::KeyboardInput { event, .. } => self.key(event),
            WindowEvent::Ime(Ime::Preedit(text, caret)) => {
                self.push(Event::Compose(text, caret.map(|c| c.1)));
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.push(Event::Compose(String::new(), None));
                self.push(Event::Text(text));
            }
            WindowEvent::Focused(on) => self.push(Event::Focus(on)),
            WindowEvent::DroppedFile(path) => self.push(Event::FileDropped(path)),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let Some(open) = &mut self.open else { return };
        if !self.dirty && open.renderer.is_measuring() {
            open.renderer.take_measurements(|id, m| self.dirty |= self.ctx.set_measurement(id, m));
        }
        if self.dirty && !open.occluded {
            open.window.request_redraw();
        }
        let poll =
            (!self.dirty && open.renderer.is_measuring()).then(|| Instant::now() + Self::POLL);
        events.set_control_flow(match [poll, self.wake_at].into_iter().flatten().min() {
            Some(t) => ControlFlow::WaitUntil(t),
            None => ControlFlow::Wait,
        });
    }
}

/// Shrinks the window to the screen if needed and puts it in the middle, a little above the
/// center.
fn fit(window: &Window) {
    let Some(m) = window.current_monitor().or_else(|| window.primary_monitor()) else { return };
    let (screen, corner) = (m.size(), m.position());
    // Room for the title bar and the task bar.
    let reserve = (96.0 * m.scale_factor()) as u32;
    let size = window.inner_size();
    let w = size.width.min(screen.width.saturating_sub(reserve / 4));
    let h = size.height.min(screen.height.saturating_sub(reserve));
    if (w, h) != (size.width, size.height) && w > 0 && h > 0 {
        _ = window.request_inner_size(PhysicalSize::new(w, h));
    }
    let x = corner.x + (screen.width.saturating_sub(w) / 2) as i32;
    let y = corner.y + (screen.height.saturating_sub(h + reserve / 2) / 3) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

/// Updates the numbers about the last frames.
pub(crate) fn record(p: &mut Performance, ui: Duration, encode: Duration, interval: f64, s: Stats) {
    let ms = |d: Duration| d.as_secs_f32() * 1000.0;
    let smooth = |old: f32, new: f32| if old == 0.0 { new } else { old * 0.9 + new * 0.1 };
    let interval = interval as f32 * 1000.0;
    *p = Performance {
        ui_ms: smooth(p.ui_ms, ms(ui)),
        encode_ms: smooth(p.encode_ms, ms(encode)),
        gpu_ms: s.gpu_ms,
        interval_ms: if interval == 0.0 { 0.0 } else { smooth(p.interval_ms, interval) },
        passes: s.passes,
        shapes: s.shapes,
        glass: s.glass,
        redrawn: s.redrawn,
        thrift: s.thrift,
    };
}

fn trace(
    file: &mut std::fs::File,
    time: f64,
    p: Performance,
    cause: Option<(&'static str, Instant)>,
) {
    let gpu = p.gpu_ms.map_or("-".into(), |v| format!("{v:.2}"));
    let cause = cause.map_or(String::new(), |(name, t)| {
        format!(", {name} to present {:.1} ms", t.elapsed().as_secs_f32() * 1000.0)
    });
    // Tracing must not stop the program, not even when the disk is full.
    _ = writeln!(
        file,
        "t={time:.3} ui {:.2} encode {:.2} gpu {gpu} interval {:.1} ms, {} passes, {} kpx{cause}",
        p.ui_ms,
        p.encode_ms,
        p.interval_ms,
        p.passes,
        p.redrawn / 1000
    );
}

fn name_of(e: &Event) -> &'static str {
    match e {
        Event::PointerDown => "press",
        Event::PointerUp => "release",
        Event::PointerMoved(_) => "move",
        Event::Scroll(_) => "scroll",
        Event::Key(_) => "key",
        _ => "input",
    }
}

fn clipboard(slot: &mut Option<arboard::Clipboard>) -> Option<&mut arboard::Clipboard> {
    if slot.is_none() {
        *slot = arboard::Clipboard::new().ok();
    }
    slot.as_mut()
}

/// Opens web addresses only: the text may come from outside of the program.
fn open_url(url: &str) {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return;
    }
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // The address is one argument and never seen by a shell.
    if let Ok(mut child) = std::process::Command::new(opener).arg(url).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

fn named(k: NamedKey) -> Option<Key> {
    Some(match k {
        NamedKey::Enter => Key::Enter,
        NamedKey::Escape => Key::Escape,
        NamedKey::Tab => Key::Tab,
        NamedKey::Space => Key::Space,
        NamedKey::Backspace => Key::Backspace,
        NamedKey::Delete => Key::Delete,
        NamedKey::ArrowLeft => Key::Left,
        NamedKey::ArrowRight => Key::Right,
        NamedKey::ArrowUp => Key::Up,
        NamedKey::ArrowDown => Key::Down,
        NamedKey::Home => Key::Home,
        NamedKey::End => Key::End,
        NamedKey::PageUp => Key::PageUp,
        NamedKey::PageDown => Key::PageDown,
        _ => return None,
    })
}

fn latin(e: &KeyEvent) -> Option<Key> {
    use winit::keyboard::{KeyCode, PhysicalKey};
    let PhysicalKey::Code(code) = e.physical_key else { return None };
    let letters = [
        (KeyCode::KeyA, 'a'),
        (KeyCode::KeyC, 'c'),
        (KeyCode::KeyF, 'f'),
        (KeyCode::KeyN, 'n'),
        (KeyCode::KeyO, 'o'),
        (KeyCode::KeyP, 'p'),
        (KeyCode::KeyQ, 'q'),
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyV, 'v'),
        (KeyCode::KeyW, 'w'),
        (KeyCode::KeyX, 'x'),
        (KeyCode::KeyY, 'y'),
        (KeyCode::KeyZ, 'z'),
    ];
    letters.iter().find(|l| l.0 == code).map(|l| Key::Char(l.1))
}
