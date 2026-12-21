//! Runs a program in a window.

mod kept;
mod picture;
mod window;

use std::fmt;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use accesskit_winit::{Adapter, WindowEvent as AccessEvent};
use alovira_core::context::{Command, FrameOutput, Repaint, Viewport, Waker};
use alovira_core::input::Event;
use alovira_core::{Color, Context, Cursor, Id, Rect, TextEngine, Theme, Ui};
use alovira_wgpu::{Gpu, Power, Quality, wgpu};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{ResizeDirection, Window, WindowId};

use self::kept::Kept;
use self::picture::{Missed, Picture};
use self::window::{bytes, card_of, edge_at, edge_cursor, fit, level, set_title_bar, viewport_of};
use crate::clipboard::Clipboard;
use crate::events::{Translator, at, cursor_icon, open_url};
use crate::performance::{Cause, name_of, record, remark, trace};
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

    /// Opens the window where it was closed the last time, as large as it was then. That is kept
    /// in this file, which the program chooses. A window that would be on no screen any more opens
    /// as if there was no file.
    pub fn remember(mut self, file: impl Into<PathBuf>) -> Self {
        self.0.remember = Some(file.into());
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
        let kept = self.0.remember.as_deref().map(Kept::open);
        let mut host = Host {
            kept,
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
            picture: None,
            reopen_at: None,
            open: None,
            start: Instant::now(),
            dirty: true,
            wake_at: None,
            rest_until: None,
            clipboard: Clipboard::default(),
            trace,
            failed: None,
        };
        events.run_app(&mut host).map_err(|e| error("the window system stopped", e))?;
        if let Some(kept) = &host.kept {
            // A full disk must not turn the end of the program into an error.
            _ = kept.save();
        }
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

/// A frame that was described and not drawn yet.
struct Frame {
    viewport: Viewport,
    out: FrameOutput,
    begin: Instant,
    ui_time: Duration,
    cause: Cause,
}

/// Everything that exists while the window does.
struct Open {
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
    /// Where the window was, for the next time.
    kept: Option<Kept>,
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
    /// What is drawn into the window. It has to go before the window, and is missing while the
    /// graphics card is gone.
    picture: Option<Picture>,
    /// When to look for a graphics card after the last one was lost.
    reopen_at: Option<Instant>,
    open: Option<Open>,
    start: Instant,
    /// A frame is needed.
    dirty: bool,
    wake_at: Option<Instant>,
    /// No frame before this. Frames that are not shown do not wait for the screen, and would
    /// follow each other as fast as the processor can.
    rest_until: Option<Instant>,
    clipboard: Clipboard,
    trace: Option<std::fs::File>,
    failed: Option<Error>,
}

impl<P: Program> Host<P> {
    /// How often to look for results of the graphics card while nothing else happens.
    const POLL: Duration = Duration::from_millis(8);

    /// How often to look for the pointer while it is over a gap. The system does not report it
    /// to a window that lets it through.
    const WATCH: Duration = Duration::from_millis(16);

    /// How long to wait before looking for a graphics card again.
    const RETRY: Duration = Duration::from_secs(1);

    /// How far from the edge of a window without a border the user can pull at it, in points.
    const EDGE: f64 = 6.0;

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
        let o = &mut self.options;
        let shape = self.kept.as_ref().and_then(Kept::shape);
        if let Some(s) = shape.filter(|_| o.resizable) {
            o.size = (s.size.0.max(o.min_size.0), s.size.1.max(o.min_size.1));
        }
        let window =
            events.create_window(window::attributes(o)).map_err(|e| error("no window", e))?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        fit(&window, o.position, shape.and_then(|s| s.corner));
        if shape.is_some_and(|s| s.maximized && o.resizable) {
            window.set_maximized(true);
        }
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
        self.window = Some((window.clone(), access));

        let beside = self.connect(window.clone(), instance);
        self.ctx.text = fonts.and_then(|f| f.join().ok()).unwrap_or_default();
        self.program.setup(&mut self.ctx);
        self.first = self.describe(&window, Instant::now());
        if beside { Ok(()) } else { self.show(events, None) }
    }

    /// Opens the graphics card for a window on another thread, and returns whether that happens.
    ///
    /// Drivers for Windows take hundreds of milliseconds to connect a card to a window. The first
    /// frame is described in the meantime. Nothing here waits for the other thread, because the
    /// driver may send messages to the window, which this one has to answer. A see-through window
    /// may need a second surface, and only this thread can create those.
    fn connect(&mut self, window: Arc<Window>, instance: wgpu::Instance) -> bool {
        let o = &self.options;
        let (size, power, card) = (window.inner_size(), o.power, card_of(&window));
        let kind = (o.vsync, o.quality, o.see_through);
        let surface = (cfg!(windows) && !o.see_through)
            .then(|| instance.create_surface(window).ok())
            .flatten();
        let Some(surface) = surface else {
            self.instance = Some(instance);
            return false;
        };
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
        true
    }

    /// Shows the window with its first frame. Opens the graphics card when there is no picture
    /// yet.
    fn show(
        &mut self,
        events: &ActiveEventLoop,
        picture: Option<Box<Picture>>,
    ) -> Result<(), Error> {
        let Some((window, access)) = self.window.take() else { return Ok(()) };
        let picture = match picture {
            Some(p) => *p,
            None => {
                let instance = self.instance.take().unwrap_or_else(Gpu::instance);
                self.open_picture(&window, instance)?
            }
        };
        let visible = self.options.visible;
        self.keep(picture);
        self.open = Some(Open {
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

    /// Opens a graphics card for a window and waits for it.
    fn open_picture(
        &self,
        window: &Arc<Window>,
        instance: wgpu::Instance,
    ) -> Result<Picture, Error> {
        let o = &self.options;
        let card = card_of(window);
        let open = Gpu::for_window(instance, window.clone(), o.power, card, o.see_through);
        let (surface, gpu) = pollster::block_on(open).map_err(|e| Error(e.to_string()))?;
        Picture::new(surface, gpu, window.inner_size(), (o.vsync, o.quality, o.see_through))
    }

    /// Draws with this picture from now on.
    fn keep(&mut self, picture: Picture) {
        let proxy = self.proxy.clone();
        // It can only fail when the program is ending anyway.
        picture.watch(move || _ = proxy.send_event(Message::Wake));
        self.picture = Some(picture);
    }

    /// Opens a graphics card again after the last one was lost. A driver that is being replaced is
    /// missing for some seconds, so this tries until it works.
    fn reopen(&mut self) {
        let Some(open) = &self.open else { return };
        let window = open.window.clone();
        let time = self.start.elapsed().as_secs_f64();
        match self.open_picture(&window, Gpu::quick_instance()) {
            Ok(picture) => {
                remark(&mut self.trace, time, "opened the graphics card again");
                self.keep(picture);
                (self.reopen_at, self.dirty) = (None, true);
                self.program.images_lost(&mut self.ctx);
            }
            Err(e) => {
                remark(&mut self.trace, time, &format!("the graphics card is gone: {e}"));
                self.reopen_at = Some(Instant::now() + Self::RETRY);
            }
        }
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

    /// The frame to draw now: the one that waits for the graphics card, or a new one.
    fn next_frame(&mut self, window: &Window) -> Option<Frame> {
        let now = Instant::now();
        let Some(mut first) = self.first.take() else { return self.describe(window, now) };
        // The time until the window appears does not count for what moves in it.
        self.start += now - first.begin;
        if Some(first.viewport) == viewport_of(window) {
            return Some(Frame { begin: now, ..first });
        }
        // The window changed in the meantime. What the program asked for still counts.
        let mut new = self.describe(window, now)?;
        first.out.commands.append(&mut new.out.commands);
        new.out.commands = first.out.commands;
        Some(new)
    }

    fn draw(&mut self, events: &ActiveEventLoop) {
        let Some(open) = &mut self.open else { return };
        let size = open.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if self.picture.as_ref().is_some_and(Picture::is_lost) {
            // The window can only have one surface, so this one goes before there is another.
            (self.picture, self.reopen_at) = (None, Some(Instant::now()));
        }
        let Some(picture) = &mut self.picture else { return };
        // Five times, which is what `.github/window.py` waits for.
        #[cfg(alovira_lose_card)]
        if self.ctx.frame() <= 100 && self.ctx.frame().is_multiple_of(20) {
            picture.lose_card();
        }
        picture.fit(size);
        picture.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let window = open.window.clone();
        let Some(frame) = self.next_frame(&window) else { return };
        self.render(&frame);

        let Some(open) = &mut self.open else { return };
        let Frame { out, begin, .. } = frame;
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

    /// Draws a frame and shows it, unless it looks like the last one.
    fn render(&mut self, frame: &Frame) {
        let (Some(open), Some(picture)) = (&mut self.open, &mut self.picture) else { return };
        let Frame { viewport, out, begin, ui_time, cause } = frame;
        let interval = open.last_frame.map(|t| *begin - t).unwrap_or_default();
        let encoding = Instant::now();
        if let Some(nodes) = &out.access {
            let tree = || access::tree(&self.options.title, *viewport, nodes, out.focus);
            open.access.update_if_active(tree);
        }
        open.sync_caret(out.text_caret);
        out.commands.iter().for_each(|c| picture.renderer.apply(c));

        // The window keeps its picture, so one that looks the same is not sent again.
        if !picture.renderer.prepare(*viewport, out, &mut self.ctx.text) && !picture.expose {
            self.rest_until = Some(*begin + open.frame_time());
            return;
        }
        let texture = match picture.texture() {
            Ok(t) => t,
            Err(Missed::Stale) => {
                self.dirty = true;
                return;
            }
            Err(Missed::Unseen) => {
                self.dirty = !open.occluded && open.window.is_minimized() != Some(true);
                self.rest_until = Some(*begin + open.frame_time());
                return;
            }
        };
        let stats = picture.show(texture, &open.window);
        let p = &mut self.ctx.performance;
        record(p, *ui_time, encoding.elapsed(), interval.as_secs_f64(), stats);
        if let Some(file) = &mut self.trace {
            trace(file, (*begin - self.start).as_secs_f64(), *p, *cause);
        }
    }

    fn command(&mut self, events: &ActiveEventLoop, c: Command) {
        let Some(open) = &self.open else { return };
        match c {
            Command::Copy(text) => self.clipboard.copy(text),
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
        if let Some(t) = self.clipboard.text() {
            self.push(Event::Paste(t));
        }
    }

    /// Something happens to the window while its graphics card opens.
    fn early_event(&mut self, events: &ActiveEventLoop, e: WindowEvent) {
        match e {
            WindowEvent::RedrawRequested | WindowEvent::Resized(_) => {
                if let Some((window, _)) = &self.window
                    && self.options.visible
                    && !self.options.see_through
                {
                    display::fill(window, bytes(self.ctx.clear));
                }
            }
            WindowEvent::CloseRequested => self.close(events),
            // What it asks for happens anyway.
            WindowEvent::ScaleFactorChanged { .. } => {}
            e => self.early.push(e),
        }
    }

    /// The user wants to close the window.
    fn close(&mut self, events: &ActiveEventLoop) {
        if self.program.close_requested(&mut self.ctx) {
            events.exit();
        }
    }

    /// Shows the next frame even if it looks like the last one.
    fn expose(&mut self) {
        if let Some(p) = &mut self.picture {
            p.expose = true;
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
            // Once is enough, even when nothing can be drawn for a while.
            (self.dirty, self.wake_at) = (true, None);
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
            return self.early_event(events, e);
        };
        open.access.process_event(&open.window, &e);
        let scale = open.window.scale_factor();
        match e {
            WindowEvent::RedrawRequested => self.draw(events),
            WindowEvent::CloseRequested => {
                self.dirty = true;
                self.close(events);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.dirty = true;
                self.expose();
            }
            WindowEvent::Occluded(hidden) => {
                open.occluded = hidden;
                self.dirty |= !hidden;
                self.expose();
            }
            WindowEvent::ThemeChanged(_) => self.dirty = true,
            WindowEvent::CursorMoved { position, .. } => {
                let free = self.options.frameless && self.options.resizable;
                if free && !open.window.is_maximized() {
                    open.edge = edge_at(position, open.window.inner_size(), Self::EDGE * scale);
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
                let (mut new, now) = (Vec::new(), Instant::now());
                let pasted = open.translator.translate(&e, scale, |e| new.push((e, now)));
                self.dirty |= !new.is_empty();
                self.events.append(&mut new);
                if pasted {
                    self.paste();
                }
                if matches!(e, WindowEvent::Focused(_)) {
                    self.expose();
                }
            }
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.watch_gaps();
        if self.reopen_at.is_some_and(|t| t <= Instant::now()) {
            self.reopen();
        }
        let Some(open) = &mut self.open else { return };
        if let Some(kept) = &mut self.kept {
            kept.look(&open.window);
        }
        let mut poll = None;
        if let Some(p) = self.picture.as_mut().filter(|p| !self.dirty && p.renderer.is_measuring())
        {
            p.renderer.take_measurements(|id, m| self.dirty |= self.ctx.set_measurement(id, m));
            if !self.dirty && p.renderer.is_measuring() {
                poll = Some(Instant::now() + Self::POLL);
            }
        }
        let rest = self.rest_until.filter(|t| self.dirty && *t > Instant::now());
        // A minimized window has no size. Asking for its frames would never end.
        let seen = !open.occluded && viewport_of(&open.window).is_some();
        if self.dirty && seen && rest.is_none() && self.picture.is_some() {
            open.window.request_redraw();
        }
        let gap = open.in_gap.then(|| Instant::now() + Self::WATCH);
        events.set_control_flow(
            match [poll, self.wake_at, rest, gap, self.reopen_at].into_iter().flatten().min() {
                Some(t) => ControlFlow::WaitUntil(t),
                None => ControlFlow::Wait,
            },
        );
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
}
