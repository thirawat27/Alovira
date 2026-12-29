//! What winit reports, in the words of Alovira, and what else two kinds of hosts share.

mod keys;
mod web;

use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Cursor, Vec2, vec2};
use winit::dpi::PhysicalPosition;
use winit::event::{
    ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent,
};
use winit::window::CursorIcon;

use self::keys::{makes_shortcut, meant, plain, takes_letters};
pub use self::web::open_url;

/// A place in points.
pub fn at(p: PhysicalPosition<f64>, scale: f64) -> Vec2 {
    vec2((p.x / scale) as f32, (p.y / scale) as f32)
}

/// Turns the events of a window into input.
#[derive(Debug, Default)]
pub struct Translator {
    modifiers: Modifiers,
    /// The finger that counts, while it touches the screen. Others are ignored until then.
    finger: Option<u64>,
}

impl Translator {
    /// Hands the input that an event stands for to `push`. Returns whether the user wants to
    /// paste.
    pub fn translate(&mut self, e: &WindowEvent, scale: f64, mut push: impl FnMut(Event)) -> bool {
        match e {
            WindowEvent::CursorMoved { position, .. } => {
                push(Event::PointerMoved(at(*position, scale)));
            }
            WindowEvent::CursorLeft { .. } => push(Event::PointerLeft),
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => push(Event::PointerDown),
                (MouseButton::Left, ElementState::Released) => push(Event::PointerUp),
                (MouseButton::Right, ElementState::Pressed) => push(Event::SecondaryClick),
                _ => {}
            },
            WindowEvent::Touch(t) => {
                if let Some(touch) = self.follow_finger(t) {
                    push(Event::Touch(touch, at(t.location, scale)));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => push(Event::Scroll(match delta {
                MouseScrollDelta::LineDelta(x, y) => vec2(*x, *y) * 56.0,
                MouseScrollDelta::PixelDelta(p) => at(*p, scale),
            })),
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                let command =
                    if cfg!(target_os = "macos") { s.super_key() } else { s.control_key() };
                self.modifiers = Modifiers {
                    shift: s.shift_key(),
                    ctrl: s.control_key(),
                    alt: s.alt_key(),
                    command,
                };
                push(Event::Modifiers(self.modifiers));
            }
            // The system makes them up for keys that were held when the window got the focus, such as
            // the Enter that started the program.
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
            WindowEvent::Focused(on) => push(Event::Focus(*on)),
            WindowEvent::DroppedFile(path) => push(Event::FileDropped(path.clone())),
            _ => {}
        }
        false
    }

    /// What the finger that counts did. `None` for the others.
    fn follow_finger(&mut self, t: &winit::event::Touch) -> Option<Touch> {
        let touch = match t.phase {
            TouchPhase::Started => Touch::Down,
            TouchPhase::Moved => Touch::Moved,
            TouchPhase::Ended => Touch::Up,
            TouchPhase::Cancelled => Touch::Canceled,
        };
        if touch == Touch::Down {
            self.finger.get_or_insert(t.id);
        }
        if self.finger != Some(t.id) {
            return None;
        }
        if matches!(touch, Touch::Up | Touch::Canceled) {
            self.finger = None;
        }
        Some(touch)
    }

    fn key(&self, e: &KeyEvent, mut push: impl FnMut(Event)) -> bool {
        if e.state != ElementState::Pressed {
            return false;
        }
        let shortcut = makes_shortcut(self.modifiers, cfg!(windows));
        let desktop =
            !cfg!(any(target_vendor = "apple", target_os = "android", target_family = "wasm"));
        let types = !shortcut && !takes_letters(self.modifiers, desktop);
        let key = meant(&e.logical_key, &plain(e), e.physical_key, shortcut);
        if shortcut && key == Some(Key::Char('v')) {
            return true;
        }
        if let Some(k) = key {
            push(Event::Key(k));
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
    use winit::event::{DeviceId, Touch as Finger};

    #[test]
    fn only_the_first_finger_counts() {
        let mut translator = Translator::default();
        let mut touch = |id, phase, x| {
            let mut new = Vec::new();
            let location = PhysicalPosition::new(x, 40.0);
            let e = Finger { device_id: DeviceId::dummy(), phase, location, force: None, id };
            translator.translate(&WindowEvent::Touch(e), 2.0, |e| new.push(e));
            new
        };
        let one = |what, x| vec![Event::Touch(what, vec2(x, 20.0))];
        assert_eq!(touch(7, TouchPhase::Started, 10.0), one(Touch::Down, 5.0));
        assert_eq!(touch(8, TouchPhase::Started, 90.0), []);
        assert_eq!(touch(8, TouchPhase::Moved, 80.0), []);
        assert_eq!(touch(7, TouchPhase::Moved, 12.0), one(Touch::Moved, 6.0));
        assert_eq!(touch(8, TouchPhase::Ended, 80.0), []);
        assert_eq!(touch(7, TouchPhase::Ended, 14.0), one(Touch::Up, 7.0));
        // The second one does not take over, and the next one starts anew.
        assert_eq!(touch(8, TouchPhase::Moved, 80.0), []);
        assert_eq!(touch(9, TouchPhase::Started, 20.0), one(Touch::Down, 10.0));
        assert_eq!(touch(9, TouchPhase::Cancelled, 20.0), one(Touch::Canceled, 10.0));
        assert_eq!(touch(9, TouchPhase::Moved, 20.0), []);
    }

    #[test]
    fn an_input_method_that_is_turned_off_leaves_nothing_behind() {
        let mut new = Vec::new();
        let e = WindowEvent::Ime(Ime::Disabled);
        Translator::default().translate(&e, 1.0, |e| new.push(e));
        assert_eq!(new, [Event::Compose(String::new(), None)]);
    }
}
