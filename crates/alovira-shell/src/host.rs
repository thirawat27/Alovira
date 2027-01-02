//! Runs a program in a window.

mod app;
mod error;
mod kept;
mod pace;
#[cfg(target_family = "wasm")]
mod page;
mod picture;
#[cfg(any(test, target_family = "wasm"))]
mod reader;
mod shown;
mod spare;
#[cfg(all(target_os = "android", feature = "android-screen-reader"))]
mod spoken;
#[cfg(any(test, target_family = "wasm", all(target_os = "android", feature = "android")))]
mod typing;
mod window;

#[cfg(any(
    feature = "dialogs",
    all(feature = "drag-files", any(windows, target_os = "macos"))
))]
use std::path::PathBuf;

use alovira_core::TextEngine;
use alovira_core::context::Command;
use alovira_wgpu::wgpu;
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::WindowId;

pub use self::app::App;
use self::error::no_window;
pub use self::error::{Error, ErrorKind};
use self::picture::Picture;
use self::shown::{Common, Shown};
use self::spare::Spare;
use self::window::is_dark;
use crate::time::Instant;
use crate::{Program, display};

enum Message {
    Wake,
    Access(nexaccess_winit::Event),
    /// The graphics card is open, or `None` when that went wrong.
    #[cfg(not(target_family = "wasm"))]
    Ready(Option<Box<Picture>>),
    /// The graphics card is open, or cannot be, in a page.
    #[cfg(target_family = "wasm")]
    Opened(Result<Box<Picture>, Error>),
    /// The browser gave what was copied.
    #[cfg(target_family = "wasm")]
    Pasted(String),
    /// What the user picked in a dialog of this name.
    #[cfg(feature = "dialogs")]
    Files(WindowId, String, Vec<PathBuf>),
    /// Files that the user pulls out of a window.
    #[cfg(all(feature = "drag-files", any(windows, target_os = "macos")))]
    Drag(WindowId, Vec<PathBuf>),
    #[cfg(feature = "tray")]
    Tray(crate::tray::Wish),
    /// What an agent wants.
    #[cfg(feature = "mcp")]
    Ask(crate::mcp::Ask),
    /// What the user chose in the menus at the top of the screen.
    #[cfg(target_os = "macos")]
    Menu(crate::menu::Choice),
}

impl From<nexaccess_winit::Event> for Message {
    fn from(e: nexaccess_winit::Event) -> Self {
        Self::Access(e)
    }
}

/// What is prepared on other threads until the window opens.
type Loading = (Beside<TextEngine>, Beside<wgpu::Instance>);

/// Work that another thread does in the meantime.
#[cfg(not(target_family = "wasm"))]
struct Beside<T>(std::thread::JoinHandle<T>);

#[cfg(not(target_family = "wasm"))]
impl<T: Send + 'static> Beside<T> {
    fn start(work: fn() -> T) -> Self {
        Self(std::thread::spawn(work))
    }

    /// What came out of it, or nothing if it went wrong.
    fn end(self) -> Option<T> {
        self.0.join().ok()
    }
}

/// Work that has to wait until its turn, because a page has only one thread.
#[cfg(target_family = "wasm")]
struct Beside<T>(fn() -> T);

#[cfg(target_family = "wasm")]
impl<T> Beside<T> {
    fn start(work: fn() -> T) -> Self {
        Self(work)
    }

    fn end(self) -> Option<T> {
        Some((self.0)())
    }
}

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
    /// Watches over the program while the phone shows another one.
    #[cfg(all(target_os = "android", feature = "android"))]
    away: Option<crate::android::Watch>,
    failed: Option<Error>,
}

impl<P: Program> Host<P> {
    fn fail(&mut self, events: &ActiveEventLoop, e: Error) {
        // There, `run` returns to nobody.
        #[cfg(target_family = "wasm")]
        page::show_error(self.windows[0].window().map(|w| &**w), &e);
        // Nor on iOS, where the program cannot even end. The screen would stay black without a word.
        #[cfg(target_os = "ios")]
        eprintln!("alovira: {e}");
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

    /// Hands the wish of an agent to its window.
    #[cfg(feature = "mcp")]
    fn welcome(&mut self, ask: crate::mcp::Ask) {
        let names: Vec<_> = self.windows.iter().map(|w| w.ctx.window().to_owned()).collect();
        match self.windows.iter_mut().find(|w| w.ctx.window() == ask.window) {
            Some(w) => w.welcome(ask),
            None => {
                let text =
                    format!("There is no such window. There are {names:?}, the main one first.");
                _ = ask.answer.send(Err(text));
            }
        }
    }

    /// Goes on with the wishes of agents in windows that the system does not ask to draw.
    #[cfg(feature = "mcp")]
    fn attend(&mut self, events: &ActiveEventLoop, now: Instant) {
        let names: Vec<_> = self.windows.iter().map(|w| w.ctx.window().to_owned()).collect();
        self.common.names = names;
        for i in 0..self.windows.len() {
            if let Some(w) = self.windows.get_mut(i)
                && w.is_overdue(now)
            {
                w.run_unseen(&mut self.common);
                self.share(i, events);
            }
        }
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

    /// Opens windows again that lost their graphics card, once it is time.
    fn reopen(&mut self, now: Instant) {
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

    /// Only Android takes the window away.
    #[cfg(target_os = "android")]
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.windows[0].leave();
        #[cfg(feature = "android")]
        {
            self.away = crate::android::Watch::new();
        }
    }

    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.windows[0].window().is_some() {
            #[cfg(target_os = "android")]
            self.windows[0].come_back();
            #[cfg(all(target_os = "android", feature = "android"))]
            {
                self.away = None;
                #[cfg(feature = "android-screen-reader")]
                self.windows[0].be_spoken(&self.common.proxy);
            }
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
            #[cfg(all(feature = "drag-files", any(windows, target_os = "macos")))]
            Message::Drag(id, files) => {
                let mut all = self.windows.iter_mut();
                if let Some(w) = all.find(|w| w.window().is_some_and(|w| w.id() == id)) {
                    w.drag_files(files);
                }
            }
            #[cfg(feature = "tray")]
            Message::Tray(wish) => {
                self.windows[0].fulfil(&mut self.common, wish);
                self.share(0, events);
            }
            #[cfg(feature = "mcp")]
            Message::Ask(ask) => self.welcome(ask),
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
            #[cfg(target_family = "wasm")]
            Message::Opened(picture) => {
                let first = &mut self.windows[0];
                let opening = first.is_opening();
                match picture {
                    Ok(p) if opening => _ = first.show(&mut self.common, Some(p)),
                    Err(e) if opening => return self.fail(events, e),
                    picture => first.reopened(&mut self.common, picture.map(|p| *p)),
                }
                self.share(0, events);
            }
            #[cfg(target_family = "wasm")]
            Message::Pasted(text) => self.windows[0].insert(text),
            #[cfg(not(target_family = "wasm"))]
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
        // Phones change that without a word, and only wake the program. While the user is elsewhere iOS
        // tries both for its pictures of the program.
        #[cfg(any(all(target_os = "android", feature = "android"), target_os = "ios"))]
        if cfg!(target_os = "android") || !self.windows[0].is_hidden() {
            let dark = is_dark(events);
            if dark != self.windows[0].ctx.system_dark {
                self.windows[0].system_theme(dark);
            }
        }
        self.windows.iter_mut().for_each(Shown::notice_loss);
        self.reopen(now);
        #[cfg(feature = "mcp")]
        self.attend(events, now);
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
        #[cfg(all(target_os = "android", feature = "android"))]
        let next = match self.away.as_mut().map(|a| a.look(now)) {
            Some(None) => return events.exit(),
            Some(look) => next.min(look).or(look),
            None => next,
        };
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
