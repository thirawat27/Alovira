//! What winit reports, in the words of Alovira, and what else two kinds of hosts share.

mod fingers;
mod keys;
mod web;

use alovira_core::input::{Event, Key, Modifiers, Pinch};
use alovira_core::{Cursor, Vec2, vec2};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{ModifiersState, PhysicalKey};
use winit::window::CursorIcon;

use self::fingers::Fingers;
use self::keys::{makes_shortcut, meant, plain, takes_letters};
#[cfg(feature = "print")]
pub use self::web::open_file;
pub use self::web::open_url;

/// A place in points.
pub fn at(p: PhysicalPosition<f64>, scale: f64) -> Vec2 {
    vec2((p.x / scale) as f32, (p.y / scale) as f32)
}

fn modifiers(s: ModifiersState) -> Modifiers {
    Modifiers {
        shift: s.shift_key(),
        ctrl: s.control_key(),
        alt: s.alt_key(),
        command: if cfg!(target_family = "wasm") {
            // The page may be open on any system. The other key does nothing there.
            s.control_key() || s.super_key()
        } else if cfg!(target_os = "macos") {
            s.super_key()
        } else {
            s.control_key()
        },
    }
}

/// Turns the events of a window into input.
#[derive(Debug, Default)]
pub struct Translator {
    modifiers: Modifiers,
    fingers: Fingers,
    /// Where the pointer is, for what touch pads tell without a place.
    pointer: Vec2,
    /// The keys that are down, by their place, because what one types can change until it is let go.
    down: Vec<(PhysicalKey, Key)>,
}

impl Translator {
    /// Hands the input that an event stands for to `push`. Returns whether the user wants to
    /// paste.
    pub fn translate(&mut self, e: &WindowEvent, scale: f64, mut push: impl FnMut(Event)) -> bool {
        match e {
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = at(*position, scale);
                push(Event::PointerMoved(self.pointer));
            }
            WindowEvent::CursorLeft { .. } => push(Event::PointerLeft),
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => push(Event::PointerDown),
                (MouseButton::Left, ElementState::Released) => push(Event::PointerUp),
                (MouseButton::Right, ElementState::Pressed) => push(Event::SecondaryClick),
                (MouseButton::Middle, ElementState::Pressed) => push(Event::MiddleClick),
                _ => {}
            },
            WindowEvent::Touch(t) => {
                self.fingers.follow(t.id, t.phase, at(t.location, scale), push);
            }
            // It is no number at times.
            WindowEvent::PinchGesture { delta, .. } if delta.is_finite() => {
                let scale = (1.0 + *delta as f32).max(0.1);
                push(Event::Pinch(Pinch { center: self.pointer, scale, moved: Vec2::ZERO }));
            }
            WindowEvent::MouseWheel { delta, .. } => push(Event::Scroll(match delta {
                MouseScrollDelta::LineDelta(x, y) => vec2(*x, *y) * 56.0,
                MouseScrollDelta::PixelDelta(p) => at(*p, scale),
            })),
            WindowEvent::ModifiersChanged(m) => {
                let before = self.modifiers;
                self.modifiers = modifiers(m.state());
                // A Mac does not tell when another key is let go while Command is held.
                if before.command && !self.modifiers.command {
                    self.let_go_all(&mut push);
                }
                push(Event::Modifiers(self.modifiers));
            }
            // The system makes them up for keys that were held when the window got the focus, such
            // as the Enter that started the program.
            WindowEvent::KeyboardInput { is_synthetic: true, .. } => {}
            WindowEvent::KeyboardInput { event, .. } => return self.key(event, push),
            WindowEvent::Ime(Ime::Preedit(text, caret)) => {
                push(Event::Compose(text.clone(), caret.map(|c| c.1)));
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                push(Event::Compose(String::new(), None));
                push(Event::Text(text.clone()));
            }
            // It may end in the middle of a word, which is lost then.
            WindowEvent::Ime(Ime::Disabled) => push(Event::Compose(String::new(), None)),
            WindowEvent::Focused(on) => {
                // Nobody tells what is let go elsewhere.
                self.down.clear();
                push(Event::Focus(*on));
            }
            WindowEvent::DroppedFile(path) => push(Event::FileDropped(path.clone())),
            _ => {}
        }
        false
    }

    fn let_go_all(&mut self, push: &mut impl FnMut(Event)) {
        self.down.drain(..).for_each(|(_, key)| push(Event::KeyUp(key)));
    }

    fn key(&mut self, e: &KeyEvent, mut push: impl FnMut(Event)) -> bool {
        if e.state != ElementState::Pressed {
            if let Some(i) = self.down.iter().position(|d| d.0 == e.physical_key) {
                push(Event::KeyUp(self.down.remove(i).1));
            }
            return false;
        }
        // A browser on Windows reports AltGr like Windows itself.
        let windows = cfg!(any(windows, target_family = "wasm"));
        let shortcut = makes_shortcut(self.modifiers, windows);
        let desktop =
            !cfg!(any(target_vendor = "apple", target_os = "android", target_family = "wasm"));
        let types = !shortcut && !takes_letters(self.modifiers, desktop);
        let key = meant(&e.logical_key, &plain(e), e.physical_key, shortcut);
        if shortcut && key == Some(Key::Char('v')) {
            return true;
        }
        if let Some(k) = key {
            push(Event::Key(k));
            if !self.down.iter().any(|d| d.0 == e.physical_key) {
                self.down.push((e.physical_key, k));
            }
        }
        let text = e.text.as_ref().filter(|t| types && t.chars().any(|c| !c.is_control()));
        if let Some(t) = text {
            push(Event::Text(t.to_string()));
        }
        false
    }
}

/// The pointer of winit with this shape.
pub fn cursor_icon(cursor: Cursor) -> CursorIcon {
    match cursor {
        Cursor::Hand => CursorIcon::Pointer,
        Cursor::Grab => CursorIcon::Grab,
        Cursor::Text => CursorIcon::Text,
        Cursor::ResizeHorizontal => CursorIcon::EwResize,
        Cursor::ResizeVertical => CursorIcon::NsResize,
        Cursor::ResizeDiagonal => CursorIcon::NwseResize,
        Cursor::ResizeAntiDiagonal => CursorIcon::NeswResize,
        Cursor::Crosshair => CursorIcon::Crosshair,
        Cursor::Forbidden => CursorIcon::NotAllowed,
        // The arrow. A shape that is new needs a line here.
        _ => CursorIcon::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_input_method_that_is_turned_off_leaves_nothing_behind() {
        let mut new = Vec::new();
        let e = WindowEvent::Ime(Ime::Disabled);
        Translator::default().translate(&e, 1.0, |e| new.push(e));
        assert_eq!(new, [Event::Compose(String::new(), None)]);
    }
}
