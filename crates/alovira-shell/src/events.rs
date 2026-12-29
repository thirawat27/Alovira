//! What winit reports, in the words of Alovira, and what else two kinds of hosts share.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Cursor, Vec2, vec2};
use winit::dpi::PhysicalPosition;
use winit::event::{
    ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent,
};
use winit::keyboard::{Key as WinitKey, KeyCode, NamedKey, PhysicalKey};
use winit::window::CursorIcon;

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
                let touch = match t.phase {
                    TouchPhase::Started => Touch::Down,
                    TouchPhase::Moved => Touch::Moved,
                    TouchPhase::Ended => Touch::Up,
                    TouchPhase::Cancelled => Touch::Canceled,
                };
                if touch == Touch::Down {
                    self.finger.get_or_insert(t.id);
                }
                if self.finger == Some(t.id) {
                    push(Event::Touch(touch, at(t.location, scale)));
                    if matches!(touch, Touch::Up | Touch::Canceled) {
                        self.finger = None;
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
            // A key that was already down when the window got the focus was meant for another one.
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

    fn key(&self, e: &KeyEvent, mut push: impl FnMut(Event)) -> bool {
        if e.state != ElementState::Pressed {
            return false;
        }
        let shortcut = makes_shortcut(self.modifiers, cfg!(windows));
        // Cocoa edits with Control and a letter, also on a keyboard without Latin letters.
        let cocoa = cfg!(target_os = "macos") && self.modifiers.ctrl && !self.modifiers.command;
        let key = meant(&e.logical_key, &plain(e), e.physical_key, shortcut || cocoa);
        if shortcut && key == Some(Key::Char('v')) {
            return true;
        }
        if let Some(k) = key {
            push(Event::Key(k));
        }
        let text =
            e.text.as_ref().filter(|t| !shortcut && !cocoa && t.chars().any(|c| !c.is_control()));
        if let Some(t) = text.filter(|_| writes(self.modifiers, cfg!(target_os = "macos"))) {
            push(Event::Text(t.to_string()));
        }
        false
    }
}

/// Whether keys are parts of shortcuts while these are held, and type nothing. Windows reports AltGr,
/// which many keyboards need for some letters, as Control and Alt together. Elsewhere those two are
/// as good for a shortcut as any others.
fn makes_shortcut(held: Modifiers, windows: bool) -> bool {
    held.command && !(windows && held.alt)
}

/// Whether keys write something while these are held. On macOS, Option writes many letters. Elsewhere
/// Alt alone only gives commands, and AltGr is either both keys or none of them.
fn writes(held: Modifiers, mac: bool) -> bool {
    mac || !held.alt || held.ctrl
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

/// Opens web addresses only: the text may come from outside of the program.
pub fn open_url(url: &str) {
    if !is_web(url) {
        return;
    }
    // The address is one argument and never seen by a shell.
    if let Ok(mut child) = opener(&as_argument(url)).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// The program of the system that opens an address in the browser.
fn opener(url: &str) -> std::process::Command {
    use std::process::Command;
    if cfg!(windows) {
        // Not `explorer`, whose own options have commas between them, as an address may.
        let root = std::env::var_os("SystemRoot");
        let mut c = Command::new(program_of_windows(root.as_deref(), "rundll32.exe"));
        c.args(["url.dll,FileProtocolHandler", url]);
        return c;
    }
    let mut c = Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
    c.arg(url);
    c
}

/// The full path of a program of Windows. A bare name would first be looked for next to this program,
/// where somebody may have put another one.
fn program_of_windows(root: Option<&OsStr>, name: &str) -> PathBuf {
    root.map_or_else(|| name.into(), |root| Path::new(root).join("System32").join(name))
}

/// Spells out what has no place in an address, and could end the argument of a program that reads
/// its command line on its own.
fn as_argument(url: &str) -> String {
    let odd = |c: char| c.is_control() || c.is_whitespace() || c == '"';
    let spell = |c: char| {
        let mut bytes = [0; 4];
        let bytes = c.encode_utf8(&mut bytes).bytes();
        bytes.map(|b| format!("%{b:02X}")).collect::<String>()
    };
    url.chars().map(|c| if odd(c) { spell(c) } else { c.into() }).collect()
}

/// Whether an address starts with `http` or `https`, for which capitals do not matter.
fn is_web(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|s| ["http", "https"].iter().any(|web| s.eq_ignore_ascii_case(web)))
}

/// What a key types without Shift and the others that are held with it.
fn plain(e: &KeyEvent) -> WinitKey {
    // Phones and the web do not tell.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    {
        use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
        e.key_without_modifiers()
    }
    #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
    e.logical_key.clone()
}

/// The key that the user means. `plain` is what it types without Shift.
fn meant(typed: &WinitKey, plain: &WinitKey, place: PhysicalKey, command: bool) -> Option<Key> {
    let typed = match typed {
        WinitKey::Named(n) => return named(*n),
        WinitKey::Character(s) => s,
        _ => return None,
    };
    // Layouts without Latin letters still have the usual shortcuts, by the place of the key: on a
    // Thai keyboard the C key types another letter, and the Z key a bracket while Shift is held.
    // On macOS the same holds for Control with a letter, which edits a field.
    let foreign = !typed.is_ascii() || matches!(plain, WinitKey::Character(s) if !s.is_ascii());
    let by_place = if command && foreign { latin(place) } else { None };
    by_place.or_else(|| typed.chars().next().map(|c| Key::Char(c.to_ascii_lowercase())))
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

/// The letter at this place of an American keyboard.
fn latin(key: PhysicalKey) -> Option<Key> {
    let PhysicalKey::Code(code) = key else { return None };
    let letters = [
        (KeyCode::KeyA, 'a'),
        (KeyCode::KeyB, 'b'),
        (KeyCode::KeyC, 'c'),
        (KeyCode::KeyD, 'd'),
        (KeyCode::KeyE, 'e'),
        (KeyCode::KeyF, 'f'),
        (KeyCode::KeyG, 'g'),
        (KeyCode::KeyH, 'h'),
        (KeyCode::KeyI, 'i'),
        (KeyCode::KeyJ, 'j'),
        (KeyCode::KeyK, 'k'),
        (KeyCode::KeyL, 'l'),
        (KeyCode::KeyM, 'm'),
        (KeyCode::KeyN, 'n'),
        (KeyCode::KeyO, 'o'),
        (KeyCode::KeyP, 'p'),
        (KeyCode::KeyQ, 'q'),
        (KeyCode::KeyR, 'r'),
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyU, 'u'),
        (KeyCode::KeyV, 'v'),
        (KeyCode::KeyW, 'w'),
        (KeyCode::KeyX, 'x'),
        (KeyCode::KeyY, 'y'),
        (KeyCode::KeyZ, 'z'),
    ];
    letters.iter().find(|l| l.0 == code).map(|l| Key::Char(l.1))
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
    fn every_letter_works_in_shortcuts_of_other_layouts() {
        let keys = [KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyI, KeyCode::KeyK, KeyCode::KeyU];
        for (key, letter) in keys.into_iter().zip("abiku".chars()) {
            assert_eq!(latin(PhysicalKey::Code(key)), Some(Key::Char(letter)));
        }
        assert_eq!(latin(PhysicalKey::Code(KeyCode::Digit1)), None);
    }

    /// On a Thai keyboard, Shift makes signs of some letters that American keyboards have as well.
    #[test]
    fn shortcuts_with_shift_work_on_keyboards_without_latin_letters() {
        let key = |s: &str| WinitKey::Character(s.into());
        let place = |code| PhysicalKey::Code(code);
        // What is typed, what it is without Shift, and where the key lies.
        let thai = [
            ('(', "ผ", KeyCode::KeyZ, 'z'),
            (')', "ป", KeyCode::KeyX, 'x'),
            ('"', "ไ", KeyCode::KeyW, 'w'),
            ('?', "ท", KeyCode::KeyM, 'm'),
            ('ฉ', "แ", KeyCode::KeyC, 'c'),
            ('แ', "แ", KeyCode::KeyC, 'c'),
        ];
        for (typed, plain, code, letter) in thai {
            let typed_key = key(typed.encode_utf8(&mut [0; 4]));
            let got = |command| meant(&typed_key, &key(plain), place(code), command);
            assert_eq!(got(true), Some(Key::Char(letter)), "{typed}");
            assert_eq!(got(false), Some(Key::Char(typed)), "without Ctrl it is what it types");
        }
        // A layout with Latin letters in other places keeps its own.
        let dvorak = meant(&key(":"), &key(";"), place(KeyCode::KeyZ), true);
        assert_eq!(dvorak, Some(Key::Char(':')));
        let azerty = meant(&key("W"), &key("w"), place(KeyCode::KeyZ), true);
        assert_eq!(azerty, Some(Key::Char('w')));
        // Control with a letter edits a field on macOS, also on a Thai keyboard.
        let thai_a = meant(&key("ฟ"), &key("ฟ"), place(KeyCode::KeyA), true);
        assert_eq!(thai_a, Some(Key::Char('a')));
        let thai_p = meant(&key("ย"), &key("ย"), place(KeyCode::KeyP), true);
        assert_eq!(thai_p, Some(Key::Char('p')));
        let thai_n = meant(&key("ื"), &key("ื"), place(KeyCode::KeyN), true);
        assert_eq!(thai_n, Some(Key::Char('n')));
        let thai_y = meant(&key("ั"), &key("ั"), place(KeyCode::KeyY), true);
        assert_eq!(thai_y, Some(Key::Char('y')));
        let thai_t = meant(&key("ะ"), &key("ะ"), place(KeyCode::KeyT), true);
        assert_eq!(thai_t, Some(Key::Char('t')));
        let thai_o = meant(&key("น"), &key("น"), place(KeyCode::KeyO), true);
        assert_eq!(thai_o, Some(Key::Char('o')));
        let thai_v = meant(&key("อ"), &key("อ"), place(KeyCode::KeyV), true);
        assert_eq!(thai_v, Some(Key::Char('v')));
        let enter = WinitKey::Named(NamedKey::Enter);
        assert_eq!(meant(&enter, &enter, place(KeyCode::Enter), true), Some(Key::Enter));
    }

    #[test]
    fn control_and_alt_are_altgr_on_windows_alone() {
        let held = |command, alt| Modifiers { command, alt, ..Modifiers::default() };
        let cases = [(true, false), (false, true), (true, true)].map(|(c, a)| held(c, a));
        assert_eq!(cases.map(|m| makes_shortcut(m, true)), [true, false, false]);
        assert_eq!(cases.map(|m| makes_shortcut(m, false)), [true, false, true]);
        // AltGr and A type a letter in Poland, which selects nothing.
        let (typed, plain) = (WinitKey::Character("ą".into()), WinitKey::Character("a".into()));
        let place = PhysicalKey::Code(KeyCode::KeyA);
        let shortcut = makes_shortcut(held(true, true), true);
        assert_eq!(meant(&typed, &plain, place, shortcut), Some(Key::Char('ą')));
    }

    #[test]
    fn alt_alone_writes_nothing_except_on_macos() {
        let held = |ctrl, alt| Modifiers { ctrl, alt, ..Modifiers::default() };
        assert!(!writes(held(false, true), false) && writes(held(false, true), true));
        // AltGr on Windows, and nothing at all.
        assert!(writes(held(true, true), false) && writes(held(false, false), false));
    }

    #[test]
    fn a_program_of_windows_has_its_full_path() {
        let whole = program_of_windows(Some(OsStr::new("W")), "x.exe");
        assert_eq!(whole.iter().collect::<Vec<_>>(), ["W", "System32", "x.exe"]);
        assert_eq!(program_of_windows(None, "x.exe"), Path::new("x.exe"));
    }

    #[test]
    fn an_input_method_that_is_turned_off_leaves_nothing_behind() {
        let mut new = Vec::new();
        let e = WindowEvent::Ime(Ime::Disabled);
        Translator::default().translate(&e, 1.0, |e| new.push(e));
        assert_eq!(new, [Event::Compose(String::new(), None)]);
    }

    #[test]
    fn only_addresses_of_the_web_are_opened() {
        for url in ["https://a.b", "http://a.b", "HTTPS://A.B"] {
            assert!(is_web(url), "{url}");
        }
        for url in ["file:///c:/a.exe", "a.exe", "", "https:a", "-https://a", "calc://"] {
            assert!(!is_web(url), "{url}");
        }
    }

    /// `ci.yml` runs it on Windows.
    #[test]
    #[ignore = "opens a browser"]
    fn an_address_reaches_the_browser() {
        use std::io::{BufRead, BufReader, Write};
        use std::time::{Duration, Instant};

        let page = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        page.set_nonblocking(true).expect("a listener that does not wait");
        let path = "/a,b=c?d=e,f&g=%20h";
        open_url(&format!("http://{}{path}", page.local_addr().expect("an address")));
        let (begin, mut asked) = (Instant::now(), Vec::new());
        while begin.elapsed() < Duration::from_secs(90) {
            let Ok((mut browser, _)) = page.accept() else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            // A browser may also connect without asking for anything.
            _ = browser.set_nonblocking(false);
            _ = browser.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            _ = BufReader::new(&browser).read_line(&mut line);
            _ = browser
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            if line.starts_with(&format!("GET {path} ")) {
                return;
            }
            asked.push(line);
        }
        panic!("the browser did not ask for the page, only for {asked:?}");
    }

    #[test]
    fn an_address_stays_one_argument() {
        let plain = "https://a.b/c?d=e,f&g=%20h#i";
        assert_eq!(as_argument(plain), plain);
        assert_eq!(as_argument("https://a.b/ c\"\n"), "https://a.b/%20c%22%0A");
        let c = opener(plain);
        assert_eq!(c.get_args().last().and_then(|a| a.to_str()), Some(plain));
    }
}
