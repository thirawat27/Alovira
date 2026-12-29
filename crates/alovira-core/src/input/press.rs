//! Presses of the pointer and of a finger.

use super::{Input, Touch};
use crate::geometry::Vec2;

impl Input {
    /// A finger that was lifted points at nothing any more.
    pub(crate) fn lift_finger(&mut self) {
        if self.touch && !self.down {
            self.pointer = None;
        }
    }

    pub(super) fn press(&mut self, time: f64, reach: f32) {
        let p = self.pointer.unwrap_or_default();
        self.double_clicked = self
            .last_press
            .is_some_and(|(t, q)| time - t <= Self::DOUBLE_CLICK_TIME && p.distance(q) <= reach);
        // A third press starts over instead of pairing with the second.
        self.last_press = (!self.double_clicked).then_some((time, p));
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

    pub(super) fn apply_touch(&mut self, touch: Touch, p: Vec2, time: f64) {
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
}
