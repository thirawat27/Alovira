//! What a program chooses before its window opens.

use std::path::PathBuf;

use alovira_core::context::Waker;
use alovira_core::{Color, Context, TextEngine, Theme, Ui};
use alovira_wgpu::{Gpu, Power, Quality};
use winit::event_loop::EventLoop;

use super::error::{Error, ErrorKind};
use super::kept::Kept;
use super::shown::{Common, Shown};
use super::spare::Spare;
use super::{Beside, Host, Message};
use crate::clipboard::Clipboard;
use crate::{Options, Place, Program, TitleBarColors};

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

    /// Starts light or dark like the system, and changes when the system does, on Windows, on macOS,
    /// on Android and in browsers. Elsewhere it is as [`App::theme`] says. Until the system changes the
    /// next time, the program may choose something else. [`Context::system_dark`] tells what the system
    /// has.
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

    /// Starts without showing the window, until
    /// [`Command::ShowWindow`](alovira_core::context::Command::ShowWindow).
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

    /// Lets an agent on this computer see the program and use it. The program also runs when another one
    /// has the port, and says so on the standard error stream.
    #[cfg(feature = "mcp")]
    pub fn mcp(mut self, mcp: crate::Mcp) -> Self {
        self.0.mcp = Some(mcp);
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
    ///
    /// In a browser and on iOS it never returns, and what follows it does not run.
    pub fn run(self, ui: impl FnMut(&mut Ui)) -> Result<(), Error> {
        self.run_program(ui)
    }

    /// Like [`App::run`], for a [`Program`] that also takes part in the start and the end.
    pub fn run_program(self, program: impl Program) -> Result<(), Error> {
        #[cfg(target_family = "wasm")]
        super::page::tell_panics();
        // These take long and need no window, so they run beside its creation.
        let fonts = Beside::start(TextEngine::new);
        let instance = Beside::start(Gpu::quick_instance);
        let mut events = EventLoop::<Message>::with_user_event();
        #[cfg(all(target_os = "android", feature = "android"))]
        crate::android::connect(&mut events)?;
        let events = events.build().map_err(|e| {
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
            #[cfg(feature = "mcp")]
            names: Vec::new(),
        };
        #[cfg(feature = "mcp")]
        if let Some(mcp) = self.0.mcp.clone() {
            let proxy = common.proxy.clone();
            let send = move |ask| proxy.send_event(Message::Ask(ask)).is_ok();
            match mcp.open(&self.0.title, send) {
                Ok(port) => {
                    eprintln!("alovira: agents find this program at http://127.0.0.1:{port}/mcp")
                }
                Err(e) => eprintln!("alovira: agents cannot connect: {e}"),
            }
        }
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
            #[cfg(all(target_os = "android", feature = "android"))]
            away: None,
            failed: None,
        };
        events.run_app(&mut host).map_err(|e| {
            Error::new(ErrorKind::Stopped, format_args!("the window system stopped: {e}"))
        })?;
        host.failed.map_or(Ok(()), Err)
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
}
