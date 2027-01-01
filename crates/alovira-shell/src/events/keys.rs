//! Which key was meant, on any keyboard.

use alovira_core::input::{Key, Modifiers};
use winit::event::KeyEvent;
use winit::keyboard::{Key as WinitKey, KeyCode, NamedKey, PhysicalKey};

/// Whether keys are parts of shortcuts while these are held, and type nothing. Windows reports AltGr,
/// which many keyboards need for some letters, as Control and Alt together. Elsewhere those two are
/// as good for a shortcut as any others.
pub(super) fn makes_shortcut(held: Modifiers, windows: bool) -> bool {
    held.command && !(windows && held.alt)
}

/// Whether Alt keeps letters from being typed. On Windows and Linux it is for menus and shortcuts,
/// unless it comes with Control as AltGr. On a Mac, and the keyboards of some phones, it is how one
/// types further letters.
pub(super) fn takes_letters(held: Modifiers, desktop: bool) -> bool {
    desktop && held.alt && !held.command
}

/// What a key types without Shift and the others that are held with it.
pub(super) fn plain(e: &KeyEvent) -> WinitKey {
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
pub(super) fn meant(
    typed: &WinitKey,
    plain: &WinitKey,
    place: PhysicalKey,
    command: bool,
) -> Option<Key> {
    let typed = match typed {
        WinitKey::Named(n) => return named(*n),
        // The Return key on the screen of an iPhone.
        WinitKey::Character(s) if s == "\n" => return Some(Key::Enter),
        WinitKey::Character(s) => s,
        _ => return None,
    };
    // Layouts without Latin letters still have the usual shortcuts, by the place of the key: on a
    // Thai keyboard the C key types another letter, and the Z key a bracket while Shift is held.
    let foreign = !typed.is_ascii() || matches!(plain, WinitKey::Character(s) if !s.is_ascii());
    let by_place = if command && foreign { latin(place) } else { None };
    by_place.or_else(|| typed.chars().next().map(|c| Key::Char(c.to_ascii_lowercase())))
}

const FUNCTIONS: [NamedKey; 35] = [
    NamedKey::F1,
    NamedKey::F2,
    NamedKey::F3,
    NamedKey::F4,
    NamedKey::F5,
    NamedKey::F6,
    NamedKey::F7,
    NamedKey::F8,
    NamedKey::F9,
    NamedKey::F10,
    NamedKey::F11,
    NamedKey::F12,
    NamedKey::F13,
    NamedKey::F14,
    NamedKey::F15,
    NamedKey::F16,
    NamedKey::F17,
    NamedKey::F18,
    NamedKey::F19,
    NamedKey::F20,
    NamedKey::F21,
    NamedKey::F22,
    NamedKey::F23,
    NamedKey::F24,
    NamedKey::F25,
    NamedKey::F26,
    NamedKey::F27,
    NamedKey::F28,
    NamedKey::F29,
    NamedKey::F30,
    NamedKey::F31,
    NamedKey::F32,
    NamedKey::F33,
    NamedKey::F34,
    NamedKey::F35,
];

pub(super) fn named(k: NamedKey) -> Option<Key> {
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
        NamedKey::Insert => Key::Insert,
        NamedKey::ContextMenu => Key::Menu,
        NamedKey::MediaPlayPause => Key::PlayPause,
        NamedKey::MediaStop => Key::Stop,
        NamedKey::MediaTrackNext => Key::NextTrack,
        NamedKey::MediaTrackPrevious => Key::PreviousTrack,
        k => return FUNCTIONS.iter().zip(1..).find(|(f, _)| **f == k).map(|(_, n)| Key::F(n)),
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

    /// The keyboard on the screen of an iPhone has no keys, only texts.
    #[test]
    fn a_typed_line_break_is_the_enter_key() {
        let typed = WinitKey::Character("\n".into());
        let place = PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified);
        assert_eq!(meant(&typed, &typed, place, false), Some(Key::Enter));
    }

    #[test]
    fn function_keys_have_their_numbers() {
        let keys = [NamedKey::F1, NamedKey::F12, NamedKey::F35, NamedKey::Insert, NamedKey::Copy];
        let meant = [Some(Key::F(1)), Some(Key::F(12)), Some(Key::F(35)), Some(Key::Insert), None];
        assert_eq!(keys.map(named), meant);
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
    fn alt_alone_types_nothing_where_it_is_for_menus() {
        let held = |command, alt| Modifiers { command, alt, ..Modifiers::default() };
        let cases = [(false, false), (false, true), (true, true)].map(|(c, a)| held(c, a));
        assert_eq!(cases.map(|m| takes_letters(m, true)), [false, true, false]);
        assert_eq!(cases.map(|m| takes_letters(m, false)), [false; 3]);
    }
}
