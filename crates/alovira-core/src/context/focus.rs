//! Which widget gets the keyboard.

use super::{Context, Order};
use crate::access::AccessRequest;
use crate::geometry::Rect;
use crate::id::Id;
use crate::input::Key;

impl Context {
    /// Takes the focus from widgets that are gone or lie below a layer that holds it, and gives it
    /// back once they can have it again.
    pub(super) fn settle_focus(&mut self) {
        let raised = &self.raised;
        let holder = self.holds_focus.iter().max_by_key(|l| Self::rank(raised, **l)).copied();
        self.holder = holder;
        let top = holder.map(|l| Self::rank(raised, l));
        let is_below = |l: &(Order, Id)| top.is_some_and(|t| Self::rank(raised, *l) < t);
        if let Some(f) = self.focus {
            let place = self.focus_order.iter().find(|p| p.0 == f);
            if place.is_some_and(|p| is_below(&p.1)) {
                self.lost_focus.retain(|i| *i != f);
                self.lost_focus.push(f);
                self.focus = None;
            } else if place.is_none() && f != self.kept_focus {
                self.focus = None;
            }
        }
        self.focus_order.retain(|p| !is_below(&p.1));
        if self.focus.is_none() {
            let can_have = |i: &Id| self.focus_order.iter().any(|p| p.0 == *i);
            if let Some(at) = self.lost_focus.iter().rposition(can_have) {
                self.focus = Some(self.lost_focus[at]);
                self.lost_focus.truncate(at);
                self.request_repaint();
            }
        }
        if holder.is_none() {
            self.lost_focus.clear();
        }
        // One that is not there may appear much later, when nobody waits for it any more.
        self.reveal = self.reveal.filter(|r| self.focus == Some(*r));
    }

    pub(super) fn route_focus(&mut self) {
        if self.input.pressed {
            self.focus_visible = false;
        }
        // A finger may still scroll, which leaves the focus where it is.
        let elsewhere = if self.input.touch {
            self.input.released && !self.input.canceled && !self.finger.scrolls()
        } else {
            self.input.pressed
        };
        if elsewhere && self.focus != self.hot {
            self.focus = None;
        }
        // Somebody may press it more than once before the next frame.
        let moves = self.input.composition.is_empty()
            && !(self.focus.is_some() && self.focus == self.tab_for);
        while moves && self.input.take_key(Key::Tab) {
            let (n, back) = (self.focus_order.len(), self.input.modifiers.shift);
            let at = self.focus.and_then(|f| self.focus_order.iter().position(|i| i.0 == f));
            let next = match at {
                _ if n == 0 => None,
                Some(i) if back => Some((i + n - 1) % n),
                Some(i) => Some((i + 1) % n),
                None if back => Some(n - 1),
                None => Some(0),
            };
            if let Some(i) = next {
                self.focus_from_keyboard(self.focus_order[i].0);
            }
        }
        let asked = self.access_requests.iter().rev().find_map(|(id, r)| {
            matches!(r, AccessRequest::Focus | AccessRequest::Increment | AccessRequest::Decrement)
                .then_some(*id)
        });
        if let Some(id) = asked {
            self.focus_from_keyboard(id);
        }
    }

    fn focus_from_keyboard(&mut self, id: Id) {
        self.focus = Some(id);
        self.focus_visible = true;
        self.reveal = Some(id);
        self.request_repaint();
    }

    /// Adds a widget to the order of the Tab key.
    pub fn focusable(&mut self, id: Id, rect: Rect) {
        if self.hidden > 0 {
            return;
        }
        self.focus_order.push((id, self.current));
        if self.reveal == Some(id) {
            self.reveal = None;
            self.reveal_rect = Some(rect);
        }
    }

    /// Leaves the Tab key to a widget while that has the focus, which gets it in
    /// [`Input::take_key`](crate::input::Input::take_key) from the next frame on. Call it in every frame.
    /// The user must still be able to leave the widget with the keyboard, for example by pressing
    /// Escape first.
    pub fn keep_tab(&mut self, id: Id) {
        if self.hidden == 0 {
            self.tab_for = Some(id);
        }
    }

    /// Keeps the keyboard in the current layer and those above it for this frame. Widgets below it
    /// lose the focus and are left out by the Tab key. The one that had the focus gets it back when
    /// no layer asks for this any more. For what has to be dealt with first, such as a dialog.
    pub fn hold_focus(&mut self) {
        if self.hidden == 0 {
            self.holds_focus.push(self.current);
        }
    }

    /// Whether no layer above the current one keeps the keyboard for itself, see
    /// [`Context::hold_focus`]. For keys that work without the focus, such as shortcuts of a page
    /// that a dialog may cover.
    pub fn has_keyboard(&self) -> bool {
        self.holder.is_none_or(|l| !self.is_above(l))
    }

    /// Takes a press of the Escape key to close something in the current layer. Ask in every frame
    /// in which there is something to close: what lies on top is closed first, wherever it comes in
    /// the program.
    pub fn take_escape(&mut self) -> bool {
        if self.hidden > 0 {
            return false;
        }
        self.closes[1].push(self.current);
        !self.closes[0].iter().any(|l| self.is_above(*l)) && self.input.take_key(Key::Escape)
    }

    /// Whether a widget of the current layer has the focus. It is known once the widget was placed.
    pub fn has_focus_here(&self) -> bool {
        self.focus_order.iter().any(|(id, l)| Some(*id) == self.focus && *l == self.current)
    }

    /// Moves the focus to another widget of the current layer, as the arrow keys do in a menu:
    /// `by` widgets on, and around the ends. When none of them has it, it goes to one of the ends.
    /// Only knows what was placed in this frame so far.
    pub fn move_focus(&mut self, by: i32) {
        let here = self.focus_order.iter().filter(|f| f.1 == self.current).map(|f| f.0);
        let here: Vec<Id> = here.collect();
        let count = here.len() as i64;
        if count == 0 || by == 0 {
            return;
        }
        let from = match here.iter().position(|id| Some(*id) == self.focus) {
            Some(at) => at as i64,
            None if by > 0 => -1,
            None => count,
        };
        self.focus_from_keyboard(here[(from + i64::from(by)).rem_euclid(count) as usize]);
    }

    /// Moves the focus to a widget and scrolls to it, as the Tab key would. For the first field with a
    /// mistake, for example.
    pub fn move_focus_to(&mut self, id: Id) {
        // It may come with the next frame.
        self.kept_focus = id;
        self.focus_from_keyboard(id);
    }

    /// The old name of [`Context::scroll_target`].
    #[deprecated(since = "0.10.0", note = "it has the name `scroll_target` now")]
    pub fn reveal(&self) -> Option<Rect> {
        self.scroll_target()
    }

    /// Place of a widget that got the focus in this frame and should scroll into view. It
    /// is known once the widget was placed.
    pub fn scroll_target(&self) -> Option<Rect> {
        self.reveal_rect
    }

    /// Widget with the keyboard focus.
    pub fn focus(&self) -> Option<Id> {
        self.focus
    }

    /// Gives the keyboard focus to a widget, or to none.
    pub fn set_focus(&mut self, id: Option<Id>) {
        self.kept_focus = id.unwrap_or(self.kept_focus);
        if self.focus != id {
            self.focus = id;
            self.request_repaint();
        }
    }

    /// Whether the widget should show that it has the focus, because it got it from the
    /// keyboard or a screen reader.
    pub fn shows_focus(&self, id: Id) -> bool {
        self.focus_visible && self.focus == Some(id)
    }

    /// Whether keys belong to the interface, because a widget has the focus.
    pub fn wants_keyboard(&self) -> bool {
        self.focus.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::geometry::{rect, vec2};
    use crate::input::Event;

    #[test]
    fn a_widget_may_keep_the_tab_key() {
        let (a, b) = (Id::new("a"), Id::new("b"));
        let mut ctx = Context::default();
        let mut time = 0.0;
        let mut frame = |ctx: &mut Context, keeps: bool, events: Vec<Event>| {
            time += 1.0;
            let mut got = false;
            ctx.run(Viewport::new(vec2(100.0, 100.0), 1.0), time, events, |ctx| {
                for (i, id) in [a, b].into_iter().enumerate() {
                    let place = rect(0.0, 20.0 * i as f32, 10.0, 10.0);
                    ctx.focusable(id, place);
                }
                if keeps {
                    ctx.keep_tab(a);
                }
                got |= ctx.input.take_key(Key::Tab);
            });
            got
        };
        ctx.set_focus(Some(a));
        frame(&mut ctx, true, vec![]);
        ctx.set_focus(Some(a));
        frame(&mut ctx, true, vec![]);
        assert!(frame(&mut ctx, false, vec![Event::Key(Key::Tab)]), "it gets the key");
        assert_eq!(ctx.focus(), Some(a));
        assert!(!frame(&mut ctx, true, vec![Event::Key(Key::Tab)]), "not any more");
        assert_eq!(ctx.focus(), Some(b));
        assert!(!frame(&mut ctx, true, vec![Event::Key(Key::Tab)]), "it has no focus");
        assert_eq!(ctx.focus(), Some(a));
    }
}
