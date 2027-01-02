//! Opens a window and its graphics card, also again after the card was lost.

#[cfg(not(target_family = "wasm"))]
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use alovira_core::{Context, NewWindow};
use alovira_wgpu::{Gpu, wgpu};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use super::super::kept::Kept;
#[cfg(target_family = "wasm")]
use super::super::page;
use super::super::picture::Picture;
#[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
use super::super::typing::Typing;
#[cfg(not(target_family = "wasm"))]
use super::super::window::card_of;
#[cfg(not(target_family = "wasm"))]
use super::super::window::size_of;
use super::super::window::{attributes, beside, bytes, fit, is_dark, set_title_bar};
use super::super::{Beside, Error, ErrorKind, Loading, Message, no_window};
use super::{Common, Open, Shown};
use crate::access::Adapter;
use crate::time::{Duration, Instant};
use crate::{ONE_WINDOW, Options, Program, display};

impl Shown {
    /// How long to wait before looking for a graphics card again.
    const RETRY: Duration = Duration::from_secs(1);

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
        let window = events.create_window(attributes(o)).map_err(no_window)?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, c.proxy.clone());
        fit(&window, o.position, shape.and_then(|s| s.corner));
        if shape.is_some_and(|s| s.maximized && o.resizable) {
            window.set_maximized(true);
        }
        #[cfg(feature = "unstable")]
        c.program.window_created(&window);

        // Drivers for Windows take most of a second. The window already appears in its color.
        if cfg!(windows) && o.visible && !o.see_through {
            self.ctx.follow_theme();
            set_title_bar(&window, self.ctx.theme.dark, o.title_bar);
            window.set_visible(true);
            display::fill(&window, bytes(self.ctx.clear));
        }

        let (fonts, instance) = loading.map_or((None, None), |(f, i)| (Some(f), i.end()));
        let instance = instance.unwrap_or_else(Gpu::instance);
        self.window = Some((window.clone(), access));

        let beside = self.connect(c, window.clone(), instance);
        self.ctx.text = fonts.and_then(Beside::end).unwrap_or_default();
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
        let picture = self
            .picture
            .as_ref()
            .ok_or_else(|| Error::new(ErrorKind::GraphicsCard, "no graphics card"))?;
        if ONE_WINDOW {
            return Err(no_window("a page or a phone has only one"));
        }
        let options = Options::beside(&self.options, &new);
        let window = events.create_window(attributes(&options)).map_err(no_window)?;
        let window = Arc::new(window);
        // This has to happen before the window is shown.
        let access = Adapter::with_event_loop_proxy(events, &window, c.proxy.clone());
        fit(&window, options.position, self.window().and_then(|w| beside(w, &window)));
        set_title_bar(&window, c.theme.0.dark, options.title_bar);
        #[cfg(feature = "unstable")]
        c.program.window_created(&window);

        let picture = picture.beside(&window, &options)?;
        let mut ctx = Context::new(self.ctx.text.same_fonts());
        ctx.theme.clone_from(&c.theme.0);
        ctx.waker.clone_from(&self.ctx.waker);
        ctx.system_dark = self.ctx.system_dark;
        ctx.set_zoom(self.ctx.zoom());
        ctx.set_window(new.name);
        let mut new = Self::new(options, ctx);
        new.theme = c.theme.1;
        new.picture = Some(picture);
        new.open = Some(Open::new(window.clone(), access));
        // Its first frame is ready before it appears.
        new.draw(c);
        window.set_visible(true);
        window.focus_window();
        new.pace.need();
        Ok(new)
    }

    /// Opens the graphics card for a window on another thread, and returns whether that happens.
    ///
    /// Drivers for Windows take hundreds of milliseconds to connect a card to a window. The first
    /// frame is described in the meantime. Nothing here waits for the other thread, because the
    /// driver may send messages to the window, which this one has to answer. A see-through window
    /// may need a second surface, and only this thread can create those.
    #[cfg(not(target_family = "wasm"))]
    fn connect(
        &mut self,
        c: &Common<impl Program>,
        window: Arc<Window>,
        instance: wgpu::Instance,
    ) -> bool {
        let o = &self.options;
        let (size, power, card) = (size_of(&window), o.power, card_of(&window));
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

    /// Opens the graphics card for a page, which cannot wait for it. That always happens beside the rest.
    #[cfg(target_family = "wasm")]
    fn connect(
        &mut self,
        c: &Common<impl Program>,
        window: Arc<Window>,
        instance: wgpu::Instance,
    ) -> bool {
        let proxy = c.proxy.clone();
        page::open_picture(instance, window, &self.options, move |m| _ = proxy.send_event(m));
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
            #[cfg(not(target_family = "wasm"))]
            None => {
                let instance = self.instance.take().unwrap_or_else(Gpu::instance);
                self.open_picture(&window, instance)?
            }
            #[cfg(target_family = "wasm")]
            None => return Ok(()),
        };
        let visible = self.options.visible;
        self.keep(c, picture);
        self.open = Some(Open::new(window.clone(), access));
        #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
        if let Some(open) = &mut self.open {
            let proxy = c.proxy.clone();
            // It can only fail when the program is ending anyway.
            open.typing = Typing::new(window.clone(), move || _ = proxy.send_event(Message::Wake));
            #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
            open.be_spoken(&c.proxy);
            #[cfg(target_family = "wasm")]
            {
                let (proxy, label) = (c.proxy.clone(), self.ctx.theme.words.screen_reader);
                let wake = move || _ = proxy.send_event(Message::Wake);
                open.reader = super::super::reader::Reader::new(&window, label, wake);
            }
        }
        // Where the window does not appear early, its first frame is ready before it does.
        self.draw(c);
        if visible {
            window.set_visible(true);
        }
        for e in std::mem::take(&mut self.early) {
            self.window_event(c, e);
        }
        self.pace.need();
        Ok(())
    }

    /// Opens a graphics card for a window and waits for it.
    #[cfg(not(target_family = "wasm"))]
    fn open_picture(
        &self,
        window: &Arc<Window>,
        instance: wgpu::Instance,
    ) -> Result<Picture, Error> {
        let o = &self.options;
        let card = card_of(window);
        let open = Gpu::for_window(instance, window.clone(), o.power, card, o.see_through);
        let (surface, gpu) = pollster::block_on(open)?;
        Picture::new(surface, gpu, size_of(window), (o.vsync, o.quality, o.see_through))
    }

    /// Draws with this picture from now on.
    fn keep(&mut self, c: &Common<impl Program>, picture: Picture) {
        let proxy = c.proxy.clone();
        // It can only fail when the program is ending anyway.
        picture.watch(move || _ = proxy.send_event(Message::Wake));
        self.picture = Some(picture);
    }

    /// Draws on the graphics card of another window from now on, after the last one was lost.
    pub fn draw_like(&mut self, first: &Self) {
        let picture = first.picture.as_ref().filter(|p| !p.is_lost_by_now());
        let picture = picture.zip(self.open.as_ref());
        let new = picture.and_then(|(p, open)| p.beside(&open.window, &self.options).ok());
        self.reopen_at = new.is_none().then(|| Instant::now() + Self::RETRY);
        self.picture = new;
        self.pace.need();
    }

    /// Opens a graphics card again after the last one was lost. A driver that is being replaced is
    /// missing for some seconds, so this tries until it works.
    pub fn reopen(&mut self, c: &mut Common<impl Program>) {
        let Some(open) = &self.open else { return };
        let window = open.window.clone();
        #[cfg(target_family = "wasm")]
        {
            // The answer comes to `reopened`.
            self.reopen_at = None;
            let proxy = c.proxy.clone();
            page::open_picture(Gpu::instance(), window, &self.options, move |m| {
                _ = proxy.send_event(m)
            });
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let picture = self.open_picture(&window, Gpu::quick_instance());
            self.reopened(c, picture);
        }
    }

    /// The phone shows another program, and takes the window away. Its card and images stay.
    #[cfg(target_os = "android")]
    pub fn leave(&mut self) {
        if let Some(p) = &mut self.picture {
            p.leave();
        }
    }

    /// Screen readers look at the window that is new.
    #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
    pub fn be_spoken(&mut self, proxy: &winit::event_loop::EventLoopProxy<Message>) {
        if let Some(open) = &mut self.open {
            open.be_spoken(proxy);
        }
    }

    /// The phone shows this program again, in a new window.
    #[cfg(target_os = "android")]
    pub fn come_back(&mut self) {
        let (Some(open), Some(picture)) = (&self.open, &mut self.picture) else { return };
        if !picture.come_back(&open.window) {
            // Another card may be able to.
            (self.picture, self.reopen_at) = (None, Some(Instant::now()));
        }
        self.pace.need();
    }

    /// There is a graphics card again, or still none.
    pub fn reopened(&mut self, c: &mut Common<impl Program>, picture: Result<Picture, Error>) {
        match picture {
            Ok(picture) => {
                self.remark(c, "opened the graphics card again");
                self.keep(c, picture);
                self.reopen_at = None;
                self.pace.need();
                c.program.images_lost(&mut self.ctx);
            }
            Err(e) => {
                self.remark(c, &format!("the graphics card is gone: {e}"));
                self.reopen_at = Some(Instant::now() + Self::RETRY);
            }
        }
    }

    /// Whether other windows can be opened on its graphics card.
    pub fn can_share(&mut self) -> bool {
        if self.picture.as_ref().is_some_and(Picture::is_lost_by_now) {
            self.notice_loss();
        }
        self.picture.is_some()
    }

    /// Takes leave of a graphics card that is gone. The window can only have one surface, so this
    /// one goes before there is another.
    pub fn notice_loss(&mut self) {
        if self.picture.as_ref().is_some_and(Picture::is_lost) {
            (self.picture, self.reopen_at) = (None, Some(Instant::now()));
        }
    }
}
