//! Which events have to wait for the next frame, so that none overtakes another one.

use super::{Event, Input, Key, Modifiers, Touch};
use crate::geometry::Vec2;

impl Input {
    /// Whether `event` has to wait for the next frame, because this one already holds something
    /// that it would hide or change. Widgets only see the sum of a frame, and not its order.
    pub fn must_defer(&self, event: &Event) -> bool {
        let clicked = self.pressed || self.released || self.secondary_clicked;
        match event {
            // A press can take the focus from what was written into.
            Event::PointerDown
            | Event::Touch(Touch::Down, _)
            | Event::SecondaryClick
            | Event::MiddleClick
                if self.is_typed() =>
            {
                true
            }
            // And what is written after it belongs to what it chose or opened.
            Event::Key(_) | Event::Text(_) | Event::Compose(..) | Event::Paste(_) if clicked => {
                true
            }
            #[cfg(feature = "clipboard-images")]
            Event::PasteImage(_) => clicked || self.image.is_some(),
            Event::PointerDown
            | Event::PointerMoved(_)
            | Event::PointerLeft
            | Event::Touch(Touch::Down | Touch::Moved, _) => clicked,
            // Only a pointer that is down drags something, so what it moved in this frame has to
            // arrive before it is let go.
            Event::PointerUp => self.released || (self.down && self.pointer_delta != Vec2::ZERO),
            Event::Touch(Touch::Up | Touch::Canceled, _) => self.released,
            Event::Key(k) => self.comes_after_others(*k),
            // Even a short press is held for a frame.
            Event::KeyUp(k) => self.keys.contains(k),
            Event::Text(_) | Event::Compose(..) | Event::Paste(_) => {
                self.paste.is_some() || self.has_acting_key()
            }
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
}
