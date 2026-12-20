//! What winit reports, in the words of Alovira, and what else two kinds of hosts share.

use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Cursor, Vec2, vec2};
use winit::dpi::PhysicalPosition;
use winit::event::{
    ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent,
};
use winit::keyboard::{Key as WinitKey, NamedKey};
use winit::window::CursorIcon;

/// A place in points.
pub fn at(p: PhysicalPosition<f64>, scale: f64) -> Vec2 {
    vec2((p.x / scale) as f32, (p.y / scale) as f32)
}

/// Turns the events of a window into input.
#[derive(Debug, Default)]
pub struct Translator {
    modifiers: Modifiers,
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
                push(Event::PointerMoved(at(t.location, scale)));
                match t.phase {
                    TouchPhase::Started => push(Event::PointerDown),
                    TouchPhase::Moved => {}
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        push(Event::PointerUp);
                        push(Event::PointerLeft);
                    }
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
            WindowEvent::KeyboardInput { event, .. } => return self.key(event, push),
            WindowEvent::Ime(Ime::Preedit(text, caret)) => {
                push(Event::Compose(text.clone(), caret.map(|c| c.1)));
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                push(Event::Compose(String::new(), None));
                push(Event::Text(text.clone()));
            }
            WindowEvent::Focused(on) => push(Event::Focus(*on)),
            WindowEvent::DroppedFile(path) => push(Event::FileDropped(path.clone())),
            _ => {}
        }
        false
    }

    fn key(&self, e: &KeyEvent, mut push: impl FnMut(Event)) -> bool {
        if e.state != ElementState::Pressed {
            return false;
        }
        let modifiers = self.modifiers;
        let key = match &e.logical_key {
            WinitKey::Named(n) => named(*n),
            WinitKey::Character(s) => s.chars().next().map(|c| Key::Char(c.to_ascii_lowercase())),
            _ => None,
        };
        // Layouts without Latin letters still have the usual shortcuts, by the place of the
        // key: on a Thai keyboard the C key types another letter.
        let key = match key {
            Some(Key::Char(c)) if modifiers.command && !c.is_ascii() => latin(e).or(key),
            other => other,
        };
        if modifiers.command && key == Some(Key::Char('v')) {
            return true;
        }
        if let Some(k) = key {
            push(Event::Key(k));
        }
        // AltGr is reported as Control and Alt together, and does type text.
        let shortcut = modifiers.command && !modifiers.alt;
        let text = e.text.as_ref().filter(|t| !shortcut && t.chars().any(|c| !c.is_control()));
        if let Some(t) = text {
            push(Event::Text(t.to_string()));
        }
        false
    }
}

/// The pointer of winit with this shape.
pub fn cursor_icon(cursor: Cursor) -> CursorIcon {
    match cursor {
        Cursor::Arrow => CursorIcon::Default,
        Cursor::Hand => CursorIcon::Pointer,
        Cursor::Grab => CursorIcon::Grab,
        Cursor::Text => CursorIcon::Text,
        Cursor::ResizeHorizontal => CursorIcon::EwResize,
        Cursor::ResizeVertical => CursorIcon::NsResize,
        Cursor::ResizeDiagonal => CursorIcon::NwseResize,
        Cursor::ResizeAntiDiagonal => CursorIcon::NeswResize,
        Cursor::Crosshair => CursorIcon::Crosshair,
        Cursor::Forbidden => CursorIcon::NotAllowed,
    }
}

/// The clipboard, opened when it is first needed.
#[derive(Default)]
pub struct Clipboard(Option<arboard::Clipboard>);

impl Clipboard {
    fn open(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.0.is_none() {
            self.0 = arboard::Clipboard::new().ok();
        }
        self.0.as_mut()
    }

    pub fn copy(&mut self, text: String) {
        if let Some(c) = self.open() {
            // Another program may hold the clipboard. There is nobody to tell.
            _ = c.set_text(text);
        }
    }

    pub fn text(&mut self) -> Option<String> {
        self.open()?.get_text().ok()
    }
}

/// Opens web addresses only: the text may come from outside of the program.
pub fn open_url(url: &str) {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return;
    }
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // The address is one argument and never seen by a shell.
    if let Ok(mut child) = std::process::Command::new(opener).arg(url).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

fn named(k: NamedKey) -> Option<Key> {
    Some(match k {
        NamedKey::Enter => Key::Enter,
        NamedKey::Escape => Key::Escape,
        NamedKey::Tab => Key::Tab,
        NamedKey::Space => Key::Space,
        NamedKey::Backspace => Key::Backspace,
        NamedKey::Delete => Key::Delete,
        NamedKey::ArrowLeft => Key::Left,
        NamedKey::ArrowRight => Key::Right,
        NamedKey::ArrowUp => Key::Up,
        NamedKey::ArrowDown => Key::Down,
        NamedKey::Home => Key::Home,
        NamedKey::End => Key::End,
        NamedKey::PageUp => Key::PageUp,
        NamedKey::PageDown => Key::PageDown,
        _ => return None,
    })
}

fn latin(e: &KeyEvent) -> Option<Key> {
    use winit::keyboard::{KeyCode, PhysicalKey};
    let PhysicalKey::Code(code) = e.physical_key else { return None };
    let letters = [
        (KeyCode::KeyA, 'a'),
        (KeyCode::KeyC, 'c'),
        (KeyCode::KeyF, 'f'),
        (KeyCode::KeyN, 'n'),
        (KeyCode::KeyO, 'o'),
        (KeyCode::KeyP, 'p'),
        (KeyCode::KeyQ, 'q'),
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyV, 'v'),
        (KeyCode::KeyW, 'w'),
        (KeyCode::KeyX, 'x'),
        (KeyCode::KeyY, 'y'),
        (KeyCode::KeyZ, 'z'),
    ];
    letters.iter().find(|l| l.0 == code).map(|l| Key::Char(l.1))
}
