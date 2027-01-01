//! Takes what the system tells about a window.

use alovira_core::Id;
use alovira_core::input::Event;
use nexaccess_winit::WindowEvent as AccessEvent;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::window::ResizeDirection;

use super::super::window::{bytes, edge_at};
use super::{Common, Open, Shown};
use crate::events::at;
use crate::time::Instant;
use crate::{Program, access, display};

impl Open {
    /// The edge that the pointer could pull there. A window that fills the screen has none.
    fn edge_below(&self, pointer: PhysicalPosition<f64>) -> Option<ResizeDirection> {
        let reach = Shown::EDGE * self.window.scale_factor();
        let edge = edge_at(pointer, self.window.inner_size(), reach);
        edge.filter(|_| !self.window.is_maximized() && self.window.fullscreen().is_none())
    }
}

/// Whether the user pressed the key of the phone that goes back.
#[cfg(target_os = "android")]
fn is_back(e: &WindowEvent) -> bool {
    use winit::keyboard::{Key, NamedKey};
    matches!(e, WindowEvent::KeyboardInput { event, .. }
        if event.state == ElementState::Pressed
            && event.logical_key == Key::Named(NamedKey::BrowserBack))
}

impl Shown {
    /// How far from the edge of a window without a border the user can pull at it, in points.
    const EDGE: f64 = 6.0;

    /// Lets the pointer through where no widget is, and takes it back over widgets. Outside of
    /// the window nothing has to be watched, because the system tells when it enters.
    pub(super) fn watch_gaps(&mut self) {
        if !self.options.gaps {
            return;
        }
        let Some(open) = self.open.as_mut().filter(|o| !o.through) else { return };
        let place = display::pointer().zip(open.window.inner_position().ok());
        let Some((pointer, corner)) = place else { return };
        let size = open.window.inner_size();
        let scale = open.window.scale_factor() * f64::from(self.ctx.zoom());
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

    /// Keeps what the event means for the next frame.
    fn take_input(&mut self, c: &mut Common<impl Program>, e: &WindowEvent, scale: f64) {
        let Some(open) = &mut self.open else { return };
        if matches!(e, WindowEvent::CursorLeft { .. }) {
            open.edge = None;
        }
        let (mut new, now) = (Vec::new(), Instant::now());
        let pasted = open.translator.translate(e, scale, |e| new.push((e, now)));
        self.pace.need_if(!new.is_empty());
        self.events.append(&mut new);
        if pasted {
            self.paste(c);
        }
        if matches!(e, WindowEvent::Focused(_)) {
            self.expose();
        }
    }

    /// A finger or a key may move the caret, so what the keyboard of the phone composes ends before.
    #[cfg(all(target_os = "android", feature = "android"))]
    fn settle_typed(&mut self, e: &WindowEvent) {
        let moves = match e {
            WindowEvent::Touch(t) => t.phase == winit::event::TouchPhase::Started,
            WindowEvent::KeyboardInput { event, .. } => event.state == ElementState::Pressed,
            _ => false,
        };
        let typing = self.open.as_mut().and_then(|o| o.typing.as_mut()).filter(|_| moves);
        typing.map(|t| t.settle()).into_iter().flatten().for_each(|e| self.push(e));
    }

    /// Something happens to the window.
    pub fn window_event(&mut self, c: &mut Common<impl Program>, e: WindowEvent) {
        #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
        self.take_typed();
        #[cfg(all(target_os = "android", feature = "android"))]
        self.settle_typed(&e);
        let Some(open) = &mut self.open else {
            return self.early_event(c, e);
        };
        #[cfg(target_family = "wasm")]
        if let (WindowEvent::Focused(on), Some(typing)) = (&e, &open.typing) {
            if *on {
                typing.canvas_has_focus();
            } else if typing.is_on() {
                // The canvas gave it to the field that takes its text.
                return;
            }
        }
        open.access.process_event(&open.window, &e);
        #[cfg(target_os = "android")]
        if is_back(&e) {
            self.back = true;
            return self.push(Event::Key(alovira_core::input::Key::Escape));
        }
        // The user may have closed the keyboard, and taps the field to have it again.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if matches!(&e, WindowEvent::Touch(t) if t.phase == winit::event::TouchPhase::Ended)
            && open.caret.is_some()
        {
            open.allow_typing(true);
        }
        let scale = open.window.scale_factor() * f64::from(self.ctx.zoom());
        match e {
            WindowEvent::RedrawRequested => self.draw(c),
            WindowEvent::CloseRequested => {
                self.pace.need();
                self.close(c);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if open.window.is_maximized() {
                    // It has no edges to pull now, and the pointer may not have moved.
                    open.edge = None;
                }
                self.pace.need();
                self.expose();
            }
            WindowEvent::Occluded(hidden) => {
                open.occluded = hidden;
                self.pace.need_if(!hidden);
                self.expose();
            }
            WindowEvent::ThemeChanged(_) => self.pace.need(),
            WindowEvent::CursorMoved { position, .. } => {
                let free = self.options.frameless && self.options.resizable;
                open.edge = open.edge_below(position).filter(|_| free);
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
            e => self.take_input(c, &e, scale),
        }
    }

    pub fn access(&mut self, e: AccessEvent) {
        self.pace.need();
        match e {
            AccessEvent::InitialTreeRequested => self.ctx.set_accessibility(true),
            AccessEvent::AccessibilityDeactivated => self.ctx.set_accessibility(false),
            AccessEvent::ActionRequested(r) => {
                if let Some((id, what)) =
                    access::request(r, self.open.as_ref().map_or(&[], |o| &o.told))
                {
                    self.ctx.access_request(Id::from_value(id), what);
                    self.touched = true;
                }
            }
        }
    }
}
