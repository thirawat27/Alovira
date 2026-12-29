//! Rows, columns and grids of widgets.

use super::{Align, Direction, Placed, Ui};
use crate::geometry::{Insets, Rect, vec2};

impl Ui<'_> {
    pub(super) fn row_aligned<R>(
        &mut self,
        align: Align,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let id = self.name("row");
        let before = self.remembered(id).unwrap_or_default();
        let room = (self.available_width() - before.x).max(0.0);
        let offset = match align {
            Align::Start => 0.0,
            Align::Center => room * 0.5,
            Align::End => room,
        };
        // Inside of a row, a row is centered like any other widget.
        let y = match self.direction {
            Direction::Down => 0.0,
            Direction::Right => ((self.row_height - before.y) * 0.5).max(0.0),
        };
        // The contents may take all of the width, wherever the row starts. With only what is right
        // of its start, something that adapts to its space would stay as small as it was at first.
        let end = self.available().max + vec2(offset, 0.0);
        let area = Rect::from_min_max(self.cursor + vec2(offset, y), end);
        let (inner, size) = self.nested(id, area, Direction::Right, before.y, f);
        self.remember(id, size);
        let (old_align, spacing) = (self.align, self.spacing);
        self.align = Align::Start;
        let taken = self.allocate(vec2(offset + size.x, size.y));
        (self.align, self.spacing) = (old_align, spacing);
        Placed { inner, rect: Rect::from_min_size(taken.min + vec2(offset, 0.0), size) }
    }

    /// Places widgets side by side, centered on each other.
    pub fn row<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let align = if self.is_horizontal() { Align::Start } else { self.align };
        self.row_aligned(align, f)
    }

    /// Like [`Ui::row`], for something that scrolls sideways. The row goes on past the edge of the
    /// region, so each widget may be as wide as the region, wherever it starts.
    pub fn endless_row<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row(|ui| {
            ui.endless = true;
            f(ui)
        })
    }

    /// Places widgets side by side in the middle.
    pub fn row_centered<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row_aligned(Align::Center, f)
    }

    /// Places widgets side by side at the right edge.
    pub fn row_right<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        self.row_aligned(Align::End, f)
    }

    /// Places widgets below each other in a column of this width.
    pub fn column<R>(&mut self, width: f32, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let id = self.name("column");
        let before = self.remembered(id).unwrap_or_default();
        let y = match self.direction {
            Direction::Down => 0.0,
            Direction::Right => ((self.row_height - before.y) * 0.5).max(0.0),
        };
        let mut area = self.available();
        area.min.y += y;
        area.max.x = area.min.x + width;
        let align = self.align;
        let (inner, size) = self.nested(id, area, Direction::Down, 0.0, |ui| {
            ui.align = align;
            f(ui)
        });
        if self.is_horizontal() {
            self.remember(id, size);
        }
        self.align = Align::Start;
        let rect = self.allocate(vec2(width, size.y));
        self.align = align;
        Placed { inner, rect }
    }

    /// Places widgets in a column that is at most this wide, in the middle of the region.
    pub fn centered<R>(&mut self, max_width: f32, f: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let room = self.available_width();
        let width = room.min(max_width);
        let side = (room - width) * 0.5;
        self.padded(Insets { left: side, right: side, ..Default::default() }, f)
    }

    /// Places widgets in equal columns. The code runs once per column. For columns of different
    /// widths there is [`Ui::columns`].
    pub fn grid(&mut self, columns: usize, gap: f32, mut f: impl FnMut(&mut Ui, usize)) -> Rect {
        let n = columns.max(1);
        let id = self.name("grid");
        let area = self.part(id);
        let width = ((area.width() - gap * (n - 1) as f32) / n as f32).max(0.0);
        let mut height = 0.0f32;
        for i in 0..n {
            let x = area.min.x + (width + gap) * i as f32;
            let min = vec2(x, area.min.y);
            let cell = Rect::from_min_max(min, vec2(x + width, area.max.y));
            let ((), size) = self.nested(id.with(i), cell, Direction::Down, 0.0, |ui| f(ui, i));
            height = height.max(size.y);
        }
        self.take_part(id, vec2(area.width(), height))
    }

    /// Places widgets with some space around them.
    pub fn padded<R>(
        &mut self,
        padding: impl Into<Insets>,
        f: impl FnOnce(&mut Ui) -> R,
    ) -> Placed<R> {
        let p = padding.into();
        let id = self.name("padded");
        let area = self.part(id).inset(p);
        let align = self.align;
        let (inner, size) = self.nested(id, area, Direction::Down, 0.0, |ui| {
            ui.align = align;
            f(ui)
        });
        let width = if self.is_horizontal() { size.x } else { area.width().max(size.x) };
        let rect = self.take_part(id, vec2(width, size.y) + p.size());
        Placed { inner, rect }
    }
}
