//! One window with its interface: its events, its frames and its graphics.

mod frames;
mod input;
mod opening;
mod requests;

use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit_winit::Adapter;
use alovira_core::context::Command;
#[cfg(feature = "tray")]
use alovira_core::context::Viewport;
use alovira_core::input::Event;
use alovira_core::{Context, Cursor, Rect, Theme};
use alovira_wgpu::wgpu;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::WindowEvent;
use winit::event_loop::EventLoopProxy;
use winit::window::{ResizeDirection, Window};

use self::frames::Frame;
use super::Message;
use super::kept::Kept;
use super::pace::Pace;
use super::picture::Picture;
use super::window::{can_show, limit, set_title_bar};
use crate::clipboard::Clipboard;
use crate::events::Translator;
use crate::performance::remark;
use crate::{Options, Program, TitleBarColors};

/// Everything that exists while the window does.
struct Open {
    access: Adapter,
    window: Arc<Window>,
    translator: Translator,
    cursor: Cursor,
    /// Where text is written, and the scale it was told with.
    caret: Option<(Rect, f64)>,
    dark: Option<bool>,
    occluded: bool,
    /// The pointer is over a gap between the widgets, and the window lets it through.
    in_gap: bool,
    /// The program wants the whole window to let the pointer through.
    through: bool,
    /// The edge below the pointer, when the system has none to pull.
    edge: Option<ResizeDirection>,
    last_frame: Option<Instant>,
    /// It fills the screen when it appears again.
    maximized: bool,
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
    /// The scale of a window of X11, as the last event told it. winit goes on with the old one until
    /// the window moves.
    scale: Option<f64>,
    /// The smallest size of the window is still that of another scale.
    limit_due: bool,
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
    /// When it draws.
    pub pace: Pace,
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
            scale: None,
            limit_due: false,
            early: Vec::new(),
            first: None,
            picture: None,
            reopen_at: None,
            open: None,
            start: Instant::now(),
            pace: Pace::new(),
            touched: false,
            #[cfg(feature = "dialogs")]
            dialogs: Vec::new(),
            #[cfg(feature = "tray")]
            hides: false,
            #[cfg(feature = "tray")]
            viewport: None,
            theme: 0,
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

    /// How many pixels a point of the window has.
    fn scale_of(&self, window: &Window) -> f64 {
        self.scale.unwrap_or_else(|| window.scale_factor())
    }

    /// How often to look for results of the graphics card while nothing else happens.
    const POLL: Duration = Duration::from_millis(8);

    /// How often to look for the pointer while it is over a gap. The system does not report it
    /// to a window that lets it through.
    const WATCH: Duration = Duration::from_millis(16);

    /// The system shows programs light or dark, if it tells.
    pub fn system_theme(&mut self, dark: Option<bool>) {
        if let Some(open) = &mut self.open {
            // The system may have given the title bar its own look.
            open.dark = None;
            self.pace.need();
        }
        if dark == self.ctx.system_dark {
            return;
        }
        self.ctx.system_dark = dark;
        self.pace.need();
        if let Some(dark) = dark.filter(|_| self.options.follow_system) {
            self.ctx.theme.dark = dark;
        }
    }

    fn push(&mut self, e: Event) {
        self.events.push((e, Instant::now()));
        self.pace.need();
    }

    /// Some time has passed.
    pub fn tick(&mut self) {
        self.pace.tick(Instant::now());
    }

    /// Whether it had a picture already.
    pub fn has_shown(&self) -> bool {
        self.open.is_some() && self.picture.is_some() && self.ctx.frame() > 0
    }

    /// Whether nobody can see it.
    pub fn is_hidden(&self) -> bool {
        self.open.as_ref().is_none_or(|o| {
            !can_show(&o.window, o.occluded) || o.window.is_visible() == Some(false)
        })
    }

    /// Asks for a frame if one is needed. Returns when to look again without one.
    pub fn wait(&mut self) -> Option<Instant> {
        self.watch_gaps();
        let Some(open) = &mut self.open else { return None };
        if let Some(kept) = &mut self.kept {
            kept.look(&open.window, self.scale.unwrap_or_else(|| open.window.scale_factor()));
        }
        if let Some(scale) = self.scale.filter(|_| self.limit_due) {
            self.limit_due = limit(&open.window, &self.options, scale);
        }
        let now = Instant::now();
        let measuring = |p: &&mut Picture| p.renderer.is_measuring();
        let mut poll = None;
        if !self.pace.is_needed()
            && let Some(p) = self.picture.as_mut().filter(measuring)
        {
            p.renderer.take_measurements(|id, m| {
                self.pace.need_if(self.ctx.set_measurement(id, m));
            });
            self.pace.need_if(p.renderer.needs_another_frame());
            if !self.pace.is_needed() && p.renderer.is_measuring() {
                poll = Some(now + Self::POLL);
            }
        }
        // A minimized window has no size on some systems, and keeps it on others.
        let seen = can_show(&open.window, open.occluded);
        if self.pace.ask(now, seen && self.picture.is_some()) {
            open.window.request_redraw();
        }
        let gap = open.in_gap.then(|| now + Self::WATCH);
        [poll, self.pace.next_look(now), gap, self.reopen_at].into_iter().flatten().min()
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
            through: false,
            edge: None,
            last_frame: None,
            maximized: false,
        }
    }

    /// Time between two pictures of the screen.
    fn frame_time(&self) -> Duration {
        let rate = self.window.current_monitor().and_then(|m| m.refresh_rate_millihertz());
        Duration::from_secs_f64(1000.0 / f64::from(rate.unwrap_or(60_000).clamp(24_000, 1_000_000)))
    }

    fn sync_caret(&mut self, caret: Option<Rect>, scale: f64) {
        let caret = caret.map(|r| (r, scale));
        if caret == self.caret {
            return;
        }
        if caret.is_some() != self.caret.is_some() {
            self.window.set_ime_allowed(caret.is_some());
        }
        if let Some((r, scale)) = caret {
            // In pixels, because winit may still have the scale from before.
            let corner = LogicalPosition::new(r.min.x, r.min.y);
            let size = LogicalSize::new(r.width().max(1.0), r.height().max(1.0));
            self.window.set_ime_cursor_area(
                corner.to_physical::<i32>(scale),
                size.to_physical::<u32>(scale),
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
