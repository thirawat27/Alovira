//! Parts that are turned, scaled or moved as a whole.

use super::{Align, Direction, Placed, Ui};
use crate::geometry::{Rect, Vec2, vec2};
use crate::paint::Limits;
use crate::transform::Transform;

impl Ui<'_> {
    /// Shows widgets turned, scaled or moved, below each other in a region of their own. They work as
    /// usual, and what opens from them, such as a menu, is transformed as well. The layout takes the
    /// space they would have without it, so a card can grow or tilt without moving its neighbors.
    ///
    /// ```
    /// use alovira_core::{Motion, Transform, Ui};
    ///
    /// fn card(ui: &mut Ui, up: bool, show: impl FnOnce(&mut Ui)) {
    ///     let id = ui.id().with("lift");
    ///     let t = ui.ctx.animate(id, if up { 1.0 } else { 0.0 }, Motion::BOUNCY);
    ///     ui.transformed(Transform::turn(-0.05 * t).scaled(1.0 + 0.1 * t), show);
    /// }
    /// ```
    pub fn transformed<R>(
        &mut self,
        transform: Transform,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let id = self.name("transformed");
        let before = self.remembered(id).unwrap_or_default();
        let offset = match self.direction {
            Direction::Down => {
                let room = (self.available_width() - before.x).max(0.0);
                match self.align {
                    Align::Start => Vec2::ZERO,
                    Align::Center => vec2(room * 0.5, 0.0),
                    Align::End => vec2(room, 0.0),
                }
            }
            Direction::Right => vec2(0.0, ((self.row_height - before.y) * 0.5).max(0.0)),
        };
        // As in a row, the contents may take all of the width.
        let end = self.available().max + vec2(offset.x, 0.0);
        let area = Rect::from_min_max(self.cursor + offset, end);
        let to = transform.place(Rect::from_min_size(area.min, before));
        let (inner, size) = if to.is_nothing() {
            self.nested(id, area, Direction::Down, 0.0, f)
        } else {
            let clip = self.limits.clip;
            let inside = if clip == Rect::EVERYTHING { clip } else { to.undo_area(clip) };
            let there = to.scale > Transform::LEAST;
            let opacity = if there { self.limits.opacity } else { 0.0 };
            let new = Limits { clip: inside, masks: Vec::new(), opacity, ..self.limits };
            let limits = std::mem::replace(&mut self.limits, new);
            let from = self.ctx.draw_list().draws.len();
            // Nothing is hovered or clicked at no size.
            let turned = self.ctx.turn(&to, if there { clip } else { Rect::ZERO });
            let result = self.nested(id, area, Direction::Down, 0.0, f);
            self.ctx.turn_back(&to, turned);
            self.ctx.draw_list().place(from, &to, inside, &limits);
            self.limits = limits;
            result
        };
        self.remember(id, size);
        let (align, spacing) = (self.align, self.spacing);
        self.align = Align::Start;
        let taken = self.allocate(vec2(offset.x + size.x, size.y));
        (self.align, self.spacing) = (align, spacing);
        Placed { inner, rect: Rect::from_min_size(taken.min + vec2(offset.x, 0.0), size) }
    }
}
