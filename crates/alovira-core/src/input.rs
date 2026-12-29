//! What the user did since the last frame.

use std::path::PathBuf;

use crate::geometry::Vec2;

/// Keys that widgets react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Key {
    /// A printable key, in lower case.
    Char(char),
    Enter,
    Escape,
    Tab,
    Space,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

/// Keys held while something else happens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub ctrl: bool,
    /// Alt, or Option on macOS.
    pub alt: bool,
    /// The key for shortcuts: Command on macOS, Control elsewhere.
    pub command: bool,
}

/// What a finger does on a touch screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// It touched the screen.
    Down,
    /// It moved while it touches the screen.
    Moved,
    /// It was lifted.
    Up,
    /// The system took it away, for example for a gesture of its own. Nothing is clicked then.
    Canceled,
}

/// Something that happened in the window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// The pointer moved to a position in points.
    PointerMoved(Vec2),
    /// The pointer left the window.
    PointerLeft,
    /// The primary button went down.
    PointerDown,
    /// The primary button was let go.
    PointerUp,
    /// The secondary button was clicked.
    SecondaryClick,
    /// A finger did something at a position in points. It clicks and drags like the pointer,
    /// scrolls what it is moved over, and opens menus by resting. Only hand in one finger at a
    /// time.
    Touch(Touch, Vec2),
    /// The wheel or a touch pad scrolled, in points.
    Scroll(Vec2),
    /// A key went down, or repeats while held.
    Key(Key),
    /// Text was typed.
    Text(String),
    /// Text an input method is still composing, and the byte its caret is at. The text is
    /// empty when it stops.
    Compose(String, Option<usize>),
    /// Text came from the clipboard.
    Paste(String),
    /// The held modifier keys changed.
    Modifiers(Modifiers),
    /// The window gained or lost the focus.
    Focus(bool),
    /// A file was dropped on the window.
    FileDropped(PathBuf),
}

/// Input of one frame, plus what is held.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Input {
    /// Pointer position, or `None` outside the window.
    pub pointer: Option<Vec2>,
    /// The pointer is a finger, or was one when it last did something.
    pub touch: bool,
    /// Movement of the pointer during this frame.
    pub pointer_delta: Vec2,
    /// Whether the primary button is held.
    pub down: bool,
    /// The primary button went down in this frame.
    pub pressed: bool,
    /// The primary button was let go in this frame.
    pub released: bool,
    /// The press ended because the window lost the focus, and not by hand. Nothing is clicked or
    /// dropped then.
    pub canceled: bool,
    /// The press in this frame is the second of a double click.
    pub double_clicked: bool,
    /// The press in this frame is the third of a triple click.
    pub triple_clicked: bool,
    /// The secondary button was clicked.
    pub secondary_clicked: bool,
    /// Where the current or last press started.
    pub press_origin: Vec2,
    /// Scroll distance in points.
    pub scroll: Vec2,
    /// Held modifier keys.
    pub modifiers: Modifiers,
    /// Text typed in this frame.
    pub text: String,
    /// Text an input method is composing.
    pub composition: String,
    /// Byte in [`Input::composition`] where the caret is, when the input method tells.
    pub composition_caret: Option<usize>,
    /// Text pasted in this frame.
    pub paste: Option<String>,
    /// Files dropped on the window in this frame.
    pub files: Vec<PathBuf>,
    /// Whether the window has the focus.
    pub focused: bool,
    keys: Vec<Key>,
    last_press: Option<(f64, Vec2, u8)>,
}

impl Input {
    /// Longest time between the presses of a double click, in seconds.
    pub const DOUBLE_CLICK_TIME: f64 = 0.35;
    /// Farthest distance between the presses of a double click, in points.
    pub const DOUBLE_CLICK_DISTANCE: f32 = 5.0;
    /// The same for a finger, which is less exact.
    pub const DOUBLE_TAP_DISTANCE: f32 = 24.0;

    /// Input of a window that has the focus.
    pub fn new() -> Self {
        Self { focused: true, ..Self::default() }
    }

    /// A finger that was lifted points at nothing any more.
    pub(crate) fn lift_finger(&mut self) {
        if self.touch && !self.down {
            self.pointer = None;
        }
    }

    /// Forgets what happened in the last frame and keeps what is held.
    pub fn begin_frame(&mut self) {
        self.pointer_delta = Vec2::ZERO;
        self.pressed = false;
        self.released = false;
        self.canceled = false;
        self.double_clicked = false;
        self.triple_clicked = false;
        self.secondary_clicked = false;
        self.scroll = Vec2::ZERO;
        self.text.clear();
        self.paste = None;
        self.files.clear();
        self.keys.clear();
    }

    /// Whether `event` has to wait for the next frame, because this one already holds something
    /// that it would hide or change. Widgets only see the sum of a frame, and not its order.
    pub fn must_defer(&self, event: &Event) -> bool {
        let clicked = self.pressed || self.released || self.secondary_clicked;
        match event {
            // A press can take the focus from what was written into.
            Event::PointerDown | Event::Touch(Touch::Down, _) | Event::SecondaryClick
                if self.is_typed() =>
            {
                true
            }
            // And what is written after it belongs to what it chose or opened.
            Event::Key(_) | Event::Text(_) | Event::Compose(..) | Event::Paste(_) if clicked => {
                true
            }
            Event::PointerDown
            | Event::PointerMoved(_)
            | Event::PointerLeft
            | Event::Touch(Touch::Down | Touch::Moved, _) => clicked,
            // Only a pointer that is down drags something, so what it moved in this frame has to
            // arrive before it is let go.
            Event::PointerUp => self.released || (self.down && self.pointer_delta != Vec2::ZERO),
            Event::Touch(Touch::Up | Touch::Canceled, _) => self.released,
            Event::Key(k) => self.comes_after_others(*k),
            Event::Text(_) | Event::Compose(..) => self.paste.is_some() || self.has_acting_key(),
            Event::Paste(_) => self.paste.is_some() || self.has_acting_key(),
            Event::Modifiers(m) => self.used_modifiers(*m),
            Event::Focus(false) => self.used_modifiers(Modifiers::default()),
            _ => false,
        }
    }

    /// Whether a key does something itself, instead of only typing a letter.
    fn acts(&self, key: Key) -> bool {
        self.modifiers.command || !matches!(key, Key::Char(_) | Key::Space)
    }

    /// Whether something was typed in this frame.
    fn is_typed(&self) -> bool {
        !self.keys.is_empty() || !self.text.is_empty() || self.paste.is_some()
    }

    /// Whether a key would come too early together with what was typed before it. Each key may
    /// move the focus, open something, or be at an end, and the next one starts from there. Only
    /// the same key again can be counted.
    fn comes_after_others(&self, key: Key) -> bool {
        let written = !self.text.is_empty() || self.paste.is_some();
        if key == Key::Space && !self.modifiers.command {
            // Between words it is a letter. Otherwise it may press something each time.
            let alone = self.text.trim().is_empty() && self.paste.is_none();
            return self.has_acting_key() || (alone && self.keys.contains(&key));
        }
        if !self.acts(key) {
            return self.has_acting_key();
        }
        // The Tab key counts how often it was pressed.
        let elsewhere =
            |old: &Key| Self::leads_elsewhere(*old) && (*old != Key::Tab || key != Key::Tab);
        // Widgets handle keys before text.
        if written || self.keys.iter().any(elsewhere) {
            return true;
        }
        // A shortcut goes well with what moves inside of a widget.
        !matches!(key, Key::Char(_)) && self.keys.iter().any(|old| *old != key)
    }

    /// Whether what comes after a key may belong to another widget than the key itself.
    fn leads_elsewhere(key: Key) -> bool {
        matches!(key, Key::Tab | Key::Enter | Key::Escape)
    }

    fn has_acting_key(&self) -> bool {
        self.keys.iter().any(|k| self.acts(*k))
    }

    /// Whether something in this frame would mean something else with other modifier keys.
    fn used_modifiers(&self, new: Modifiers) -> bool {
        let shift_only = new == Modifiers { shift: new.shift, ..self.modifiers };
        new != self.modifiers
            && (self.pressed
                || self.scroll != Vec2::ZERO
                || self.has_acting_key()
                || (!shift_only && !self.keys.is_empty()))
    }

    /// Adds an event that happened at `time` seconds.
    pub fn apply(&mut self, event: &Event, time: f64) {
        match event {
            // Some systems also move the pointer to a finger.
            Event::PointerMoved(_) | Event::PointerDown | Event::PointerUp
                if self.touch && self.down => {}
            Event::Touch(touch, p) => self.apply_touch(*touch, *p, time),
            Event::PointerMoved(p) if p.is_finite() => {
                self.touch = false;
                if let Some(old) = self.pointer {
                    self.pointer_delta += *p - old;
                }
                self.pointer = Some(*p);
            }
            Event::PointerMoved(_) => {}
            // A held button keeps its pointer, so drags go on outside the window.
            Event::PointerLeft if !self.down => self.pointer = None,
            Event::PointerLeft => {}
            Event::PointerDown => {
                self.touch = false;
                self.press(time, Self::DOUBLE_CLICK_DISTANCE);
            }
            Event::PointerUp => {
                self.released |= self.down;
                self.down = false;
            }
            Event::SecondaryClick => self.secondary_clicked = true,
            Event::Scroll(d) if d.is_finite() => self.scroll += *d,
            Event::Scroll(_) => {}
            Event::Key(k) => self.keys.push(*k),
            Event::Text(t) => self.text.extend(t.chars().filter(|c| !c.is_control())),
            Event::Compose(t, caret) => {
                self.composition.clone_from(t);
                self.composition_caret = *caret;
            }
            Event::Paste(t) => self.paste = Some(t.clone()),
            Event::FileDropped(p) => self.files.push(p.clone()),
            Event::Modifiers(m) => self.modifiers = *m,
            Event::Focus(on) => {
                self.focused = *on;
                if !on {
                    self.modifiers = Modifiers::default();
                    self.composition.clear();
                    self.canceled |= self.down;
                    self.released |= self.down;
                    self.down = false;
                }
            }
        }
    }

    fn press(&mut self, time: f64, reach: f32) {
        let p = self.pointer.unwrap_or_default();
        let count = self.last_press.map_or(1, |(t, q, n)| {
            let again = time - t <= Self::DOUBLE_CLICK_TIME && p.distance(q) <= reach;
            if again { n + 1 } else { 1 }
        });
        self.double_clicked = count == 2;
        self.triple_clicked = count == 3;
        // A fourth press starts over instead of pairing with the third.
        self.last_press = (count < 3).then_some((time, p, count));
        self.down = true;
        self.pressed = true;
        // The way to where it was pressed belongs to no drag.
        self.pointer_delta = Vec2::ZERO;
        self.press_origin = p;
    }

    /// The last press was no click, so the next one does not make a double click of it.
    pub(crate) fn forget_press(&mut self) {
        self.last_press = None;
    }

    fn apply_touch(&mut self, touch: Touch, p: Vec2, time: f64) {
        // A finger that nobody saw landing holds nothing.
        if touch == Touch::Down {
            if !p.is_finite() || self.down {
                return;
            }
            (self.touch, self.pointer) = (true, Some(p));
            return self.press(time, Self::DOUBLE_TAP_DISTANCE);
        }
        if !self.touch || !self.down {
            return;
        }
        if let Some(old) = self.pointer.filter(|_| p.is_finite()) {
            self.pointer_delta += p - old;
            self.pointer = Some(p);
        }
        if touch != Touch::Moved {
            self.canceled |= touch == Touch::Canceled;
            self.released = true;
            self.down = false;
        }
    }

    /// Whether a key was pressed and not taken yet.
    pub fn key(&self, key: Key) -> bool {
        self.keys.contains(&key)
    }

    /// Takes one press of a key, so nothing else reacts to it.
    pub fn take_key(&mut self, key: Key) -> bool {
        let found = self.keys.iter().position(|k| *k == key);
        if let Some(i) = found {
            self.keys.remove(i);
        }
        found.is_some()
    }

    /// Takes a shortcut such as Ctrl+S, or Command+S on macOS.
    pub fn take_shortcut(&mut self, key: char) -> bool {
        self.modifiers.command && self.take_key(Key::Char(key))
    }

    /// Takes every key press, in order.
    pub fn take_keys(&mut self) -> Vec<Key> {
        std::mem::take(&mut self.keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::vec2;

    fn press(i: &mut Input, t: f64) -> (bool, bool) {
        i.begin_frame();
        i.apply(&Event::PointerDown, t);
        let clicks = (i.double_clicked, i.triple_clicked);
        i.begin_frame();
        i.apply(&Event::PointerUp, t + 0.05);
        clicks
    }

    #[test]
    fn double_click_needs_time_and_place() {
        let mut i = Input::default();
        i.apply(&Event::PointerMoved(vec2(10.0, 10.0)), 0.0);
        assert_eq!(press(&mut i, 0.0), (false, false));
        assert_eq!(press(&mut i, 0.3), (true, false));
        assert_eq!(press(&mut i, 0.5), (false, true), "a third press is a triple click");
        assert_eq!(press(&mut i, 0.7), (false, false), "a fourth press starts over");
        assert_eq!(press(&mut i, 2.0), (false, false));
        i.apply(&Event::PointerMoved(vec2(40.0, 10.0)), 2.1);
        assert_eq!(press(&mut i, 2.2), (false, false));
    }

    #[test]
    fn a_fast_click_is_spread_over_frames() {
        let mut i = Input::default();
        i.apply(&Event::PointerDown, 0.0);
        assert!(!i.must_defer(&Event::PointerUp));
        i.apply(&Event::PointerUp, 0.0);
        assert!(i.must_defer(&Event::PointerDown));
        assert!(i.must_defer(&Event::PointerMoved(Vec2::ZERO)));
    }

    #[test]
    fn what_follows_a_key_waits_when_it_may_belong_elsewhere() {
        let waits = |before: Event, then: Event| {
            let mut i = Input::new();
            i.apply(&before, 0.0);
            i.must_defer(&then)
        };
        let key = Event::Key;
        for k in [Key::Tab, Key::Enter, Key::Escape, Key::Space] {
            assert!(waits(key(k), key(Key::Enter)), "{k:?}");
            assert!(waits(key(k), key(Key::Down)), "{k:?}");
        }
        assert!(waits(key(Key::Space), key(Key::Space)));
        assert!(waits(key(Key::PageUp), key(Key::PageDown)));
        assert!(waits(Event::PointerDown, Event::Text("a".into())));
        assert!(waits(Event::Text("a".into()), Event::PointerDown));
        // A held key moves far in one frame, and words are written at once.
        assert!(!waits(key(Key::Tab), key(Key::Tab)));
        assert!(!waits(key(Key::Down), key(Key::Down)));
        assert!(!waits(Event::Text("a".into()), Event::Text("b".into())));
        assert!(!waits(Event::Text("a".into()), key(Key::Space)));
    }

    #[test]
    fn losing_focus_lets_go() {
        let mut i = Input::default();
        i.apply(&Event::PointerDown, 0.0);
        i.begin_frame();
        i.apply(&Event::Focus(false), 0.1);
        assert!(i.released && i.canceled && !i.down);
    }

    #[test]
    fn a_key_is_taken_once() {
        let mut i = Input::default();
        i.apply(&Event::Modifiers(Modifiers { command: true, ..Default::default() }), 0.0);
        i.apply(&Event::Key(Key::Char('s')), 0.0);
        assert!(i.take_shortcut('s'));
        assert!(!i.take_shortcut('s'));
    }
}
