//! Which widget the pointer belongs to.

use super::Context;
use super::layers::Turned;
use super::response::{Response, Sense};
use crate::access::AccessRequest;
use crate::geometry::{Rect, Vec2, vec2};
use crate::id::Id;
use crate::input::{Key, Pinch};

pub(super) struct Hit {
    pub(super) id: Id,
    rect: Rect,
    pub(super) turned: Option<Turned>,
}

impl Hit {
    pub(super) fn is_at(&self, p: Vec2) -> bool {
        Turned::shows(self.turned, self.rect, p)
    }
}

pub(super) struct Wheel {
    pub(super) id: Id,
    rect: Rect,
    pub(super) turned: Option<Turned>,
    pub(super) x: bool,
    pub(super) y: bool,
    /// Whether it zooms, which is all that it takes then.
    pub(super) zooms: bool,
}

impl Wheel {
    pub(super) fn is_at(&self, p: Vec2) -> bool {
        Turned::shows(self.turned, self.rect, p)
    }
}

impl Context {
    /// Finds what lies under the pointer, from what the last frame placed.
    pub(super) fn find_targets(&mut self) {
        (self.hot, self.hot_in, self.wheel_x, self.wheel_y) = (None, None, None, None);
        self.zoomed = None;
        let Some(p) = self.input.pointer else { return };
        (self.wheel_x, self.wheel_y) = (self.wheel_at(p, 0), self.wheel_at(p, 1));
        self.zoomed = self.wheel_at(p, 2);
        for key in self.layer_order.iter().rev() {
            let Some(layer) = self.layers.get(key) else { continue };
            if let Some(hit) = layer.hits.iter().rev().find(|h| h.is_at(p)) {
                (self.hot, self.hot_in) = (Some(hit.id), Some(*key));
                // The page itself stays below everything that floats over it.
                let clicked = self.input.pressed || self.input.secondary_clicked;
                if clicked && *key != Self::root() {
                    self.raise_counter += 1;
                    self.raised.insert(*key, (self.raise_counter, self.frame));
                }
                break;
            }
        }
    }

    /// Gives a press on a widget to it, and all that happens until it ends.
    fn hold(&mut self, r: &mut Response, over: bool, sense: Sense) {
        if over && self.input.pressed {
            self.active = Some(r.id);
            self.active_in = (self.current, sense);
            r.pressed = true;
            r.double_clicked = self.input.double_clicked;
        }
        if self.active == Some(r.id) {
            r.held = self.input.down;
            r.released = self.input.released;
            r.delta = if r.held { self.input.pointer_delta } else { Vec2::ZERO };
        }
    }

    /// Registers a widget and tells what happened to it. `clip` is the part of the window
    /// that shows it.
    pub fn interact(
        &mut self,
        id: Id,
        rect: Rect,
        clip: Rect,
        sense: Sense,
        enabled: bool,
    ) -> Response {
        let mut r = Response::idle(id, rect);
        if self.hidden > 0 {
            return r;
        }
        let (visible, turned) = (rect.intersect(clip), self.turned);
        self.layer().hits.push(Hit { id, rect: visible, turned });
        r.pointer = self.input.pointer;
        if !enabled {
            return r;
        }
        let over = self.hot == Some(id) && self.input.pointer.is_some_and(|p| visible.contains(p));
        r.hovered = over && self.active.is_none_or(|a| a == id);
        r.secondary_clicked = over && self.input.secondary_clicked;
        r.focused = self.focus == Some(id);
        if sense == Sense::Hover {
            return r;
        }
        self.hold(&mut r, over, sense);
        r.clicked = match sense {
            // A finger that lands may be about to scroll.
            Sense::Press if !self.input.touch => r.pressed,
            _ => r.released && over && !self.input.canceled,
        };
        if sense != Sense::Drag && r.focused && self.focus_visible {
            r.clicked |= self.input.take_key(Key::Enter) || self.input.take_key(Key::Space);
        }
        r.clicked |= self.take_access(id, |q| matches!(q, AccessRequest::Click)).is_some();
        if r.clicked || r.released {
            self.request_repaint();
        }
        r
    }

    /// Lets a widget take over a press that began on another one inside of it, such as when a row
    /// is pulled by a button in it. The other one is not clicked then. Widgets that are dragged
    /// themselves keep the press.
    pub fn take_press(&mut self, id: Id, area: Rect) {
        let (layer, sense) = self.active_in;
        let free = self.active.is_some() && layer == self.current && sense != Sense::Drag;
        if self.input.down && free && area.contains(self.input.press_origin) {
            self.active = Some(id);
        }
    }

    /// Gives a press in an area to this widget until the button is let go, unless a widget in there took it. Call it
    /// after all of them.
    #[doc(hidden)]
    pub fn take_free_press(&mut self, id: Id, area: Rect) -> bool {
        let inside = self.input.pointer.is_some_and(|p| area.contains(p)) && !self.is_covered();
        let free = self.hidden == 0 && self.input.pressed && self.active.is_none() && inside;
        if free {
            (self.active, self.active_in) = (Some(id), (self.current, Sense::Drag));
        }
        free
    }

    /// Whether a press belongs to this widget and goes on.
    #[doc(hidden)]
    pub fn holds_press(&self, id: Id) -> bool {
        self.active == Some(id) && self.input.down
    }

    /// Registers an area that scrolls and returns the wheel movement it receives.
    pub fn wheel(&mut self, id: Id, rect: Rect, x: bool, y: bool) -> Vec2 {
        if self.hidden > 0 {
            return Vec2::ZERO;
        }
        let turned = self.turned;
        self.layer().wheels.push(Wheel { id, rect, turned, x, y, zooms: false });
        if self.input.modifiers.ctrl && self.zoomed.is_some() {
            // It turns for the area that zooms there.
            return Vec2::ZERO;
        }
        // What is larger moves as far in the window as anything else.
        let d = self.input.scroll / turned.map_or(1.0, |t| t.to.scale);
        let d = if self.is_mirrored() { vec2(-d.x, d.y) } else { d };
        vec2(
            if x && self.wheel_x == Some(id) { d.x } else { 0.0 },
            if y && self.wheel_y == Some(id) { d.y } else { 0.0 },
        )
    }

    /// Registers an area that zooms and returns what two fingers did on it, or on a touch pad while
    /// the pointer was over it. Turning the wheel with Ctrl counts as well. Nothing scrolls then,
    /// and without Ctrl the wheel still belongs to what lies around it.
    pub fn pinch(&mut self, id: Id, rect: Rect) -> Option<Pinch> {
        if self.hidden > 0 {
            return None;
        }
        let turned = self.turned;
        self.layer().wheels.push(Wheel { id, rect, turned, x: false, y: false, zooms: true });
        let place = |p: Pinch| match turned {
            None => p,
            Some(t) => Pinch {
                center: t.to.undo(p.center),
                moved: t.to.back_along(p.moved),
                scale: p.scale,
            },
        };
        if let Some(p) = self.input.pinch.filter(|p| self.wheel_at(p.center, 2) == Some(id)) {
            self.input.pinch = None;
            return Some(place(p));
        }
        let pointer = self.input.pointer?;
        let turns = self.input.modifiers.ctrl && self.input.scroll != Vec2::ZERO;
        if !turns || self.zoomed != Some(id) {
            return None;
        }
        /// How far the wheel goes, in points, to make everything about 2.7 times as large.
        const TURN: f32 = 400.0;
        let by = self.input.scroll.y + self.input.scroll.x;
        self.input.scroll = Vec2::ZERO;
        // The pointer is where it would be in what is turned.
        let scale = (by / TURN).clamp(-2.0, 2.0).exp();
        Some(Pinch { center: pointer, moved: Vec2::ZERO, scale })
    }

    /// Whether the pointer belongs to the interface: it is over a widget, or drags one. A program
    /// around the interface should ignore the pointer then.
    pub fn wants_pointer(&self) -> bool {
        self.hot.is_some() || self.active.is_some()
    }

    /// Whether the last frame placed a widget at this point.
    pub fn is_widget_at(&self, p: Vec2) -> bool {
        let layers = self.layer_order.iter().filter_map(|k| self.layers.get(k));
        layers.flat_map(|l| &l.hits).any(|h| h.is_at(p))
    }

    /// Whether the pointer is over a widget of a layer above the current one, such as a menu that
    /// was opened from here.
    pub fn is_covered(&self) -> bool {
        self.hot_in.is_some_and(|l| self.is_above(l))
    }

    /// What the pointer is over, and the layer that it lies in.
    #[doc(hidden)]
    pub fn hit(&self) -> Option<(Id, (super::Order, Id))> {
        self.hot.zip(self.hot_in)
    }

    /// Whether the pointer is over nothing that reacts.
    pub fn pointer_is_free(&self) -> bool {
        self.hot.is_none()
    }
}
