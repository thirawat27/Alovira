//! Runs a program in a window.

mod kept;
mod pace;
mod picture;
mod shown;
mod spare;
mod window;

use std::fmt;
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::Instant;

use alovira_core::context::{Command, Waker};
use alovira_core::{Color, Context, TextEngine, Theme, Ui};
use alovira_wgpu::{Gpu, GpuError, Power, Quality, wgpu};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use self::kept::Kept;
use self::picture::Picture;
use self::shown::{Common, Shown};
use self::spare::Spare;
use self::window::is_dark;
use crate::clipboard::Clipboard;
use crate::{Options, Place, Program, TitleBarColors, display};

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// There is no connection to the window system, for example because there is no screen.
    WindowSystem,
    /// The system gave no window.
    Window,
    /// No graphics card can draw. Most often its driver is missing or too old.
    GraphicsCard,
    /// The window system stopped while the program ran.
    Stopped,
}

/// Why a program could not start or go on. Its text is for people, and [`Error::kind`] for the
/// program.
#[derive(Clone, Debug)]
pub struct Error {
    kind: ErrorKind,
    text: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, text: impl fmt::Display) -> Self {
        Self { kind, text: text.to_string() }
    }

    /// What went wrong.
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Error {}

impl From<GpuError> for Error {
    fn from(e: GpuError) -> Self {
        Self::new(ErrorKind::GraphicsCard, e)
    }
}

fn no_window(e: impl fmt::Display) -> Error {
    Error::new(ErrorKind::Window, format_args!("no window: {e}"))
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

    /// Starts light or dark like the system, and changes when the system does, on Windows and
    /// macOS. Elsewhere it is as [`App::theme`] says. Until the system changes the next time, the
    /// program may choose something else. [`Context::system_dark`] tells what the system has.
    pub fn follow_system_theme(mut self) -> Self {
        self.0.follow_system = true;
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

    /// Adds menus: at the top of the screen on macOS, next to the one with the name of the program,
    /// and as a bar at the top of the first window on other systems. The program has the space below
    /// that bar, which is [`Ui::area`], while [`Context::screen`] is still the whole window.
    pub fn menu_bar(mut self, menus: crate::MenuBar) -> Self {
        self.0.menu_bar = Some(menus);
        self
    }

    /// Puts an icon with a menu into the tray next to the clock.
    #[cfg(feature = "tray")]
    pub fn tray(mut self, tray: crate::Tray) -> Self {
        self.0.tray = Some(tray);
        self
    }

    /// Name that the system knows the program by, such as `Example.Player`. On Windows, messages
    /// of [`Context::notify`] carry the name and the icon of the shortcut in the start menu that
    /// has this name as its `AppUserModelID`, which is something for the installer. They do not
    /// appear when there is none, and come in the name of PowerShell without this.
    #[cfg(feature = "notifications")]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.0.id = Some(id.into());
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
        let events = EventLoop::<Message>::with_user_event().build().map_err(|e| {
            let text = format_args!("no connection to the window system: {e}");
            Error::new(ErrorKind::WindowSystem, text)
        })?;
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
        let common = Common {
            program,
            proxy,
            clipboard: Clipboard::default(),
            trace,
            theme: (ctx.theme.clone(), 0),
            news: false,
            images: Vec::new(),
            asked: Vec::new(),
        };
        let mut first = Shown::new(self.0, ctx);
        first.kept = first.options.remember.as_deref().map(Kept::open);
        let mut host = Host {
            windows: vec![first],
            common,
            loading: Some((fonts, instance)),
            spare: Spare::default(),
            #[cfg(feature = "tray")]
            tray: None,
            #[cfg(target_os = "macos")]
            _menu: None,
            failed: None,
        };
        events.run_app(&mut host).map_err(|e| {
            Error::new(ErrorKind::Stopped, format_args!("the window system stopped: {e}"))
        })?;
        host.failed.map_or(Ok(()), Err)
    }
}

enum Message {
    Wake,
    Access(accesskit_winit::Event),
    /// The graphics card is open, or `None` when that went wrong.
    Ready(Option<Box<Picture>>),
    /// What the user picked in a dialog of this name.
    #[cfg(feature = "dialogs")]
    Files(WindowId, String, Vec<PathBuf>),
    #[cfg(feature = "tray")]
    Tray(crate::tray::Wish),
    /// What the user chose in the menus at the top of the screen.
    #[cfg(target_os = "macos")]
    Menu(crate::menu::Choice),
}

impl From<accesskit_winit::Event> for Message {
    fn from(e: accesskit_winit::Event) -> Self {
        Self::Access(e)
    }
}

/// What is prepared on other threads until the window opens.
type Loading = (JoinHandle<TextEngine>, JoinHandle<wgpu::Instance>);

struct Host<P> {
    /// The first one is the main window, with which the program ends.
    windows: Vec<Shown>,
    common: Common<P>,
    loading: Option<Loading>,
    spare: Spare,
    #[cfg(feature = "tray")]
    tray: Option<crate::tray::Installed>,
    /// Its items work as long as it is here.
    #[cfg(target_os = "macos")]
    _menu: Option<muda::Menu>,
    failed: Option<Error>,
}

impl<P: Program> Host<P> {
    fn fail(&mut self, events: &ActiveEventLoop, e: Error) {
        self.failed = Some(e);
        events.exit();
    }

    #[cfg(feature = "tray")]
    fn put_into_tray(&mut self) {
        let o = &self.windows[0].options;
        let Some(tray) = &o.tray else { return };
        let proxy = self.common.proxy.clone();
        // It can only fail when the program is ending anyway.
        let tell = move |wish| _ = proxy.send_event(Message::Tray(wish));
        self.tray = tray.install(o.icon.as_ref(), tell);
        // Without the icon nobody could bring a hidden window back.
        self.windows[0].hides = self.tray.is_some() && tray.keeps_running();
    }

    /// Carries out what a window asked for that concerns others too.
    fn share(&mut self, from: usize, events: &ActiveEventLoop) {
        let c = &mut self.common;
        let (news, images) = (std::mem::take(&mut c.news), std::mem::take(&mut c.images));
        for (_, w) in self.windows.iter_mut().enumerate().filter(|(i, _)| *i != from) {
            if let Some(p) = &mut w.picture {
                images.iter().for_each(|c| p.renderer.apply(c));
            }
            w.pace.need_if(news || !images.is_empty());
        }
        self.open_and_close(events);
    }

    /// Opens and closes the windows that the program asked for.
    fn open_and_close(&mut self, events: &ActiveEventLoop) {
        let c = &mut self.common;
        // While the graphics card is gone, new windows wait for it.
        if !c.asked.is_empty() && self.windows[0].can_share() {
            for command in std::mem::take(&mut c.asked) {
                let named = |name: &str, all: &[Shown]| {
                    all.iter().position(|w| !w.closing && w.ctx.window() == name)
                };
                match command {
                    Command::OpenWindow(new) => match named(&new.name, &self.windows) {
                        Some(i) => self.windows[i].come_forward(),
                        None => match self.windows[0].open_beside(c, events, new) {
                            Ok(w) => self.windows.push(w),
                            Err(e) => {
                                self.windows[0].remark(c, &format!("a window did not open: {e}"));
                            }
                        },
                    },
                    Command::CloseWindow(name) => {
                        if let Some(i) = named(&name, &self.windows) {
                            self.windows[i].closing = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.windows[0].closing {
            events.exit();
        } else {
            self.windows.retain(|w| !w.closing);
        }
    }
}

impl<P: Program> ApplicationHandler<Message> for Host<P> {
    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.windows.iter_mut().for_each(Shown::tick);
        }
    }

    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.windows[0].window().is_some() {
            return;
        }
        let loading = self.loading.take();
        // Before the program could put its own there. Without this one, that of winit stays.
        #[cfg(target_os = "macos")]
        {
            self._menu = crate::menu::install(self.windows[0].options.menu_bar.as_ref()).ok();
        }
        match self.windows[0].create(&mut self.common, events, loading) {
            Ok(()) => {
                #[cfg(target_os = "macos")]
                {
                    let proxy = self.common.proxy.clone();
                    // It can only fail when the program is ending anyway.
                    crate::menu::listen(move |c| _ = proxy.send_event(Message::Menu(c)));
                }
                #[cfg(feature = "tray")]
                self.put_into_tray();
                self.share(0, events);
            }
            Err(e) => self.fail(events, e),
        }
    }

    fn user_event(&mut self, events: &ActiveEventLoop, m: Message) {
        match m {
            Message::Wake => self.windows.iter_mut().for_each(|w| w.pace.need()),
            #[cfg(feature = "dialogs")]
            Message::Files(id, name, files) => {
                let mut all = self.windows.iter_mut();
                if let Some(w) = all.find(|w| w.window().is_some_and(|w| w.id() == id)) {
                    w.answer_dialog(name, files);
                }
            }
            #[cfg(feature = "tray")]
            Message::Tray(wish) => {
                self.windows[0].fulfil(&mut self.common, wish);
                self.share(0, events);
            }
            #[cfg(target_os = "macos")]
            Message::Menu(choice) => {
                self.windows[0].choose(&mut self.common, choice);
                self.share(0, events);
            }
            Message::Access(e) => {
                let mut all = self.windows.iter_mut();
                if let Some(w) = all.find(|w| w.window().is_some_and(|w| w.id() == e.window_id)) {
                    w.access(e.window_event);
                }
            }
            Message::Ready(picture) => match self.windows[0].show(&mut self.common, picture) {
                Ok(()) => self.share(0, events),
                Err(e) => self.fail(events, e),
            },
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let mut all = self.windows.iter();
        // The last events of a window may arrive after it was closed.
        let Some(i) = all.position(|w| w.window().is_some_and(|w| w.id() == id)) else { return };
        let turn = matches!(e, WindowEvent::RedrawRequested);
        if matches!(e, WindowEvent::ThemeChanged(_) | WindowEvent::Focused(true)) {
            // Not every system tells it to a window with a theme of its own. It cannot change
            // without the user going elsewhere, though.
            let dark = is_dark(events);
            self.windows.iter_mut().for_each(|w| w.system_theme(dark));
        }
        self.windows[i].window_event(&mut self.common, e);
        self.share(i, events);
        if cfg!(windows) && turn {
            // Windows lets the front one draw as often as it likes before the others get a turn.
            for k in (0..self.windows.len()).filter(|k| *k != i) {
                if let Some(w) = self.windows.get_mut(k) {
                    w.draw_if_waiting(&mut self.common);
                    self.share(k, events);
                }
            }
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let now = Instant::now();
        self.windows.iter_mut().for_each(Shown::notice_loss);
        for i in 0..self.windows.len() {
            if self.windows[i].reopen_at.is_none_or(|t| t > now) {
                continue;
            }
            // The first window looks for a card, and the others draw with the same.
            match self.windows.split_first_mut() {
                Some((first, _)) if i == 0 => first.reopen(&mut self.common),
                Some((first, others)) => others[i - 1].draw_like(first),
                None => {}
            }
        }
        // A window that just opened may have had news for all of them.
        self.share(usize::MAX, events);
        let next = self.windows.iter_mut().filter_map(Shown::wait).min();
        if cfg!(windows) && self.windows[0].has_shown() {
            let rests = self.windows.iter().all(|w| !w.pace.is_needed());
            let hidden = self.windows.iter().all(Shown::is_hidden);
            if self.spare.look(now, rests, hidden) {
                display::give_memory_back();
            }
        }
        let next = next.into_iter().chain(self.spare.wake_at().filter(|t| *t > now)).min();
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    /// macOS ends the program after this when the user quits it from the Dock, and `run` never
    /// returns.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(kept) = &self.windows[0].kept {
            // A full disk must not turn the end of the program into an error.
            _ = kept.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_follows_the_system_only_when_asked() {
        let shown = |app: App| Shown::new(app.0, Context::new(TextEngine::from_fonts([])));
        let mut w = shown(App::new("Follows").follow_system_theme());
        w.system_theme(None);
        assert!(!w.ctx.theme.dark && w.ctx.system_dark.is_none(), "the system does not tell");
        w.system_theme(Some(true));
        assert!(w.ctx.theme.dark && w.ctx.system_dark == Some(true));
        // What the program chose stays until the system changes.
        w.ctx.theme.dark = false;
        w.pace.describe();
        w.system_theme(Some(true));
        assert!(!w.ctx.theme.dark && !w.pace.is_needed());
        w.system_theme(Some(false));
        w.system_theme(Some(true));
        assert!(w.ctx.theme.dark && w.pace.is_needed());

        let mut w = shown(App::new("Does not"));
        w.system_theme(Some(true));
        assert!(!w.ctx.theme.dark && w.ctx.system_dark == Some(true));
    }

    #[test]
    fn a_small_window_is_not_made_larger() {
        let app = App::new("Small").size(300.0, 210.0);
        assert_eq!(app.0.min_size, (300.0, 210.0));
        let app = App::new("Large").size(900.0, 210.0);
        assert_eq!(app.0.min_size, (480.0, 210.0));
        let app = App::new("Own").size(900.0, 700.0).min_size(600.0, 500.0);
        assert_eq!(app.0.min_size, (600.0, 500.0));
    }

    /// The kind is for the program. People read the same text as before there were kinds.
    #[test]
    fn errors_tell_what_went_wrong() {
        let e = Error::from(GpuError::NoAdapter("nothing here".into()));
        assert_eq!(e.kind(), ErrorKind::GraphicsCard);
        assert_eq!(e.to_string(), "no usable graphics adapter: nothing here");
        let e = no_window("too many");
        assert_eq!((e.kind(), e.to_string().as_str()), (ErrorKind::Window, "no window: too many"));
    }
}
