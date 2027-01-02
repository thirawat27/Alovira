//! What a finger does that a pointer does not: it scrolls what it is on, which glides on when it
//! lets go, and it opens menus by resting.

use std::time::Duration;

use super::{Context, Sense};
use crate::geometry::{Vec2, vec2};
use crate::id::Id;

/// What the finger does, from when it lands until what it threw comes to rest.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Finger {
    /// When it landed.
    since: f64,
    /// When it last moved what it scrolls.
    moved: f64,
    /// It is known what the finger does. That no longer changes until it is lifted.
    decided: bool,
    /// The area it scrolls or threw, along an axis.
    way: Option<(Id, usize)>,
    /// Points per second along that axis.
    speed: f32,
}

fn along(v: Vec2, axis: usize) -> f32 {
    if axis == 0 { v.x } else { v.y }
}

impl Finger {
    /// How far it has to move until it is not a tap.
    const SLOP: f32 = 8.0;
    /// How long it has to rest to open a menu.
    const REST: f64 = 0.5;
    /// Seconds without movement after which nothing is thrown.
    const PAUSE: f64 = 0.08;
    /// Slower than this, in points per second, what was thrown comes to rest.
    const SLOWEST: f32 = 20.0;
    const FASTEST: f32 = 8000.0;
    /// Something that glides faster than this is stopped by a tap, which then clicks nothing.
    const CATCH: f32 = 60.0;
    /// Seconds in which the speed falls to about a third.
    const GLIDE: f32 = 0.325;

    /// Whether it scrolls, or what it threw did not come to rest.
    pub(super) fn scrolls(&self) -> bool {
        self.way.is_some()
    }
}

impl Context {
    /// A finger may land on something that glides, which only stops that. Runs before anything
    /// looks for what was pressed.
    pub(super) fn land_finger(&mut self) {
        if !self.input.touch {
            self.finger = Finger::default();
        } else if self.input.pressed {
            let p = self.input.press_origin;
            let way = self.finger.way.filter(|(id, axis)| {
                self.finger.speed.abs() > Finger::CATCH && self.wheel_at(p, *axis) == Some(*id)
            });
            self.finger =
                Finger { since: self.time, decided: way.is_some(), way, ..Finger::default() };
            if way.is_some() {
                (self.input.pressed, self.input.double_clicked) = (false, false);
            }
        }
    }

    /// Turns the movement of the finger into scrolling.
    pub(super) fn follow_finger(&mut self) {
        if !self.input.touch {
            return;
        }
        // A quick finger moves and lifts within one frame.
        if (self.input.down || self.input.released) && !self.finger.decided {
            self.decide();
        }
        let Some((id, axis)) = self.finger.way else { return };
        let by = if self.input.down || self.input.released {
            let by = along(self.upright(id, self.input.pointer_delta), axis);
            if by != 0.0 && self.dt > 0.0 {
                let speed = (by / self.dt).clamp(-Finger::FASTEST, Finger::FASTEST);
                self.finger.speed += (speed - self.finger.speed) * (1.0 - (-self.dt / 0.03).exp());
                self.finger.moved = self.time;
            }
            let rested = self.time - self.finger.moved > Finger::PAUSE;
            if self.input.released && (rested || self.input.canceled) {
                self.finger.speed = 0.0;
            }
            by
        } else {
            let by = self.finger.speed * self.dt;
            self.finger.speed *= (-self.dt / Finger::GLIDE).exp();
            by
        };
        if !self.input.down {
            let slow = self.finger.speed.abs() < Finger::SLOWEST;
            // The frame in which it is lifted still has to know that it scrolled.
            if !self.input.released && (slow || !self.has_wheel(id)) {
                self.finger.way = None;
            }
            self.request_repaint();
        }
        let v = if axis == 0 { vec2(by, 0.0) } else { vec2(0.0, by) };
        self.input.scroll = v;
        (self.wheel_x, self.wheel_y) = if axis == 0 { (Some(id), None) } else { (None, Some(id)) };
        // Nothing below a finger that scrolls is hovered or clicked.
        (self.hot, self.hot_in) = (None, None);
    }

    /// Finds out whether a finger scrolls, drags or rests.
    fn decide(&mut self) {
        let from = self.input.press_origin;
        let mut d = self.input.pointer.unwrap_or(from) - from;
        let left = Finger::REST - (self.time - self.finger.since);
        if d.x.abs().max(d.y.abs()) > Finger::SLOP {
            self.finger.decided = true;
            // What lies there may be turned, and then scrolls another way.
            if let Some(id) = self.wheel_at(from, 1).or_else(|| self.wheel_at(from, 0)) {
                d = self.upright(id, d);
            }
            let axis = usize::from(d.y.abs() >= d.x.abs());
            self.finger.way = self.scrolled_by_finger(axis).map(|id| (id, axis));
            if self.finger.way.is_some() {
                self.active = None;
                self.input.forget_press();
            }
        } else if !self.input.down {
            // It was a tap.
        } else if left <= 0.0 {
            self.finger.decided = true;
            self.input.secondary_clicked = true;
        } else {
            self.request_repaint_after(Duration::from_secs_f64(left));
        }
    }

    /// The area that a finger scrolls along an axis, unless what it is on is dragged itself.
    fn scrolled_by_finger(&self, axis: usize) -> Option<Id> {
        let id = self.wheel_at(self.input.press_origin, axis)?;
        // What can be scrolled and dragged, such as a row with actions, follows the finger itself.
        let itself = self.layers.values().any(|l| l.hits.iter().any(|h| h.id == id));
        // Such a row only takes one direction, and leaves the other to what it lies in.
        let dragged =
            self.active.is_some_and(|a| self.active_in.1 == Sense::Drag && !self.has_wheel(a));
        (!itself && !dragged).then_some(id)
    }

    /// A way of the finger, as an area sees it that may be turned. It is not seen in a mirror yet, because
    /// [`Context::wheel`] does that for everything that scrolls.
    fn upright(&self, id: Id, way: Vec2) -> Vec2 {
        let mut wheels = self.layers.values().flat_map(|l| &l.wheels);
        let turned = wheels.find(|w| w.id == id).and_then(|w| w.turned);
        turned.map_or(way, |t| {
            let way = t.to.back_along(way) * t.to.scale;
            if t.to.flip { vec2(-way.x, way.y) } else { way }
        })
    }

    fn has_wheel(&self, id: Id) -> bool {
        self.layers.values().any(|l| l.wheels.iter().any(|w| w.id == id))
    }

    /// The topmost area at a point that scrolls along an axis, or that zooms for 2, from what the last frame placed.
    pub(super) fn wheel_at(&self, p: Vec2, axis: usize) -> Option<Id> {
        for key in self.layer_order.iter().rev() {
            let Some(layer) = self.layers.get(key) else { continue };
            let fits = |w: &&super::Wheel| w.is_at(p) && [w.x, w.y, w.zooms][axis];
            if let Some(w) = layer.wheels.iter().rev().find(fits) {
                return Some(w.id);
            }
            if layer.hits.iter().any(|h| h.is_at(p)) {
                break;
            }
        }
        None
    }

    /// The [`Sense`] for a widget that a mouse drags at once, and on which a finger may also
    /// scroll what the widget lies in, such as a text field.
    pub fn drag_sense(&self) -> Sense {
        if self.has_finger() { Sense::Click } else { Sense::Drag }
    }

    /// Whether the pointer is a finger on the screen.
    pub fn has_finger(&self) -> bool {
        self.input.touch && self.input.pointer.is_some()
    }

    /// Whether the pointer may lift what it holds. A finger has to rest on it first, or move
    /// where nothing scrolls. A mouse always may.
    pub fn may_lift(&self) -> bool {
        !self.input.touch || (self.finger.decided && self.finger.way.is_none())
    }

    /// Whether a finger holds the content of this scrolling area.
    pub fn is_held_by_finger(&self, id: Id) -> bool {
        self.input.down && self.finger.way.is_some_and(|w| w.0 == id)
    }

    /// Whether a finger threw the content of this scrolling area, and it did not come to rest.
    pub fn is_gliding(&self, id: Id) -> bool {
        !self.input.down && self.finger.way.is_some_and(|w| w.0 == id)
    }

    /// Slows down what a finger threw, because it is past its end.
    pub fn brake(&mut self) {
        self.finger.speed *= (-22.0 * self.dt).exp();
    }
}
