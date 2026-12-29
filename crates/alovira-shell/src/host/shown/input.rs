//! Takes what the system tells about a window.

use std::time::Instant;

use accesskit_winit::WindowEvent as AccessEvent;
use alovira_core::Id;
use alovira_core::input::Event;
use winit::dpi::{PhysicalPosition, validate_scale_factor};
use winit::event::{ElementState, MouseButton, WindowEvent};

use super::super::window::{bytes, edge_at, rescale};
use super::{Common, Shown};
use crate::events::at;
use crate::{Program, access, display};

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
        let scale = self.scale.unwrap_or_else(|| open.window.scale_factor());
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

    /// Something happens to the window.
    pub fn window_event(&mut self, c: &mut Common<impl Program>, mut e: WindowEvent) {
        if let WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer } = &mut e
            && let Some(old) = self.scale
            && let Some(window) = self.window()
        {
            // The settings of a desktop can hold any number.
            let new = if validate_scale_factor(*scale_factor) { *scale_factor } else { old };
            self.limit_due |= rescale(window, &self.options, (old, new), inner_size_writer);
            self.scale = Some(new);
        }
        let Some(open) = &mut self.open else {
            return self.early_event(c, e);
        };
        open.access.process_event(&open.window, &e);
        let scale = self.scale.unwrap_or_else(|| open.window.scale_factor());
        match e {
            WindowEvent::RedrawRequested => {
                // X11 forgets what was under another window. Windows and macOS keep it.
                if cfg!(not(any(windows, target_os = "macos"))) && self.pace.has_lost_picture() {
                    self.expose();
                }
                self.draw(c);
            }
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
                self.pace.need_if(!new.is_empty());
                self.events.append(&mut new);
                if pasted {
                    self.paste(c);
                }
                if matches!(e, WindowEvent::Focused(true)) {
                    // Coming back from minimized does not always change the size.
                    self.pace.need();
                    self.expose();
                } else if matches!(e, WindowEvent::Focused(_)) {
                    self.expose();
                }
            }
        }
    }

    pub fn access(&mut self, e: AccessEvent) {
        self.pace.need();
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
}
