//! Runs a program in a window.

use std::fmt;
use std::io::Write;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use accesskit_winit::{Adapter, WindowEvent as AccessEvent};
use alovira_core::context::{Command, FrameOutput, Performance, Repaint, Viewport, Waker};
use alovira_core::input::Event;
use alovira_core::{Color, Context, Cursor, Id, Rect, TextEngine, Theme, Ui, vec2};
use alovira_wgpu::{Card, Gpu, Power, Quality, Renderer, Stats, wgpu};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Icon, ResizeDirection, Window, WindowId, WindowLevel};

use crate::events::{Translator, at, clipboard, cursor_icon, open_url};
use crate::{Options, Place, Program, TitleBarColors, access, display};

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
        let (w, h) = self.0.min_size;
        self.0.min_size = (w.min(width), h.min(height));
        self
    }

    /// Smallest size in points.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.0.min_size = (width, height);
        self
    }

    /// Colors, sizes and materials to start with.
    ///
    /// On Windows the window appears in the color of this theme before its first frame is ready. A
    /// theme that is set later, for example in [`Program::setup`], comes too late for that.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.0.theme = theme;
        self
    }

    /// Whether frames wait for the screen. On unless changed.
    pub fn vsync(mut self, on: bool) -> Self {
        self.0.vsync = on;
        self
    }

    /// Which graphics card to use on machines with two. The one that the screen is connected to
    /// unless changed.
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

    /// Place on the screen in points, from its top left corner. Negative numbers count from the
    /// right and the bottom edge. The window goes to the middle without it.
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.0.position = Place::Corner(x, y);
        self
    }

    /// Puts the window in the middle of the upper edge of the screen, this many points below it.
    pub fn top_center(mut self, y: f32) -> Self {
        self.0.position = Place::Top(y);
        self
    }

    /// Lets clicks go to whatever lies below the window wherever no widget is. With
    /// [`App::floating`], only what can be seen is in the way of the user. On Windows; elsewhere
    /// the whole window takes the clicks.
    pub fn click_through_gaps(mut self) -> Self {
        self.0.gaps = true;
        self
    }

    /// Keeps the user from changing the size.
    pub fn fixed_size(mut self) -> Self {
        self.0.resizable = false;
        self
    }

    /// Leaves out the title bar and the border of the system. The edges still change the size.
    /// `TitleBar` or `ui.window_handle` let the user move the window.
    pub fn frameless(mut self) -> Self {
        self.0.frameless = true;
        self
    }

    /// Shows the desktop wherever the program draws nothing, and through glass. Where the
    /// system cannot do that, the window is opaque.
    pub fn transparent(mut self) -> Self {
        self.0.see_through = true;
        self
    }

    /// Like [`App::transparent`], with the desktop blurred, on Windows 11, macOS and some Linux
    /// desktops.
    pub fn frosted(mut self) -> Self {
        (self.0.see_through, self.0.frosted) = (true, true);
        self
    }

    /// Keeps the window above all others.
    pub fn always_on_top(mut self) -> Self {
        self.0.on_top = true;
        self
    }

    /// Keeps the window out of the task bar, where the system can.
    pub fn skip_task_bar(mut self) -> Self {
        self.0.in_task_bar = false;
        self
    }

    /// A widget that floats over the desktop: transparent, without a frame, above all other
    /// windows and not in the task bar.
    pub fn floating(self) -> Self {
        self.frameless().transparent().always_on_top().skip_task_bar()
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
        // These take long and need no window, so they run beside its creation.
        let fonts = std::thread::spawn(TextEngine::new);
        let instance = std::thread::spawn(Gpu::quick_instance);
        let events = EventLoop::<Message>::with_user_event()
            .build()
            .map_err(|e| error("no connection to the window system", e))?;
        let proxy = events.create_proxy();
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        ctx.theme = self.0.theme.clone();
        if self.0.see_through {
            ctx.clear = Color::TRANSPARENT;
        }
        let wake = proxy.clone();
        // It can only fail when the program is ending anyway.
        ctx.waker = Some(Waker::new(move || _ = wake.send_event(Message::Wake)));
        let trace = std::env::var_os("ALOVIRA_TRACE").and_then(|p| std::fs::File::create(p).ok());
        let mut host = Host {
            options: self.0,
            program,
            ctx,
            loading: Some((fonts, instance)),
            proxy,
            events: Vec::new(),
            instance: None,
            window: None,
            early: Vec::new(),
            first: None,
            open: None,
            start: Instant::now(),
            dirty: true,
            wake_at: None,
            rest_until: None,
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
    /// The graphics card is open, or `None` when that went wrong.
    Ready(Option<Box<Picture>>),
}

impl From<accesskit_winit::Event> for Message {
    fn from(e: accesskit_winit::Event) -> Self {
        Self::Access(e)
    }
}

/// What draws into the window.
struct Picture {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: Renderer,
}

impl Picture {
    /// Prepares drawing into a window of this size.
    fn new(
        surface: wgpu::Surface<'static>,
        gpu: Gpu,
        size: PhysicalSize<u32>,
        (vsync, quality, see_through): (bool, Quality, bool),
    ) -> Result<Self, Error> {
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
            if vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
        config.desired_maximum_frame_latency = 1;
        let mode = gpu.see_through_mode(&surface).filter(|_| see_through);
        let new = if mode.is_some() { Renderer::see_through } else { Renderer::new };
        config.alpha_mode = mode.unwrap_or(config.alpha_mode);
        let mut renderer = new(&gpu.device, &gpu.queue, config.format);
        renderer.quality = quality;
        surface.configure(&gpu.device, &config);
        Ok(Self { surface, config, gpu, renderer })
    }
}

/// A frame that was described and not drawn yet.
struct Frame {
    viewport: Viewport,
    out: FrameOutput,
    begin: Instant,
    ui_time: Duration,
    cause: Option<(&'static str, Instant)>,
}

/// Everything that exists while the window does. The surface has to go before the window.
struct Open {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    stale: bool,
    /// The next frame is shown even if it looks like the last one.
    expose: bool,
    gpu: Gpu,
    renderer: Renderer,
    access: Adapter,
    window: Arc<Window>,
    translator: Translator,
    cursor: Cursor,
    caret: Option<Rect>,
    dark: Option<bool>,
    occluded: bool,
    /// The pointer is over a gap between the widgets, and the window lets it through.
    in_gap: bool,
    /// The edge below the pointer, when the system has none to pull.
    edge: Option<ResizeDirection>,
    last_frame: Option<Instant>,
}

struct Host<P> {
    options: Options,
    program: P,
    ctx: Context,
    /// What is prepared on other threads until the window opens.
    loading: Option<(JoinHandle<TextEngine>, JoinHandle<wgpu::Instance>)>,
    proxy: EventLoopProxy<Message>,
    events: Vec<(Event, Instant)>,
    /// What looks for a graphics card when that does not happen beside the rest.
    instance: Option<wgpu::Instance>,
    /// The window while its graphics card opens.
    window: Option<(Arc<Window>, Adapter)>,
    /// What happened to the window while its graphics card opened.
    early: Vec<WindowEvent>,
    /// The first frame, described while the graphics card opens.
    first: Option<Frame>,
    open: Option<Open>,
    start: Instant,
    /// A frame is needed.
    dirty: bool,
    wake_at: Option<Instant>,
    /// No frame before this. Frames that are not shown do not wait for the screen, and would
    /// follow each other as fast as the processor can.
    rest_until: Option<Instant>,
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

    /// How often to look for the pointer while it is over a gap. The system does not report it
    /// to a window that lets it through.
    const WATCH: Duration = Duration::from_millis(16);

    /// Lets the pointer through where no widget is, and takes it back over widgets. Outside of
    /// the window nothing has to be watched, because the system tells when it enters.
    fn watch_gaps(&mut self) {
        let Some(open) = self.open.as_mut().filter(|_| self.options.gaps) else { return };
        let place = display::pointer().zip(open.window.inner_position().ok());
        let Some((pointer, corner)) = place else { return };
        let (size, scale) = (open.window.inner_size(), open.window.scale_factor());
        let p =
            PhysicalPosition::new(f64::from(pointer.0 - corner.x), f64::from(pointer.1 - corner.y));
        let inside =
            p.x >= 0.0 && p.y >= 0.0 && p.x < f64::from(size.width) && p.y < f64::from(size.height);
        let busy = self.ctx.input.down || !self.events.is_empty();
        let gap = inside && !busy && !self.ctx.is_widget_at(at(p, scale));
        if gap != open.in_gap && open.window.set_cursor_hittest(!gap).is_ok() {
            open.in_gap = gap;
            self.push(if gap || !inside {
                Event::PointerLeft
            } else {
                Event::PointerMoved(at(p, scale))
            });
        }
    }

    fn create(&mut self, events: &ActiveEventLoop) -> Result<(), Error> {
        let o = &self.options;
        let [icon, large] = icons(o.icon.as_ref());
        let attributes = Window::default_attributes()
            .with_title(&o.title)
            .with_inner_size(LogicalSize::new(o.size.0, o.size.1))
            .with_min_inner_size(LogicalSize::new(o.min_size.0, o.min_size.1))
            .with_window_icon(icon)
            .with_resizable(o.resizable)
            .with_decorations(!o.frameless)
            .with_transparent(o.see_through)
            .with_blur(o.frosted)
            .with_window_level(level(o.on_top))
            .with_visible(false);
        #[cfg(windows)]
        let attributes = {
            use winit::platform::windows::{
                BackdropType, CornerPreference, WindowAttributesExtWindows,
            };
            let attributes = attributes
                .with_taskbar_icon(large)
                .with_skip_taskbar(!o.in_task_bar)
                // The usual bitmap behind the window would hide the desktop.
                .with_no_redirection_bitmap(o.see_through)
                .with_undecorated_shadow(!o.see_through || o.frosted);
            if o.frosted {
                attributes
                    .with_system_backdrop(BackdropType::TransientWindow)
                    .with_corner_preference(CornerPreference::Round)
            } else {
                attributes
            }
        };
        #[cfg(not(windows))]
        let _ = large;
        let window = events.create_window(attributes).map_err(|e| error("no window", e))?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        fit(&window, o.position);
        self.program.window_created(&window);

        // Drivers for Windows take most of a second. The window already appears in its color.
        if cfg!(windows) && o.visible && !o.see_through {
            self.ctx.follow_theme();
            set_title_bar(&window, self.ctx.theme.dark, o.title_bar);
            window.set_visible(true);
            display::fill(&window, bytes(self.ctx.clear));
        }

        let (fonts, instance) =
            self.loading.take().map_or((None, None), |(f, i)| (Some(f), i.join().ok()));
        let instance = instance.unwrap_or_else(Gpu::instance);
        let size = window.inner_size();
        let (power, card) = (o.power, card_of(&window));
        let kind = (o.vsync, o.quality, o.see_through);
        self.window = Some((window.clone(), access));

        // Drivers for Windows take hundreds of milliseconds to connect a card to a window. The
        // first frame is described in the meantime. Nothing here waits for the other thread,
        // because the driver may send messages to the window, which this one has to answer. A
        // see-through window may need a second surface, and only this thread can create those.
        let surface = (cfg!(windows) && !o.see_through)
            .then(|| instance.create_surface(window.clone()).ok())
            .flatten();
        let beside = surface.is_some();
        self.instance = (!beside).then(|| instance.clone());
        if let Some(surface) = surface {
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                let open = || {
                    let open = Gpu::for_surface(&instance, &surface, power, card);
                    let gpu = pollster::block_on(open).ok()?;
                    Picture::new(surface, gpu, size, kind).ok()
                };
                let picture = std::panic::catch_unwind(AssertUnwindSafe(open)).ok().flatten();
                // It can only fail when the program is ending anyway.
                _ = proxy.send_event(Message::Ready(picture.map(Box::new)));
            });
        }

        self.ctx.text = fonts.and_then(|f| f.join().ok()).unwrap_or_default();
        self.program.setup(&mut self.ctx);
        self.first = self.describe(&window, Instant::now());
        if beside { Ok(()) } else { self.show(events, None) }
    }

    /// Shows the window with its first frame. Opens the graphics card when there is no picture
    /// yet.
    fn show(
        &mut self,
        events: &ActiveEventLoop,
        picture: Option<Box<Picture>>,
    ) -> Result<(), Error> {
        let Some((window, access)) = self.window.take() else { return Ok(()) };
        let o = &self.options;
        let Picture { surface, config, gpu, renderer } = match picture {
            Some(p) => *p,
            None => {
                let instance = self.instance.take().unwrap_or_else(Gpu::instance);
                let card = card_of(&window);
                let open = Gpu::for_window(instance, window.clone(), o.power, card, o.see_through);
                let (surface, gpu) = pollster::block_on(open).map_err(|e| Error(e.to_string()))?;
                let kind = (o.vsync, o.quality, o.see_through);
                Picture::new(surface, gpu, window.inner_size(), kind)?
            }
        };
        let visible = o.visible;
        self.open = Some(Open {
            surface,
            config,
            stale: false,
            expose: true,
            gpu,
            renderer,
            access,
            window: window.clone(),
            translator: Translator::default(),
            cursor: Cursor::Arrow,
            caret: None,
            dark: None,
            occluded: false,
            in_gap: false,
            edge: None,
            last_frame: None,
        });
        // Where the window does not appear early, its first frame is ready before it does.
        self.draw(events);
        if visible {
            window.set_visible(true);
        }
        for e in std::mem::take(&mut self.early) {
            self.window_event(events, window.id(), e);
        }
        self.dirty = true;
        Ok(())
    }

    fn push(&mut self, e: Event) {
        self.events.push((e, Instant::now()));
        self.dirty = true;
    }

    /// Runs the program for the next frame. `None` when the window has no size.
    fn describe(&mut self, window: &Window, begin: Instant) -> Option<Frame> {
        let viewport = viewport_of(window)?;
        self.dirty = false;
        self.wake_at = None;
        self.rest_until = None;
        let time = (begin - self.start).as_secs_f64();
        let input = std::mem::take(&mut self.events);
        let cause = input.first().map(|(e, t)| (name_of(e), *t));
        let program = &mut self.program;
        let out = self.ctx.run(viewport, time, input.into_iter().map(|e| e.0), |ctx| {
            alovira_widgets::run(ctx, |ui| program.ui(ui));
        });
        Some(Frame { viewport, out, begin, ui_time: begin.elapsed(), cause })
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
            open.expose = true;
        }
        open.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let window = open.window.clone();
        let now = Instant::now();
        let first = self.first.take().map(|f| {
            // The time until the window appears does not count for what moves in it.
            self.start += now - f.begin;
            Frame { begin: now, ..f }
        });
        let frame = match first {
            // The window changed in the meantime. What the program asked for still counts.
            Some(mut old) if Some(old.viewport) != viewport_of(&window) => {
                self.describe(&window, now).map(|mut new| {
                    old.out.commands.append(&mut new.out.commands);
                    new.out.commands = old.out.commands;
                    new
                })
            }
            Some(first) => Some(first),
            None => self.describe(&window, now),
        };
        let Some(frame) = frame else { return };
        let Frame { viewport, out, begin, ui_time, cause } = frame;
        let Some(open) = &mut self.open else { return };
        let interval = open.last_frame.map(|t| begin - t).unwrap_or_default();
        let encoding = Instant::now();

        if let Some(nodes) = &out.access {
            let tree = || access::tree(&self.options.title, viewport, nodes, out.focus);
            open.access.update_if_active(tree);
        }
        open.sync_caret(out.text_caret);
        out.commands.iter().for_each(|c| open.renderer.apply(c));

        // The window keeps its picture, so one that looks the same is not sent again.
        let changed = open.renderer.prepare(viewport, &out, &mut self.ctx.text) || open.expose;
        if !changed {
            self.rest_until = Some(begin + open.frame_time());
        }
        let texture = match changed.then(|| open.surface.get_current_texture()) {
            None => None,
            Some(shown) => match shown {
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
                    self.rest_until = Some(begin + open.frame_time());
                    None
                }
            },
        };
        if let Some(texture) = texture {
            let view = texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let stats = open.renderer.draw(&view);
            open.expose = false;
            open.window.pre_present_notify();
            open.gpu.queue.present(texture);
            let encode_time = encoding.elapsed();
            let p = &mut self.ctx.performance;
            record(p, ui_time, encode_time, interval.as_secs_f64(), stats);
            if let Some(file) = &mut self.trace {
                trace(file, (begin - self.start).as_secs_f64(), *p, cause);
            }
        }

        let cursor = open.edge.map_or(out.cursor, edge_cursor);
        if open.cursor != cursor {
            open.cursor = cursor;
            open.window.set_cursor(cursor_icon(cursor));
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
            Command::DragWindow => {
                if open.window.drag_window().is_ok() {
                    // The system keeps the end of the drag to itself.
                    self.push(Event::PointerUp);
                }
            }
            Command::Minimize => open.window.set_minimized(true),
            Command::ToggleMaximized => {
                open.window.set_maximized(!open.window.is_maximized());
            }
            Command::KeepOnTop(on) => open.window.set_window_level(level(on)),
            Command::ClickThrough(on) => {
                // Systems without this leave the window as it is.
                _ = open.window.set_cursor_hittest(!on);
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
    /// Time between two pictures of the screen.
    fn frame_time(&self) -> Duration {
        let rate = self.window.current_monitor().and_then(|m| m.refresh_rate_millihertz());
        Duration::from_secs_f64(1000.0 / f64::from(rate.unwrap_or(60_000).clamp(24_000, 1_000_000)))
    }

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
        set_title_bar(&self.window, dark, colors);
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
            && self.window.is_none()
            && let Err(e) = self.create(events)
        {
            self.failed = Some(e);
            events.exit();
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, m: Message) {
        match m {
            Message::Wake => self.dirty = true,
            Message::Access(e) => self.access(e.window_event),
            Message::Ready(picture) => {
                if let Err(e) = self.show(events, picture) {
                    self.failed = Some(e);
                    events.exit();
                }
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(open) = &mut self.open else {
            if matches!(e, WindowEvent::CloseRequested)
                && self.program.close_requested(&mut self.ctx)
            {
                events.exit();
            }
            match e {
                WindowEvent::RedrawRequested | WindowEvent::Resized(_) => {
                    if let Some((window, _)) = &self.window
                        && self.options.visible
                        && !self.options.see_through
                    {
                        display::fill(window, bytes(self.ctx.clear));
                    }
                }
                // What these ask for happens anyway.
                WindowEvent::CloseRequested | WindowEvent::ScaleFactorChanged { .. } => {}
                e => self.early.push(e),
            }
            return;
        };
        open.access.process_event(&open.window, &e);
        let scale = open.window.scale_factor();
        match e {
            WindowEvent::RedrawRequested => self.draw(events),
            WindowEvent::CloseRequested => {
                self.dirty = true;
                if self.program.close_requested(&mut self.ctx) {
                    events.exit();
                }
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                (self.dirty, open.expose) = (true, true);
            }
            WindowEvent::Occluded(hidden) => {
                (open.occluded, open.expose) = (hidden, true);
                self.dirty |= !hidden;
            }
            WindowEvent::ThemeChanged(_) => self.dirty = true,
            WindowEvent::CursorMoved { position, .. } => {
                let free = self.options.frameless && self.options.resizable;
                if free && !open.window.is_maximized() {
                    open.edge = edge_at(position, open.window.inner_size(), 6.0 * scale);
                }
                self.push(Event::PointerMoved(at(position, scale)));
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } if open.edge.is_some() => {
                if let Some(edge) = open.edge {
                    // It fails where windows cannot be resized like this. The press is lost then.
                    _ = open.window.drag_resize_window(edge);
                }
            }
            e => {
                open.expose |= matches!(e, WindowEvent::Focused(_));
                let (mut new, now) = (Vec::new(), Instant::now());
                let pasted = open.translator.translate(&e, scale, |e| new.push((e, now)));
                self.dirty |= !new.is_empty();
                self.events.append(&mut new);
                if pasted {
                    self.paste();
                }
            }
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.watch_gaps();
        let Some(open) = &mut self.open else { return };
        if !self.dirty && open.renderer.is_measuring() {
            open.renderer.take_measurements(|id, m| self.dirty |= self.ctx.set_measurement(id, m));
        }
        let rest = self.rest_until.filter(|t| self.dirty && *t > Instant::now());
        if self.dirty && !open.occluded && rest.is_none() {
            open.window.request_redraw();
        }
        let poll =
            (!self.dirty && open.renderer.is_measuring()).then(|| Instant::now() + Self::POLL);
        let gap = open.in_gap.then(|| Instant::now() + Self::WATCH);
        events.set_control_flow(
            match [poll, self.wake_at, rest, gap].into_iter().flatten().min() {
                Some(t) => ControlFlow::WaitUntil(t),
                None => ControlFlow::Wait,
            },
        );
    }
}

fn level(on_top: bool) -> WindowLevel {
    if on_top { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal }
}

/// Finds the edge or corner of a window within `reach` pixels of a point.
fn edge_at(
    p: PhysicalPosition<f64>,
    size: PhysicalSize<u32>,
    reach: f64,
) -> Option<ResizeDirection> {
    let (w, h) = (f64::from(size.width), f64::from(size.height));
    if p.x.min(p.y).min(w - p.x).min(h - p.y) >= reach {
        return None;
    }
    // Corners reach further along the edges, so they are easy to hit.
    let corner = 2.5 * reach;
    let (left, right) = (p.x < corner, w - p.x < corner);
    let (top, bottom) = (p.y < corner, h - p.y < corner);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::West,
        (_, true, ..) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        _ => ResizeDirection::South,
    })
}

fn edge_cursor(edge: ResizeDirection) -> Cursor {
    match edge {
        ResizeDirection::East | ResizeDirection::West => Cursor::ResizeHorizontal,
        ResizeDirection::North | ResizeDirection::South => Cursor::ResizeVertical,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => Cursor::ResizeDiagonal,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => Cursor::ResizeAntiDiagonal,
    }
}

/// Colors of the title bar, where the system can change them.
fn set_title_bar(window: &Window, dark: bool, colors: Option<TitleBarColors>) {
    let theme = if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light };
    window.set_theme(Some(theme));
    #[cfg(windows)]
    if let Some(colors) = colors {
        use winit::platform::windows::{Color, WindowExtWindows};
        let [r, g, b] = bytes(colors[usize::from(dark)]);
        window.set_title_background_color(Some(Color::from_rgb(r, g, b)));
        let text = if dark { 255 } else { 0 };
        window.set_title_text_color(Color::from_rgb(text, text, text));
    }
    #[cfg(not(windows))]
    let _ = colors;
}

/// A color without its opacity.
fn bytes(c: Color) -> [u8; 3] {
    let [r, g, b, _] = c.to_array().map(|v| (v * 255.0).round() as u8);
    [r, g, b]
}

/// What a window shows. `None` when it has no size.
fn viewport_of(window: &Window) -> Option<Viewport> {
    let (size, scale) = (window.inner_size(), window.scale_factor() as f32);
    (size.width > 0 && size.height > 0).then(|| Viewport {
        size: vec2(size.width as f32, size.height as f32) / scale,
        pixels_per_point: scale,
    })
}

/// The card that the screen of a window is connected to.
fn card_of(window: &Window) -> Option<Card> {
    let screen = window.current_monitor().or_else(|| window.primary_monitor());
    screen.and_then(|s| display::card_of(&s))
}

/// Shrinks the window to the screen if needed and puts it in the given place, or in the middle,
/// a little above the center.
fn fit(window: &Window, place: Place) {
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
    let (x, y) = match place {
        Place::Top(y) => (
            (screen.width.saturating_sub(window.outer_size().width) / 2) as i32,
            (f64::from(y) * m.scale_factor()).round() as i32,
        ),
        Place::Center => (
            (screen.width.saturating_sub(w) / 2) as i32,
            (screen.height.saturating_sub(h + reserve / 2) / 3) as i32,
        ),
        Place::Corner(x, y) => {
            let outer = window.outer_size();
            let from = |v: f32, screen: u32, size: u32| {
                let v = (f64::from(v) * m.scale_factor()).round() as i32;
                if v.is_negative() { screen as i32 - size as i32 + v } else { v }
            };
            (from(x, screen.width, outer.width), from(y, screen.height, outer.height))
        }
    };
    let (x, y) = (corner.x + x, corner.y + y);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_window_is_not_made_larger() {
        let app = App::new("Small").size(300.0, 210.0);
        assert_eq!(app.0.min_size, (300.0, 210.0));
        let app = App::new("Large").size(900.0, 210.0);
        assert_eq!(app.0.min_size, (480.0, 210.0));
        let app = App::new("Own").size(900.0, 700.0).min_size(600.0, 500.0);
        assert_eq!(app.0.min_size, (600.0, 500.0));
    }

    #[test]
    fn edges_and_corners_are_found() {
        let at = |x, y| edge_at(PhysicalPosition::new(x, y), PhysicalSize::new(400, 300), 6.0);
        assert_eq!(at(200.0, 150.0), None);
        assert_eq!(at(10.0, 10.0), None, "the corner does not reach inwards");
        assert_eq!(at(2.0, 150.0), Some(ResizeDirection::West));
        assert_eq!(at(399.0, 150.0), Some(ResizeDirection::East));
        assert_eq!(at(200.0, 1.0), Some(ResizeDirection::North));
        assert_eq!(at(200.0, 299.0), Some(ResizeDirection::South));
        assert_eq!(at(12.0, 1.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(398.0, 290.0), Some(ResizeDirection::SouthEast));
    }
}
