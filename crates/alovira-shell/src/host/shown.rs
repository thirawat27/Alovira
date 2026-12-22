//! One window with its interface: its events, its frames and its graphics.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit_winit::{Adapter, WindowEvent as AccessEvent};
use alovira_core::context::{Command, FrameOutput, Repaint, Viewport};
use alovira_core::input::Event;
use alovira_core::{Context, Cursor, Id, NewWindow, Rect, Theme};
use alovira_wgpu::{Gpu, wgpu};
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::{ResizeDirection, Window};

use super::kept::Kept;
use super::picture::{Missed, Picture};
use super::window::{
    attributes, beside, bytes, card_of, edge_at, edge_cursor, fit, is_dark, level, set_title_bar,
    viewport_of,
};
use super::{Error, Loading, Message, error};
use crate::clipboard::Clipboard;
use crate::events::{Translator, at, cursor_icon, open_url};
use crate::performance::{Cause, name_of, record, remark, trace};
use crate::{Options, Program, TitleBarColors, access, display};

/// A frame that was described and not drawn yet.
struct Frame {
    viewport: Viewport,
    out: FrameOutput,
    begin: Instant,
    ui_time: Duration,
    cause: Cause,
}

/// Shows a message of the system. That may take a moment, so it happens on another thread.
#[cfg(feature = "notifications")]
fn notify(id: Option<String>, title: String, body: String) {
    std::thread::spawn(move || {
        let mut new = notify_rust::Notification::new();
        new.summary(&title).body(&body);
        #[cfg(windows)]
        if let Some(id) = &id {
            new.app_id(id);
        }
        #[cfg(not(windows))]
        if let Some(id) = &id {
            new.appname(id);
        }
        // Where the user turned messages off there is nobody to tell.
        _ = new.show();
    });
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

/// What all windows have in common.
pub struct Common<P> {
    pub program: P,
    pub proxy: EventLoopProxy<Message>,
    pub clipboard: Clipboard,
    pub trace: Option<std::fs::File>,
    /// The theme of all windows, and how often it changed.
    pub theme: (Theme, u64),
    /// Something happened in a window that others may show as well.
    pub news: bool,
    /// Images that changed in a window, for the others.
    pub images: Vec<Command>,
    /// Windows to open and to close.
    pub asked: Vec<Command>,
}

/// A window with its interface.
pub struct Shown {
    pub options: Options,
    /// Where the window was, for the next time.
    pub kept: Option<Kept>,
    pub ctx: Context,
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
    pub picture: Option<Picture>,
    /// When to look for a graphics card after the last one was lost.
    pub reopen_at: Option<Instant>,
    open: Option<Open>,
    start: Instant,
    /// A frame is needed.
    pub dirty: bool,
    /// The system was asked for a chance to draw, and has not given one yet.
    waits: bool,
    /// Someone used the window in a way that is not an event.
    touched: bool,
    /// Dialogs of the system that are open for it.
    #[cfg(feature = "dialogs")]
    dialogs: Vec<String>,
    /// It is hidden rather than closed, because the tray can bring it back.
    #[cfg(feature = "tray")]
    pub hides: bool,
    /// What it showed last.
    #[cfg(feature = "tray")]
    viewport: Option<Viewport>,
    /// Which change of the theme it has.
    theme: u64,
    wake_at: Option<Instant>,
    /// No frame before this. Frames that are not shown do not wait for the screen, and would
    /// follow each other as fast as the processor can.
    rest_until: Option<Instant>,
    /// It goes away as soon as nothing works with it any more.
    pub closing: bool,
}

impl Shown {
    pub fn new(options: Options, ctx: Context) -> Self {
        Self {
            options,
            kept: None,
            ctx,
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
            waits: false,
            touched: false,
            #[cfg(feature = "dialogs")]
            dialogs: Vec::new(),
            #[cfg(feature = "tray")]
            hides: false,
            #[cfg(feature = "tray")]
            viewport: None,
            theme: 0,
            wake_at: None,
            rest_until: None,
            closing: false,
        }
    }

    /// Notes something in the trace, if there is one.
    pub fn remark(&self, c: &mut Common<impl Program>, what: &str) {
        remark(&mut c.trace, self.start.elapsed().as_secs_f64(), what);
    }

    /// The window of the system, as soon as there is one.
    pub fn window(&self) -> Option<&Arc<Window>> {
        self.open.as_ref().map(|o| &o.window).or(self.window.as_ref().map(|(w, _)| w))
    }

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

    /// The system shows programs light or dark, if it tells.
    pub fn system_theme(&mut self, dark: Option<bool>) {
        if let Some(open) = &mut self.open {
            // The system may have given the title bar its own look.
            open.dark = None;
            self.dirty = true;
        }
        if dark == self.ctx.system_dark {
            return;
        }
        (self.ctx.system_dark, self.dirty) = (dark, true);
        if let Some(dark) = dark.filter(|_| self.options.follow_system) {
            self.ctx.theme.dark = dark;
        }
    }

    /// Opens the first window. `loading` is what other threads prepared for it.
    pub fn create(
        &mut self,
        c: &mut Common<impl Program>,
        events: &ActiveEventLoop,
        loading: Option<Loading>,
    ) -> Result<(), Error> {
        self.system_theme(is_dark(events));
        let o = &mut self.options;
        let shape = self.kept.as_ref().and_then(Kept::shape);
        if let Some(s) = shape.filter(|_| o.resizable) {
            o.size = (s.size.0.max(o.min_size.0), s.size.1.max(o.min_size.1));
        }
        let window = events.create_window(attributes(o)).map_err(|e| error("no window", e))?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, c.proxy.clone());
        fit(&window, o.position, shape.and_then(|s| s.corner));
        if shape.is_some_and(|s| s.maximized && o.resizable) {
            window.set_maximized(true);
        }
        c.program.window_created(&window);

        // Drivers for Windows take most of a second. The window already appears in its color.
        if cfg!(windows) && o.visible && !o.see_through {
            self.ctx.follow_theme();
            set_title_bar(&window, self.ctx.theme.dark, o.title_bar);
            window.set_visible(true);
            display::fill(&window, bytes(self.ctx.clear));
        }

        let (fonts, instance) = loading.map_or((None, None), |(f, i)| (Some(f), i.join().ok()));
        let instance = instance.unwrap_or_else(Gpu::instance);
        self.window = Some((window.clone(), access));

        let beside = self.connect(c, window.clone(), instance);
        self.ctx.text = fonts.and_then(|f| f.join().ok()).unwrap_or_default();
        c.program.setup(&mut self.ctx);
        self.first = self.describe(c, &window, Instant::now());
        if beside { Ok(()) } else { self.show(c, None) }
    }

    /// Opens a window next to this one, on the same graphics card.
    pub fn open_beside(
        &self,
        c: &mut Common<impl Program>,
        events: &ActiveEventLoop,
        new: NewWindow,
    ) -> Result<Self, Error> {
        let picture = self.picture.as_ref().ok_or_else(|| Error("no graphics card".into()))?;
        let options = Options::beside(&self.options, &new);
        let window =
            events.create_window(attributes(&options)).map_err(|e| error("no window", e))?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, c.proxy.clone());
        fit(&window, options.position, self.window().and_then(|w| beside(w, &window)));
        set_title_bar(&window, c.theme.0.dark, options.title_bar);
        c.program.window_created(&window);

        let picture = picture.beside(&window, &options)?;
        let mut ctx = Context::new(self.ctx.text.same_fonts());
        ctx.theme.clone_from(&c.theme.0);
        ctx.waker.clone_from(&self.ctx.waker);
        ctx.system_dark = self.ctx.system_dark;
        ctx.set_window(new.name);
        let mut new = Self::new(options, ctx);
        new.theme = c.theme.1;
        new.picture = Some(picture);
        new.open = Some(Open::new(window.clone(), access));
        // Its first frame is ready before it appears.
        new.draw(c);
        window.set_visible(true);
        window.focus_window();
        new.dirty = true;
        Ok(new)
    }

    /// Draws on the graphics card of another window from now on, after the last one was lost.
    pub fn draw_like(&mut self, first: &Self) {
        let picture = first.picture.as_ref().zip(self.open.as_ref());
        let new = picture.and_then(|(p, open)| p.beside(&open.window, &self.options).ok());
        self.reopen_at = new.is_none().then(|| Instant::now() + Self::RETRY);
        (self.picture, self.dirty) = (new, true);
    }

    /// Opens the graphics card for a window on another thread, and returns whether that happens.
    ///
    /// Drivers for Windows take hundreds of milliseconds to connect a card to a window. The first
    /// frame is described in the meantime. Nothing here waits for the other thread, because the
    /// driver may send messages to the window, which this one has to answer. A see-through window
    /// may need a second surface, and only this thread can create those.
    fn connect(
        &mut self,
        c: &Common<impl Program>,
        window: Arc<Window>,
        instance: wgpu::Instance,
    ) -> bool {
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
        let proxy = c.proxy.clone();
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
    pub fn show(
        &mut self,
        c: &mut Common<impl Program>,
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
        self.keep(c, picture);
        self.open = Some(Open::new(window.clone(), access));
        // Where the window does not appear early, its first frame is ready before it does.
        self.draw(c);
        if visible {
            window.set_visible(true);
        }
        for e in std::mem::take(&mut self.early) {
            self.window_event(c, e);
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
    fn keep(&mut self, c: &Common<impl Program>, picture: Picture) {
        let proxy = c.proxy.clone();
        // It can only fail when the program is ending anyway.
        picture.watch(move || _ = proxy.send_event(Message::Wake));
        self.picture = Some(picture);
    }

    /// Opens a graphics card again after the last one was lost. A driver that is being replaced is
    /// missing for some seconds, so this tries until it works.
    pub fn reopen(&mut self, c: &mut Common<impl Program>) {
        let Some(open) = &self.open else { return };
        let window = open.window.clone();
        match self.open_picture(&window, Gpu::quick_instance()) {
            Ok(picture) => {
                self.remark(c, "opened the graphics card again");
                self.keep(c, picture);
                (self.reopen_at, self.dirty) = (None, true);
                c.program.images_lost(&mut self.ctx);
            }
            Err(e) => {
                self.remark(c, &format!("the graphics card is gone: {e}"));
                self.reopen_at = Some(Instant::now() + Self::RETRY);
            }
        }
    }

    fn push(&mut self, e: Event) {
        self.events.push((e, Instant::now()));
        self.dirty = true;
    }

    /// Runs the program for the next frame. `None` when the window has no size.
    fn describe(
        &mut self,
        c: &mut Common<impl Program>,
        window: &Window,
        begin: Instant,
    ) -> Option<Frame> {
        let viewport = viewport_of(window);
        #[cfg(feature = "tray")]
        let viewport = {
            // One that is in the task bar has no size, and still gets clicks in the tray.
            self.viewport = viewport.or(self.viewport);
            self.viewport
        };
        let viewport = viewport?;
        self.dirty = false;
        self.wake_at = None;
        self.rest_until = None;
        let time = (begin - self.start).as_secs_f64();
        let input = std::mem::take(&mut self.events);
        let cause = input.first().map(|(e, t)| (name_of(e), *t));
        c.news |= !input.is_empty() || std::mem::take(&mut self.touched);
        if self.theme != c.theme.1 {
            self.ctx.theme.clone_from(&c.theme.0);
        }
        let program = &mut c.program;
        let out = self.ctx.run(viewport, time, input.into_iter().map(|e| e.0), |ctx| {
            alovira_widgets::run(ctx, |ui| program.ui(ui));
        });
        if self.ctx.theme != c.theme.0 {
            c.theme = (self.ctx.theme.clone(), c.theme.1 + 1);
            c.news = true;
        }
        self.theme = c.theme.1;
        Some(Frame { viewport, out, begin, ui_time: begin.elapsed(), cause })
    }

    /// The frame to draw now: the one that waits for the graphics card, or a new one.
    fn next_frame(&mut self, c: &mut Common<impl Program>, window: &Window) -> Option<Frame> {
        let now = Instant::now();
        let Some(mut first) = self.first.take() else { return self.describe(c, window, now) };
        // The time until the window appears does not count for what moves in it.
        self.start += now - first.begin;
        if Some(first.viewport) == viewport_of(window) {
            return Some(Frame { begin: now, ..first });
        }
        // The window changed in the meantime. What the program asked for still counts.
        let mut new = self.describe(c, window, now)?;
        first.out.commands.append(&mut new.out.commands);
        new.out.commands = first.out.commands;
        Some(new)
    }

    /// Takes leave of a graphics card that is gone. The window can only have one surface, so this
    /// one goes before there is another.
    pub fn notice_loss(&mut self) {
        if self.picture.as_ref().is_some_and(Picture::is_lost) {
            (self.picture, self.reopen_at) = (None, Some(Instant::now()));
        }
    }

    /// Draws if the window still waits for its turn.
    pub fn draw_if_waiting(&mut self, c: &mut Common<impl Program>) {
        if self.waits {
            self.draw(c);
        }
    }

    fn draw(&mut self, c: &mut Common<impl Program>) {
        self.waits = false;
        self.notice_loss();
        let Some(open) = &mut self.open else { return };
        let size = open.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        let Some(picture) = &mut self.picture else { return };
        // Five times, which is what `.github/window.py` waits for.
        #[cfg(alovira_lose_card)]
        if self.ctx.window().is_empty()
            && self.ctx.frame() <= 100
            && self.ctx.frame().is_multiple_of(20)
        {
            picture.lose_card();
        }
        picture.fit(size);
        picture.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let window = open.window.clone();
        let Some(frame) = self.next_frame(c, &window) else { return };
        self.render(c, &frame);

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
        for command in out.commands {
            self.command(c, command);
        }
    }

    /// Draws a frame and shows it, unless it looks like the last one.
    fn render(&mut self, c: &mut Common<impl Program>, frame: &Frame) {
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
        if let Some(file) = &mut c.trace {
            trace(file, (*begin - self.start).as_secs_f64(), *p, *cause);
        }
    }

    fn command(&mut self, c: &mut Common<impl Program>, command: Command) {
        let Some(open) = &self.open else { return };
        match command {
            Command::Copy(text) => c.clipboard.copy(text),
            Command::Paste => self.paste(c),
            Command::OpenUrl(url) => open_url(&url),
            Command::Close => self.closing = true,
            Command::HideWindow => open.window.set_visible(false),
            Command::ShowWindow => self.come_forward(),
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
            Command::UploadImage { .. } | Command::RemoveImage(_) => c.images.push(command),
            #[cfg(feature = "dialogs")]
            Command::ChooseFiles(d) => {
                // Not every system keeps the user from asking twice.
                if self.dialogs.contains(&d.name) {
                    return;
                }
                self.dialogs.push(d.name.clone());
                let (id, name, proxy) = (open.window.id(), d.name.clone(), c.proxy.clone());
                crate::dialogs::open(d, &open.window, move |files| {
                    // It can only fail when the program is ending anyway.
                    _ = proxy.send_event(Message::Files(id, name, files));
                });
            }
            #[cfg(feature = "notifications")]
            Command::Notify { title, body } => notify(self.options.id.clone(), title, body),
            Command::OpenWindow(_) | Command::CloseWindow(_) => c.asked.push(command),
            _ => {}
        }
    }

    /// Shows the window above all others.
    pub fn come_forward(&mut self) {
        let Some(open) = &self.open else { return };
        open.window.set_visible(true);
        open.window.set_minimized(false);
        open.window.focus_window();
        self.dirty = true;
    }

    fn paste(&mut self, c: &mut Common<impl Program>) {
        if let Some(t) = c.clipboard.text() {
            self.push(Event::Paste(t));
        }
    }

    /// Something happens to the window while its graphics card opens.
    fn early_event(&mut self, c: &mut Common<impl Program>, e: WindowEvent) {
        match e {
            WindowEvent::RedrawRequested | WindowEvent::Resized(_) => {
                if let Some((window, _)) = &self.window
                    && self.options.visible
                    && !self.options.see_through
                {
                    display::fill(window, bytes(self.ctx.clear));
                }
            }
            WindowEvent::CloseRequested => self.close(c),
            // What it asks for happens anyway.
            WindowEvent::ScaleFactorChanged { .. } => {}
            e => self.early.push(e),
        }
    }

    /// The user wants to close the window.
    fn close(&mut self, c: &mut Common<impl Program>) {
        #[cfg(feature = "tray")]
        if self.hides {
            let Some(open) = &self.open else {
                // Nothing can bring it back before its first frame, so it hides after that.
                self.early.push(WindowEvent::CloseRequested);
                return;
            };
            if cfg!(any(windows, target_os = "macos")) {
                open.window.set_visible(false);
            } else {
                open.window.set_minimized(true);
            }
            return;
        }
        self.closing |= c.program.close_requested(&mut self.ctx);
        self.touched = true;
    }

    #[cfg(feature = "dialogs")]
    pub fn answer_dialog(&mut self, name: String, files: Vec<std::path::PathBuf>) {
        self.dialogs.retain(|n| *n != name);
        self.ctx.give_files(name, files);
        (self.dirty, self.touched) = (true, true);
    }

    /// Does what the user wants of the tray.
    #[cfg(feature = "tray")]
    pub fn fulfil(&mut self, c: &mut Common<impl Program>, wish: crate::tray::Wish) {
        use crate::tray::Wish;
        match wish {
            Wish::Show => self.come_forward(),
            Wish::Quit => {
                self.closing |= c.program.close_requested(&mut self.ctx);
                self.touched = true;
                if !self.closing {
                    // It has something to ask, which nobody could see otherwise.
                    self.come_forward();
                }
            }
            Wish::Item(name) => {
                self.ctx.click_tray_item(name);
                self.touched = true;
                self.run_unseen(c);
            }
        }
    }

    /// Runs the program for a frame that nobody has to see, because the system does not ask
    /// hidden windows to draw.
    #[cfg(feature = "tray")]
    fn run_unseen(&mut self, c: &mut Common<impl Program>) {
        let Some(window) = self.open.as_ref().map(|o| o.window.clone()) else { return };
        let Some(frame) = self.next_frame(c, &window) else { return };
        for command in frame.out.commands {
            if let Some(p) = &mut self.picture {
                p.renderer.apply(&command);
            }
            self.command(c, command);
        }
        self.dirty = true;
    }

    /// Shows the next frame even if it looks like the last one.
    fn expose(&mut self) {
        if let Some(p) = &mut self.picture {
            p.expose = true;
        }
    }

    pub fn access(&mut self, e: AccessEvent) {
        self.dirty = true;
        match e {
            AccessEvent::InitialTreeRequested => self.ctx.set_accessibility(true),
            AccessEvent::AccessibilityDeactivated => self.ctx.set_accessibility(false),
            AccessEvent::ActionRequested(r) => {
                if let Some((id, what)) = access::request(r) {
                    self.ctx.access_request(Id::from_value(id), what);
                    self.touched = true;
                }
            }
        }
    }

    /// Some time has passed.
    pub fn tick(&mut self) {
        if self.wake_at.is_some_and(|t| t <= Instant::now()) {
            // Once is enough, even when nothing can be drawn for a while.
            (self.dirty, self.wake_at) = (true, None);
        }
    }

    /// Something happens to the window.
    pub fn window_event(&mut self, c: &mut Common<impl Program>, e: WindowEvent) {
        let Some(open) = &mut self.open else {
            return self.early_event(c, e);
        };
        open.access.process_event(&open.window, &e);
        let scale = open.window.scale_factor();
        match e {
            WindowEvent::RedrawRequested => self.draw(c),
            WindowEvent::CloseRequested => {
                self.dirty = true;
                self.close(c);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if open.window.is_maximized() {
                    // It has no edges to pull now, and the pointer may not have moved.
                    open.edge = None;
                }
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
                let edge = || edge_at(position, open.window.inner_size(), Self::EDGE * scale);
                open.edge = if free && !open.window.is_maximized() { edge() } else { None };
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
                if matches!(e, WindowEvent::CursorLeft { .. }) {
                    open.edge = None;
                }
                let (mut new, now) = (Vec::new(), Instant::now());
                let pasted = open.translator.translate(&e, scale, |e| new.push((e, now)));
                self.dirty |= !new.is_empty();
                self.events.append(&mut new);
                if pasted {
                    self.paste(c);
                }
                if matches!(e, WindowEvent::Focused(_)) {
                    self.expose();
                }
            }
        }
    }

    /// Whether it had a picture already.
    pub fn has_shown(&self) -> bool {
        self.open.is_some() && self.picture.is_some() && self.ctx.frame() > 0
    }

    /// Whether nobody can see it.
    pub fn is_hidden(&self) -> bool {
        self.open.as_ref().is_none_or(|o| {
            o.occluded || o.window.is_visible() == Some(false) || viewport_of(&o.window).is_none()
        })
    }

    /// Asks for a frame if one is needed. Returns when to look again without one.
    pub fn wait(&mut self) -> Option<Instant> {
        self.watch_gaps();
        let Some(open) = &mut self.open else { return None };
        if let Some(kept) = &mut self.kept {
            kept.look(&open.window);
        }
        let mut poll = None;
        if let Some(p) = self.picture.as_mut().filter(|p| !self.dirty && p.renderer.is_measuring())
        {
            p.renderer.take_measurements(|id, m| self.dirty |= self.ctx.set_measurement(id, m));
            self.dirty |= p.renderer.needs_another_frame();
            if !self.dirty && p.renderer.is_measuring() {
                poll = Some(Instant::now() + Self::POLL);
            }
        }
        let rest = self.rest_until.filter(|t| self.dirty && *t > Instant::now());
        // A minimized window has no size. Asking for its frames would never end.
        let seen = !open.occluded && viewport_of(&open.window).is_some();
        if self.dirty && seen && rest.is_none() && self.picture.is_some() {
            open.window.request_redraw();
            self.waits = true;
        }
        let gap = open.in_gap.then(|| Instant::now() + Self::WATCH);
        [poll, self.wake_at, rest, gap, self.reopen_at].into_iter().flatten().min()
    }
}

impl Open {
    fn new(window: Arc<Window>, access: Adapter) -> Self {
        Self {
            access,
            window,
            translator: Translator::default(),
            cursor: Cursor::Arrow,
            caret: None,
            dark: None,
            occluded: false,
            in_gap: false,
            edge: None,
            last_frame: None,
        }
    }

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
