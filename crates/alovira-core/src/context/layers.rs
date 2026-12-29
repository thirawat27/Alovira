//! Layers above each other, and parts of them that are turned.

use super::{Context, Hit, Wheel};
use crate::geometry::{Rect, Vec2};
use crate::id::{Id, IdMap};
use crate::paint::{DrawList, Limits};
use crate::transform::Placement;

/// Which layers lie above others. Later ones cover earlier ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Order {
    Background,
    #[default]
    Content,
    Bar,
    Window,
    Dialog,
    Popup,
    Toast,
    Tooltip,
}

/// The part of the window that is described is turned or scaled.
#[derive(Clone, Copy)]
pub(super) struct Turned {
    /// From what is described to the window.
    pub(super) to: Placement,
    /// The part of the window that shows it.
    clip: Rect,
}

impl Turned {
    pub(super) fn shows(turned: Option<Self>, rect: Rect, p: Vec2) -> bool {
        match turned {
            None => rect.contains(p),
            Some(t) => t.clip.contains(p) && rect.contains(t.to.undo(p)),
        }
    }
}

/// What [`Context::turn`] changed.
pub(crate) struct Before {
    turned: Option<Turned>,
    pointer: Option<Vec2>,
    delta: Vec2,
    press_origin: Vec2,
    reveal: Option<Rect>,
}

#[derive(Default)]
pub(super) struct Layer {
    pub(super) list: DrawList,
    pub(super) hits: Vec<Hit>,
    pub(super) wheels: Vec<Wheel>,
}

impl Context {
    /// The layer of the page.
    pub(super) fn root() -> (Order, Id) {
        (Order::Content, Id::new("root"))
    }

    /// Where a layer lies among the others.
    pub(super) fn rank(
        raised: &IdMap<(Order, Id), (u64, u64)>,
        layer: (Order, Id),
    ) -> (Order, u64) {
        (layer.0, raised.get(&layer).map_or(0, |r| r.0))
    }

    pub(super) fn sort_layers(&mut self) {
        let raised = &self.raised;
        self.layer_order.sort_by_key(|k| Self::rank(raised, *k));
    }

    /// Runs code that draws into another layer.
    pub fn with_layer<R>(&mut self, order: Order, id: Id, f: impl FnOnce(&mut Self) -> R) -> R {
        let key = (order, id);
        if !self.layer_order.contains(&key) {
            self.layer_order.push(key);
            // A layer that is new or comes back goes to the top of its order.
            let rank = self.raised.entry(key).or_insert((0, 0));
            if rank.1 + 1 < self.frame || rank.0 == 0 {
                self.raise_counter += 1;
                rank.0 = self.raise_counter;
            }
            rank.1 = self.frame;
        }
        self.layers.entry(key).or_default();
        let before = std::mem::replace(&mut self.current, key);
        // A menu turns with the button it opens from. What limits the button does not limit it.
        let turned = self.turned;
        self.turned = turned.map(|t| Turned { clip: Rect::EVERYTHING, ..t });
        let from = self.layer().list.draws.len();
        let result = f(self);
        if let Some(t) = turned.filter(|_| key != before) {
            self.layer().list.place(from, &t.to, Rect::EVERYTHING, &Limits::default());
        }
        self.turned = turned;
        self.current = before;
        result
    }

    /// Everything until [`Context::turn_back`] is described before it is turned and scaled: the
    /// pointer is where it would be then. `clip` is the part that shows it.
    pub(crate) fn turn(&mut self, to: &Placement, clip: Rect) -> Before {
        let i = &mut self.input;
        let before = Before {
            turned: self.turned,
            pointer: i.pointer,
            delta: i.pointer_delta,
            press_origin: i.press_origin,
            reveal: self.reveal_rect.take(),
        };
        i.pointer = i.pointer.map(|p| to.undo(p));
        i.pointer_delta = to.back_along(i.pointer_delta);
        i.press_origin = to.undo(i.press_origin);
        self.turned = Some(match before.turned {
            None => Turned { to: *to, clip },
            Some(t) => Turned { to: to.then(&t.to), clip: t.clip.intersect(t.to.area(clip)) },
        });
        before
    }

    pub(crate) fn turn_back(&mut self, to: &Placement, before: Before) {
        self.turned = before.turned;
        let i = &mut self.input;
        (i.pointer, i.pointer_delta) = (before.pointer, before.delta);
        i.press_origin = before.press_origin;
        self.reveal_rect = self.reveal_rect.map(|r| to.area(r)).or(before.reveal);
    }

    /// Where something that is described now is in the window.
    pub(super) fn in_window(&self, r: Rect) -> Rect {
        self.turned.map_or(r, |t| t.to.area(r))
    }

    /// Order of the current layer.
    pub fn order(&self) -> Order {
        self.current.0
    }

    /// Drawings of the current layer.
    #[doc(hidden)]
    pub fn draw_list(&mut self) -> &mut DrawList {
        &mut self.layer().list
    }

    pub(super) fn layer(&mut self) -> &mut Layer {
        if !self.layer_order.contains(&self.current) {
            self.layer_order.push(self.current);
        }
        self.layers.entry(self.current).or_default()
    }

    /// Whether a layer lies above the current one.
    pub(super) fn is_above(&self, layer: (Order, Id)) -> bool {
        Self::rank(&self.raised, layer) > Self::rank(&self.raised, self.current)
    }
}
