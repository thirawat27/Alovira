//! One window with its interface: its events, its frames and its graphics.

mod frames;
mod input;
mod opening;
mod requests;
#[cfg(feature = "mcp")]
mod visits;

use std::sync::Arc;

use alovira_core::access::AccessNode;
use alovira_core::context::Command;
#[cfg(any(feature = "tray", feature = "mcp", target_os = "android", target_os = "ios"))]
use alovira_core::context::Viewport;
use alovira_core::input::Event;
use alovira_core::{Context, Cursor, Rect, Theme};
#[cfg(not(target_family = "wasm"))]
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
use super::window::{set_title_bar, viewport_of};
use crate::access::Adapter;
use crate::clipboard::Clipboard;
use crate::events::Translator;
use crate::performance::remark;
use crate::time::{Duration, Instant};
use crate::{Options, Program, TitleBarColors};

/// Everything that exists while the window does.
struct Open {
    access: Adapter,
    /// What the screen reader was told last, while there is one.
    told: Vec<AccessNode>,
    window: Arc<Window>,
    translator: Translator,
    cursor: Cursor,
    caret: Option<Rect>,
    dark: Option<bool>,
    occluded: bool,
    /// The pointer is over a gap between the widgets, and the window lets it through.
    in_gap: bool,
    /// The program wants the whole window to let the pointer through.
    through: bool,
    /// The edge below the pointer, when the system has none to pull.
    edge: Option<ResizeDirection>,
    last_frame: Option<Instant>,
    /// Takes the text for it in a page, and on Android.
    #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
    typing: Option<super::typing::Typing>,
    /// What screen readers find on Android.
    #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
    spoken: Option<super::spoken::Spoken>,
    /// What screen readers find in a page.
    #[cfg(target_family = "wasm")]
    reader: Option<super::reader::Reader>,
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
    /// Names of all windows.
    #[cfg(feature = "mcp")]
    pub names: Vec<String>,
}

/// A window with its interface.
pub struct Shown {
    pub options: Options,
    /// Where the window was, for the next time.
    pub kept: Option<Kept>,
    pub ctx: Context,
    events: Vec<(Event, Instant)>,
    /// What looks for a graphics card when that does not happen beside the rest.
    #[cfg(not(target_family = "wasm"))]
    instance: Option<wgpu::Instance>,
    /// The window while its graphics card opens.
    pub(super) window: Option<(Arc<Window>, Adapter)>,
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
    /// What agents want of it.
    #[cfg(feature = "mcp")]
    visits: visits::Visits,
    /// What it showed last.
    #[cfg(any(feature = "tray", feature = "mcp", target_os = "android", target_os = "ios"))]
    viewport: Option<Viewport>,
    /// The user pressed the key of the phone that goes back.
    #[cfg(target_os = "android")]
    back: bool,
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
            #[cfg(not(target_family = "wasm"))]
            instance: None,
            window: None,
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
            #[cfg(feature = "mcp")]
            visits: visits::Visits::default(),
            #[cfg(any(
                feature = "tray",
                feature = "mcp",
                target_os = "android",
                target_os = "ios"
            ))]
            viewport: None,
            #[cfg(target_os = "android")]
            back: false,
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

    /// Takes what was written in a page or on Android, before anything that happened later.
    #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
    fn take_typed(&mut self) {
        let typing = self.open.as_mut().and_then(|o| o.typing.as_mut());
        typing.map(|t| t.take()).into_iter().flatten().for_each(|e| self.push(e));
    }

    /// Does what screen readers want of a page.
    #[cfg(target_family = "wasm")]
    fn take_wishes(&mut self) {
        use super::reader::Wish;
        let reader = self.open.as_ref().and_then(|o| o.reader.as_ref());
        for wish in reader.map(|r| r.take()).into_iter().flatten() {
            match wish {
                Wish::Begin => self.ctx.set_accessibility(true),
                Wish::Act(id, what) => {
                    self.ctx.access_request(alovira_core::Id::from_value(id), what);
                    self.touched = true;
                }
            }
        }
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
            // There winit only complains about the question.
            let asks = !cfg!(target_os = "ios");
            o.occluded
                || (asks && o.window.is_visible() == Some(false))
                || viewport_of(&o.window, 1.0).is_none()
        })
    }

    /// Asks for a frame if one is needed. Returns when to look again without one.
    pub fn wait(&mut self) -> Option<Instant> {
        self.watch_gaps();
        let Some(open) = &mut self.open else { return None };
        if let Some(kept) = &mut self.kept {
            kept.look(&open.window);
        }
        // The system does not tell when its keyboard or its bars come and go.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        self.pace.need_if(
            viewport_of(&open.window, self.ctx.zoom())
                .is_some_and(|v| self.viewport.is_some_and(|old| old != v)),
        );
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
        // A minimized window has no size.
        let seen = !open.occluded && viewport_of(&open.window, 1.0).is_some();
        if self.pace.ask(now, seen && self.picture.is_some()) {
            open.window.request_redraw();
        }
        let gap = open.in_gap.then(|| now + Self::WATCH);
        #[cfg(feature = "mcp")]
        let gap = gap.into_iter().chain(self.visits.due()).min();
        [poll, self.pace.next_look(now), gap, self.reopen_at].into_iter().flatten().min()
    }
}

impl Open {
    fn new(window: Arc<Window>, access: Adapter) -> Self {
        Self {
            access,
            told: Vec::new(),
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
            #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
            typing: None,
            #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
            spoken: None,
            #[cfg(target_family = "wasm")]
            reader: None,
        }
    }

    /// Time between two pictures of the screen.
    fn frame_time(&self) -> Duration {
        let rate = self.window.current_monitor().and_then(|m| m.refresh_rate_millihertz());
        Duration::from_secs_f64(1000.0 / f64::from(rate.unwrap_or(60_000).clamp(24_000, 1_000_000)))
    }

    /// Lets screen readers into the window that Android shows now.
    #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
    fn be_spoken(&mut self, proxy: &EventLoopProxy<Message>) {
        let Some(typing) = &self.typing else { return };
        let proxy = proxy.clone();
        // It can only fail when the program is ending anyway.
        let tell = move |e| _ = proxy.send_event(Message::Access(e));
        super::spoken::Spoken::follow(&mut self.spoken, typing, self.window.id(), tell);
    }

    /// Shows the keyboard of a phone, and lets input methods work, or not any more.
    fn allow_typing(&mut self, on: bool) {
        #[cfg(all(target_os = "android", feature = "android"))]
        if let Some(t) = &mut self.typing {
            return t.allow(on);
        }
        self.window.set_ime_allowed(on);
    }

    /// Shows screen readers what there is in the page.
    #[cfg(target_family = "wasm")]
    fn tell_page(
        &mut self,
        tree: &accesskit::TreeUpdate,
        nodes: &[AccessNode],
        focus: Option<alovira_core::Id>,
        zoom: f32,
    ) {
        if let Some(reader) = &mut self.reader
            && reader.follow(tree, zoom)
            && let Some(n) = nodes.iter().find(|n| Some(n.id) == focus)
            && let Some(typing) = &self.typing
        {
            typing.tell(&n.name, n.value.as_deref());
        }
    }

    /// Follows the caret, which is in points of the window without the zoom.
    fn sync_caret(&mut self, caret: Option<Rect>) {
        if caret == self.caret {
            return;
        }
        if caret.is_some() != self.caret.is_some() {
            self.allow_typing(caret.is_some());
        }
        if let Some(r) = caret {
            self.window.set_ime_cursor_area(
                LogicalPosition::new(r.min.x, r.min.y),
                LogicalSize::new(r.width().max(1.0), r.height().max(1.0)),
            );
        }
        #[cfg(target_family = "wasm")]
        if let Some(t) = &self.typing {
            t.follow(caret);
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
