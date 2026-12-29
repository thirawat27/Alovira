//! Columns and rows that divide the room between them.

use super::{Direction, Ui};
use crate::geometry::{Rect, vec2};
use crate::id::Id;

/// How much of the room a column of [`Ui::columns`] or a row of [`Ui::rows`] takes.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Length {
    /// This many points.
    Fixed(f32),
    /// A share of what the others leave: one with 2 gets twice as much as one with 1.
    Fill(f32),
    /// As much as its content needs. That has to have a size of its own: something that takes all
    /// the room it can get, such as a card, also gets it here.
    Fit,
}

/// The room that columns share.
struct Shares {
    /// What the ones that fill have together, and how much of it they ask for.
    left: f32,
    weights: f32,
    /// What the ones that fit their content may still take. Each only depends on the ones before
    /// it, so all of them come to rest.
    room: f32,
}

impl Shares {
    /// Of a `whole` length, without the `gaps`. `fitting` is what a column that fits took before.
    fn new(
        lengths: &[Length],
        whole: f32,
        gaps: f32,
        mut fitting: impl FnMut(usize) -> f32,
    ) -> Self {
        /// More than any screen has is the inside of something that scrolls.
        const ENDLESS: f32 = 1e5;
        let (mut fixed, mut fit) = (gaps, 0.0);
        for (i, l) in lengths.iter().enumerate() {
            match l {
                Length::Fixed(v) => fixed += v.max(0.0),
                Length::Fit => fit += fitting(i),
                Length::Fill(_) => {}
            }
        }
        Self {
            left: if whole < ENDLESS { (whole - fixed - fit).max(0.0) } else { 0.0 },
            weights: lengths.iter().map(|l| l.weight()).sum(),
            room: (whole - fixed).max(0.0),
        }
    }

    /// What a column may take.
    fn length(&self, l: Length) -> f32 {
        match l {
            Length::Fixed(v) => v.max(0.0),
            Length::Fill(_) if self.weights > 0.0 => self.left * l.weight() / self.weights,
            Length::Fill(_) => 0.0,
            Length::Fit => self.room,
        }
    }
}

impl Length {
    fn weight(self) -> f32 {
        match self {
            Self::Fill(w) if w.is_finite() => w.max(0.0),
            _ => 0.0,
        }
    }
}

impl Ui<'_> {
    /// Places widgets in columns side by side, [`Ui::spacing`] apart. The code runs once per
    /// column.
    ///
    /// ```
    /// use alovira_core::{Length, Ui};
    ///
    /// fn page(ui: &mut Ui) {
    ///     // A side bar, the content, and a column that is as wide as what is in it.
    ///     let widths = [Length::Fixed(200.0), Length::Fill(1.0), Length::Fit];
    ///     ui.columns(&widths, |ui, column| match column {
    ///         0 => ui.space(8.0),
    ///         1 => ui.space(8.0),
    ///         _ => ui.space(8.0),
    ///     });
    /// }
    /// ```
    pub fn columns(&mut self, widths: &[Length], f: impl FnMut(&mut Ui, usize)) -> Rect {
        let id = self.name("columns");
        self.divide(id, Direction::Right, widths, f)
    }

    /// Places widgets in rows below each other, [`Ui::spacing`] apart, that divide the height which
    /// is left. The code runs once per row. For example a bar, the content, and a line at the lower
    /// edge: `[Length::Fit, Length::Fill(1.0), Length::Fixed(24.0)]`.
    ///
    /// Inside of what scrolls there is no end to the height, so nothing is left to fill there.
    pub fn rows(&mut self, heights: &[Length], f: impl FnMut(&mut Ui, usize)) -> Rect {
        let id = self.name("rows");
        self.divide(id, Direction::Down, heights, f)
    }

    pub(super) fn divide(
        &mut self,
        id: Id,
        way: Direction,
        lengths: &[Length],
        mut f: impl FnMut(&mut Ui, usize),
    ) -> Rect {
        let across = way == Direction::Right;
        let (area, gap) = (self.part(id), self.spacing);
        let gaps = gap * lengths.len().saturating_sub(1) as f32;
        let mut shares = Shares::new(lengths, way.along(area.size()), gaps, |i| {
            way.along(self.remembered(id.with(i)).unwrap_or_default())
        });
        let (from, side) = (way.along(area.min), way.across(area.min));
        let mut start = from;
        let mut most = 0.0f32;
        for (i, l) in lengths.iter().enumerate() {
            let length = shares.length(*l);
            let end = way.vec2(start + length, way.across(area.max));
            let cell = Rect::from_min_max(way.vec2(start, side), end);
            let id = id.with(i);
            let ((), size) = self.nested(id, cell, Direction::Down, 0.0, |ui| f(ui, i));
            most = most.max(way.across(size));
            let taken = if *l == Length::Fit {
                self.remember(id, size);
                let taken = way.along(size);
                shares.room = (shares.room - taken).max(0.0);
                taken
            } else {
                length
            };
            start += taken + gap;
        }
        let taken = if lengths.is_empty() { 0.0 } else { start - gap - from };
        let size = if across { vec2(taken, most) } else { vec2(area.width().max(most), taken) };
        self.take_part(id, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Context, Repaint, Viewport};
    use crate::text::TextEngine;
    use Length::{Fill, Fit, Fixed};

    /// The cells of a window of 400 by 300, whose content has these sizes, and what was taken.
    fn place(way: Direction, lengths: &[Length], content: &[f32], width: f32) -> (Vec<Rect>, Rect) {
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let (mut cells, mut whole) = (Vec::new(), Rect::ZERO);
        for frame in 0..4 {
            let view = Viewport::new(vec2(width, 300.0), 1.0);
            let out = ctx.run(view, f64::from(frame) / 60.0, [], |ctx| {
                Ui::root(ctx, |ui| {
                    ui.spacing = 10.0;
                    cells.clear();
                    let mut cell = |ui: &mut Ui, i: usize| {
                        cells.push(ui.available());
                        let size = content.get(i).copied().unwrap_or(5.0);
                        ui.allocate(vec2(size, size));
                    };
                    whole = match way {
                        Direction::Right => ui.columns(lengths, &mut cell),
                        Direction::Down => ui.rows(lengths, &mut cell),
                    };
                });
            });
            assert!(frame == 0 || out.repaint == Repaint::Wait, "it comes to rest");
        }
        (cells, whole)
    }

    fn across(lengths: &[Length], content: &[f32]) -> Vec<(f32, f32)> {
        let cells = place(Direction::Right, lengths, content, 400.0).0;
        cells.iter().map(|c| (c.min.x, c.max.x)).collect()
    }

    #[test]
    fn columns_share_what_is_left() {
        let got = across(&[Fixed(100.0), Fill(1.0), Fill(2.0)], &[]);
        let third = 280.0 / 3.0;
        assert_eq!(got[0], (0.0, 100.0));
        assert!((got[1].1 - 110.0 - third).abs() < 0.01 && (got[2].1 - 400.0).abs() < 0.01);
    }

    #[test]
    fn a_column_is_as_wide_as_its_content() {
        // The one that fills ends where the one that fits its content begins.
        let got = across(&[Fixed(50.0), Fill(1.0), Fit], &[5.0, 5.0, 70.0]);
        assert_eq!((got[1], got[2].0), ((60.0, 320.0), 330.0));
        // Two that want more than there is do not push each other around.
        let got = across(&[Fit, Fit, Fill(1.0)], &[390.0, 390.0]);
        assert_eq!(got[0].0, 0.0);
        assert_eq!(got[2].0, got[2].1, "nothing is left");
    }

    #[test]
    fn rows_divide_the_height() {
        let (cells, whole) = place(Direction::Down, &[Fit, Fill(1.0), Fixed(24.0)], &[40.0], 400.0);
        let ends: Vec<_> = cells.iter().map(|c| (c.min.y, c.max.y)).collect();
        assert_eq!((ends[0].0, ends[1], ends[2]), (0.0, (50.0, 266.0), (276.0, 300.0)));
        assert_eq!(whole.size(), vec2(400.0, 300.0));
    }

    #[test]
    fn odd_lengths_do_no_harm() {
        assert_eq!(place(Direction::Right, &[], &[], 400.0).1.size(), vec2(0.0, 0.0));
        let odd = [Fill(f32::NAN), Fill(-1.0), Fill(f32::INFINITY), Fixed(-5.0), Fill(0.0)];
        for (a, b) in across(&odd, &[0.0; 5]) {
            assert!(a.is_finite() && a == b, "{a} {b}");
        }
        // Too little room: what has a size keeps it, and what fills gets nothing.
        let (cells, whole) =
            place(Direction::Right, &[Fixed(300.0), Fill(1.0), Fixed(50.0)], &[], 200.0);
        assert_eq!((cells[0].width(), cells[1].width(), cells[2].width()), (300.0, 0.0, 50.0));
        assert_eq!(whole.width(), 370.0);
    }

    #[test]
    fn nothing_is_filled_where_the_height_has_no_end() {
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let view = Viewport::new(vec2(400.0, 300.0), 1.0);
        let mut whole = Rect::ZERO;
        ctx.run(view, 0.0, [], |ctx| {
            Ui::root(ctx, |ui| {
                let endless = Rect::from_min_size(vec2(0.0, 0.0), vec2(400.0, 1e6));
                let id = ui.id().with("endless");
                whole =
                    ui.at(id, endless, |ui| ui.rows(&[Fixed(20.0), Fill(1.0)], |_, _| {})).inner;
            });
        });
        assert!(whole.height() < 60.0, "{whole:?}");
    }
}
