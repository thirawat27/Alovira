//! What the user did since the last frame.

mod order;
mod press;

use std::path::PathBuf;

#[cfg(feature = "clipboard-images")]
use crate::context::ClipboardImage;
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
    Insert,
    /// One of F1 to F35, with its number.
    F(u8),
    /// The key that opens a menu, next to the one of Windows.
    Menu,
    PlayPause,
    /// Ends what plays.
    Stop,
    NextTrack,
    PreviousTrack,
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

/// Two fingers that move apart, together or along with each other, or the same on a touch pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch {
    /// The middle between the fingers, in points.
    pub center: Vec2,
    /// How much farther apart they are than before. 1 is as far.
    pub scale: f32,
    /// How far the middle moved.
    pub moved: Vec2,
}

impl Pinch {
    /// Whether every number in it can be used.
    fn is_sound(&self) -> bool {
        self.center.is_finite()
            && self.moved.is_finite()
            && self.scale.is_finite()
            && self.scale > 0.0
    }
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
    /// The button in the middle, which is the wheel of most mice, was clicked.
    MiddleClick,
    /// A finger did something at a position in points. It clicks and drags like the pointer,
    /// scrolls what it is moved over, and opens menus by resting. Only hand in one finger at a
    /// time.
    Touch(Touch, Vec2),
    /// The wheel or a touch pad scrolled, in points.
    Scroll(Vec2),
    /// Two fingers moved. What the first of them held is let go before, with [`Touch::Canceled`].
    Pinch(Pinch),
    /// A key went down, or repeats while held.
    Key(Key),
    /// A key was let go.
    KeyUp(Key),
    /// Text was typed.
    Text(String),
    /// Text an input method is still composing, and the byte its caret is at. The text is
    /// empty when it stops.
    Compose(String, Option<usize>),
    /// Text came from the clipboard.
    Paste(String),
    /// A picture came from the clipboard.
    #[cfg(feature = "clipboard-images")]
    PasteImage(ClipboardImage),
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
    /// The secondary button was clicked.
    pub secondary_clicked: bool,
    /// The button in the middle was clicked.
    pub middle_clicked: bool,
    /// Where the current or last press started.
    pub press_origin: Vec2,
    /// Scroll distance in points.
    pub scroll: Vec2,
    /// What two fingers did in this frame. Widgets that zoom use
    /// [`Context::pinch`](crate::Context::pinch) instead.
    pub pinch: Option<Pinch>,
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
    /// Picture pasted in this frame. See
    /// [`Context::pasted_image`](crate::Context::pasted_image).
    #[cfg(feature = "clipboard-images")]
    pub image: Option<ClipboardImage>,
    /// Files dropped on the window in this frame.
    pub files: Vec<PathBuf>,
    /// Whether the window has the focus.
    pub focused: bool,
    keys: Vec<Key>,
    held: Vec<Key>,
    last_press: Option<(f64, Vec2)>,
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

    /// Forgets what happened in the last frame and keeps what is held.
    pub fn begin_frame(&mut self) {
        self.pointer_delta = Vec2::ZERO;
        self.pressed = false;
        self.released = false;
        self.canceled = false;
        self.double_clicked = false;
        self.secondary_clicked = false;
        self.middle_clicked = false;
        self.scroll = Vec2::ZERO;
        self.pinch = None;
        self.text.clear();
        self.paste = None;
        #[cfg(feature = "clipboard-images")]
        {
            self.image = None;
        }
        self.files.clear();
        self.keys.clear();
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
            Event::MiddleClick => self.middle_clicked = true,
            Event::Scroll(d) if d.is_finite() => self.scroll += *d,
            Event::Scroll(_) => {}
            Event::Pinch(p) if p.is_sound() => {
                let before = self.pinch.map_or((1.0, Vec2::ZERO), |b| (b.scale, b.moved));
                let scale = (before.0 * p.scale).clamp(1e-3, 1e3);
                self.pinch = Some(Pinch { scale, moved: before.1 + p.moved, ..*p });
            }
            Event::Pinch(_) => {}
            Event::Key(k) => {
                self.keys.push(*k);
                if !self.held.contains(k) {
                    self.held.push(*k);
                }
            }
            Event::KeyUp(k) => self.held.retain(|h| h != k),
            Event::Text(t) => self.text.extend(t.chars().filter(|c| !c.is_control())),
            Event::Compose(t, caret) => {
                self.composition.clone_from(t);
                self.composition_caret = *caret;
            }
            Event::Paste(t) => self.paste = Some(t.clone()),
            #[cfg(feature = "clipboard-images")]
            Event::PasteImage(i) => self.image = Some(i.clone()),
            Event::FileDropped(p) => self.files.push(p.clone()),
            Event::Modifiers(m) => self.modifiers = *m,
            Event::Focus(on) => {
                self.focused = *on;
                if !on {
                    self.modifiers = Modifiers::default();
                    self.held.clear();
                    self.composition.clear();
                    self.canceled |= self.down;
                    self.released |= self.down;
                    self.down = false;
                }
            }
        }
    }

    /// Whether a key was pressed and not taken yet.
    pub fn key(&self, key: Key) -> bool {
        self.keys.contains(&key)
    }

    /// Whether a key is down now, for what goes on as long as it is, such as moving in a game. It does not matter
    /// who took the press. The program only hears of a change, so something that moves has to ask for the next
    /// frame.
    pub fn is_held(&self, key: Key) -> bool {
        self.held.contains(&key)
    }

    /// Takes one press of a key, so nothing else reacts to it.
    pub fn take_key(&mut self, key: Key) -> bool {
        let found = self.keys.iter().position(|k| *k == key);
        if let Some(i) = found {
            self.keys.remove(i);
        }
        found.is_some()
    }

    /// Leaves a press that was taken to others.
    #[doc(hidden)]
    pub fn put_back(&mut self, key: Key) {
        self.keys.push(key);
    }

    /// Takes a shortcut such as Ctrl+S, or Command+S on macOS.
    pub fn take_shortcut(&mut self, key: char) -> bool {
        self.modifiers.command && self.take_key(Key::Char(key))
    }

    /// The keys to the left and to the right change places, for a part that is shown in a mirror.
    pub(crate) fn swap_sides(&mut self) {
        for key in self.keys.iter_mut().chain(&mut self.held) {
            *key = match *key {
                Key::Left => Key::Right,
                Key::Right => Key::Left,
                other => other,
            };
        }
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

    fn press(i: &mut Input, t: f64) -> bool {
        i.begin_frame();
        i.apply(&Event::PointerDown, t);
        let double = i.double_clicked;
        i.begin_frame();
        i.apply(&Event::PointerUp, t + 0.05);
        double
    }

    #[test]
    fn double_click_needs_time_and_place() {
        let mut i = Input::default();
        i.apply(&Event::PointerMoved(vec2(10.0, 10.0)), 0.0);
        assert!(!press(&mut i, 0.0));
        assert!(press(&mut i, 0.3));
        assert!(!press(&mut i, 0.5), "a third press starts over");
        assert!(!press(&mut i, 2.0));
        i.apply(&Event::PointerMoved(vec2(40.0, 10.0)), 2.1);
        assert!(!press(&mut i, 2.2));
    }

    #[test]
    fn a_key_is_held_until_it_is_let_go_or_the_window_loses_the_focus() {
        let mut i = Input::new();
        for _ in 0..2 {
            i.apply(&Event::Key(Key::F(5)), 0.0);
        }
        assert!(i.must_defer(&Event::KeyUp(Key::F(5))), "a short press is seen");
        assert!(i.take_key(Key::F(5)) && i.is_held(Key::F(5)));
        i.begin_frame();
        assert!(i.is_held(Key::F(5)));
        i.apply(&Event::KeyUp(Key::F(5)), 0.0);
        assert!(!i.is_held(Key::F(5)));
        i.apply(&Event::Key(Key::Left), 0.0);
        i.swap_sides();
        assert!(i.is_held(Key::Right) && !i.is_held(Key::Left));
        i.apply(&Event::Focus(false), 0.0);
        assert!(!i.is_held(Key::Right));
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
    fn what_two_fingers_do_adds_up() {
        let mut i = Input::default();
        let pinch =
            |scale, x| Event::Pinch(Pinch { center: vec2(x, 5.0), scale, moved: vec2(1.0, 0.0) });
        i.apply(&pinch(2.0, 10.0), 0.0);
        i.apply(&pinch(1.5, 11.0), 0.0);
        for odd in [f32::NAN, 0.0, -1.0, f32::INFINITY] {
            i.apply(&pinch(odd, 90.0), 0.0);
        }
        let both = Pinch { center: vec2(11.0, 5.0), scale: 3.0, moved: vec2(2.0, 0.0) };
        assert_eq!(i.pinch, Some(both));
        i.begin_frame();
        assert_eq!(i.pinch, None);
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
