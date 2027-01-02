//! Puts an interface into a program that has its own window and its own graphics.

use alovira_core::context::{Command, FrameOutput, Repaint};
use alovira_core::input::{Event, Touch};
use alovira_core::{Color, Context, Cursor, ImageId, Rect, TextEngine, rect, vec2};
use alovira_wgpu::{Renderer, Stats, wgpu};
use winit::event::WindowEvent;

use crate::clipboard::Clipboard;
use crate::events::{Translator, open_url};
use crate::time::Instant;
use crate::{Program, viewport};

/// An interface inside of a program that already draws with wgpu, such as a game or a viewer.
///
/// Give it the events of the window, the picture of the program, and a place to draw. Glass bends
/// that picture like everything else behind it:
///
/// ```no_run
/// use alovira_shell::Embedded;
/// use alovira_wgpu::wgpu;
/// use alovira_widgets::Widgets;
///
/// fn frame(ui: &mut Embedded, game: &wgpu::TextureView, screen: &wgpu::TextureView) {
///     ui.set_backdrop(Some(game));
///     let mut resume = false;
///     ui.draw(screen, (1280, 720), 1.0, &mut |ui: &mut alovira_core::Ui| {
///         resume = ui.prominent_button("Resume").clicked();
///     });
/// }
/// ```
pub struct Embedded {
    /// State of the interface, with its theme.
    pub ctx: Context,
    /// Draws the frames, and shows textures of the program with [`Renderer::set_texture`].
    pub renderer: Renderer,
    backdrop: ImageId,
    has_backdrop: bool,
    translator: Translator,
    events: Vec<Event>,
    start: Instant,
    /// Whether the press that goes on now began on the interface.
    owns_press: Option<bool>,
    clipboard: Clipboard,
}

/// What came out of a frame, for the program around.
#[derive(Debug)]
#[non_exhaustive]
pub struct Painted {
    /// When the interface needs its next frame. A program that draws all the time may ignore it.
    pub repaint: Repaint,
    /// Shape of the pointer while [`Context::wants_pointer`] is true. [`crate::cursor_icon`] has
    /// the one of winit.
    pub cursor: Cursor,
    /// Caret of the text field with the focus, in points. An input method should be on while there
    /// is one.
    pub text_caret: Option<Rect>,
    /// What the interface asks of the window, such as to close it.
    pub commands: Vec<Command>,
    /// What the frame took.
    pub stats: Stats,
}

impl Embedded {
    /// An interface for targets of this format. It should not be an sRGB format, because colors
    /// are mixed as they are. A surface of such a format can still give a plain view, with
    /// `view_formats`.
    ///
    /// The device needs the default limits of wgpu. Looking for the fonts of the system takes a
    /// moment, so make it before the first frame.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, target: wgpu::TextureFormat) -> Self {
        let mut ctx = Context::new(TextEngine::new());
        let backdrop = ctx.new_image();
        Self {
            ctx,
            renderer: Renderer::new(device, queue, target),
            backdrop,
            has_backdrop: false,
            translator: Translator::default(),
            events: Vec::new(),
            start: Instant::now(),
            owns_press: None,
            clipboard: Clipboard::default(),
        }
    }

    /// The picture behind the interface, which fills the window. Call it in every frame in which
    /// the picture is new. [`Renderer::set_texture`] tells what the texture has to be like. Without
    /// one, the window has the color of [`Context::clear`].
    pub fn set_backdrop(&mut self, view: Option<&wgpu::TextureView>) {
        self.has_backdrop = view.is_some();
        match view {
            Some(v) => self.renderer.set_texture(self.backdrop, v),
            None => self.renderer.apply(&Command::RemoveImage(self.backdrop)),
        }
    }

    /// Hands on an event of a window of winit. Returns whether it belongs to the interface, so
    /// that the program should not react to it.
    pub fn window_event(&mut self, e: &WindowEvent, scale: f64) -> bool {
        let mut new = Vec::new();
        let scale = scale * f64::from(self.ctx.zoom());
        let pasted = self.translator.translate(e, scale, |e| new.push(e));
        let mut taken = pasted && self.ctx.wants_keyboard();
        if taken {
            self.paste();
        }
        for e in new {
            taken |= self.event(e);
        }
        taken
    }

    /// Hands on an event, for windows that are not made by winit. With a [`Context::zoom`], places are divided by
    /// it. Returns whether it belongs to
    /// the interface.
    pub fn event(&mut self, e: Event) -> bool {
        let taken = match &e {
            Event::PointerDown | Event::Touch(Touch::Down, _) => {
                let own = match &e {
                    Event::Touch(_, p) => self.ctx.is_widget_at(*p),
                    _ => self.is_over(),
                };
                *self.owns_press.insert(own)
            }
            // A press belongs to where it began until it ends.
            Event::PointerMoved(p) | Event::Touch(Touch::Moved, p) => {
                self.owns_press.unwrap_or_else(|| self.ctx.is_widget_at(*p))
            }
            Event::PointerUp | Event::Touch(Touch::Up | Touch::Canceled, _) => {
                self.owns_press.take().unwrap_or(false)
            }
            Event::SecondaryClick | Event::MiddleClick | Event::Scroll(_) => self.is_over(),
            Event::Pinch(p) => self.ctx.is_widget_at(p.center),
            Event::Key(_) | Event::Text(_) | Event::Compose(..) | Event::Paste(_) => {
                self.ctx.wants_keyboard()
            }
            #[cfg(feature = "clipboard-images")]
            Event::PasteImage(_) => self.ctx.wants_keyboard(),
            _ => false,
        };
        // The interface needs to see a press elsewhere, which closes menus, but must not be
        // dragged along by it.
        self.events.push(e);
        taken
    }

    /// Whether the pointer is over a widget, also when it only just got there.
    fn is_over(&self) -> bool {
        let moved = self.events.iter().rev().find_map(|e| match e {
            Event::PointerMoved(p) => Some(Some(*p)),
            Event::PointerLeft => Some(None),
            _ => None,
        });
        moved.unwrap_or(self.ctx.input.pointer).is_some_and(|p| self.ctx.is_widget_at(p))
    }

    /// Runs the interface and draws it over all of `target`, whose size is in pixels. `scale` is
    /// the number of pixels per point.
    pub fn draw(
        &mut self,
        target: &wgpu::TextureView,
        size: (u32, u32),
        scale: f32,
        program: &mut impl Program,
    ) -> Painted {
        self.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let zoom = self.ctx.zoom();
        let viewport = viewport(size, scale).zoomed(zoom);
        let backdrop = self.has_backdrop.then_some(self.backdrop);
        let events = std::mem::take(&mut self.events);
        let out = self.ctx.run(viewport, self.start.elapsed().as_secs_f64(), events, |ctx| {
            alovira_widgets::run(ctx, |ui| {
                if let Some(image) = backdrop {
                    // A little too large, because edges are soft and this one must not be.
                    let (all, edge) = (ui.area(), 2.0);
                    let part = rect(0.0, 0.0, 1.0, 1.0);
                    let part = part.expand2(vec2(edge / all.width(), edge / all.height()));
                    let whole = all.expand(edge);
                    ui.painter().image_part(whole, 0.0, image, part, Color::WHITE);
                }
                program.ui(ui);
            });
        });
        out.commands.iter().for_each(|c| self.renderer.apply(c));
        let stats = self.renderer.render(target, viewport, &out, &mut self.ctx.text);
        let FrameOutput { commands, repaint, cursor, text_caret, .. } = out;
        let text_caret = text_caret.map(|r| Rect::from_min_max(r.min * zoom, r.max * zoom));
        let commands = commands.into_iter().filter_map(|c| self.command(c)).collect();
        let waiting = self.renderer.is_measuring() || !self.events.is_empty();
        // What lies behind glass is known a little later, and may change the color of its text.
        let repaint = if waiting { Repaint::Now } else { repaint };
        Painted { repaint, cursor, text_caret, commands, stats }
    }

    /// Carries out what needs no window, and returns the rest.
    fn command(&mut self, c: Command) -> Option<Command> {
        match c {
            Command::Copy(text) => self.clipboard.copy(text),
            #[cfg(feature = "clipboard-images")]
            Command::CopyImage(image) => self.clipboard.copy_image(&image),
            Command::Paste => self.paste(),
            Command::OpenUrl(url) => open_url(&url),
            Command::UploadImage { .. } | Command::RemoveImage(_) => {}
            other => return Some(other),
        }
        None
    }

    fn paste(&mut self) {
        self.events.extend(crate::clipboard::pasted(&mut self.clipboard));
    }
}
