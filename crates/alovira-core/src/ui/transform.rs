//! Parts that are turned, scaled or moved as a whole.

use super::{Direction, Placed, Ui};
use crate::context::Response;
use crate::geometry::{Rect, vec2};
use crate::paint::Limits;
use crate::transform::{Placement, Transform};

impl Ui<'_> {
    /// Shows something that reads from the left everywhere, such as a clock or a diagram, in a window that is
    /// [`right_to_left`](crate::Theme::right_to_left). Everywhere else this does nothing.
    ///
    /// A [`Response`] from inside tells places as they are there.
    ///
    /// ```
    /// use alovira_core::{Align, Ui};
    ///
    /// fn time(ui: &mut Ui, digits: impl FnOnce(&mut Ui)) {
    ///     ui.left_to_right(|ui| ui.arrange(Align::Start, digits));
    /// }
    /// ```
    pub fn left_to_right<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R {
        self.unmirrored(f).0
    }

    /// Like [`Ui::left_to_right`] for one widget, whose response tells places as they are around it.
    #[doc(hidden)]
    pub fn widget_from_left(&mut self, f: impl FnOnce(&mut Ui) -> Response) -> Response {
        let (mut r, to) = self.unmirrored(f);
        if let Some(to) = to {
            r.rect = to.area(r.rect);
            r.pointer = r.pointer.map(|p| to.apply(p));
            r.delta = to.along(r.delta);
        }
        r
    }

    /// Mirrors a part once more, which has the size it had in the last frame, and tells how.
    fn unmirrored<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> (R, Option<Placement>) {
        if !self.ctx.is_mirrored() {
            return (f(self), None);
        }
        let id = self.name("from left");
        let before = self.remembered(id).unwrap_or_default();
        let offset = match self.direction {
            Direction::Down => vec2(self.align.offset(self.available_width() - before.x), 0.0),
            Direction::Right => vec2(0.0, self.down_in_row(before.y)),
        };
        let end = self.available().max + vec2(offset.x, 0.0);
        let area = Rect::from_min_max(self.cursor + offset, end);
        let to = Placement::mirror(Rect::from_min_size(area.min, before));
        let clip = self.limits.clip;
        let inside = if clip == Rect::EVERYTHING { clip } else { to.undo_area(clip) };
        let new = Limits { clip: inside, masks: Vec::new(), ..self.limits };
        let limits = std::mem::replace(&mut self.limits, new);
        let from = self.ctx.draw_list().draws.len();
        let turned = self.ctx.turn(&to, clip);
        let (direction, row) = (self.direction, self.row_height);
        let (inner, size) = self.nested(id, area, direction, row, f);
        self.ctx.turn_back(&to, turned);
        self.ctx.draw_list().place(from, &to, inside, &limits);
        self.limits = limits;
        self.remember(id, size);
        self.allocate_at_start(vec2(offset.x + size.x, size.y));
        (inner, Some(to))
    }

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
            Direction::Down => vec2(self.align.offset(self.available_width() - before.x), 0.0),
            Direction::Right => vec2(0.0, self.down_in_row(before.y)),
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
        let taken = self.allocate_at_start(vec2(offset.x + size.x, size.y));
        Placed { inner, rect: Rect::from_min_size(taken.min + vec2(offset.x, 0.0), size) }
    }
}
