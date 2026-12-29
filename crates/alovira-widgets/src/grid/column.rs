//! The columns of a grid, and where they begin and end.

use alovira_core::{Rect, rect, vec2};

use crate::util::Text;

/// A column of a [`DataGrid`](crate::DataGrid).
#[derive(Clone, Debug)]
#[must_use = "a column does nothing by itself"]
pub struct Column<'a> {
    pub(super) title: Text<'a>,
    width: f32,
    fills: bool,
    pub(super) at_end: bool,
    pub(super) sortable: bool,
    pub(super) largest_first: bool,
    pub(super) editable: bool,
    pub(super) filterable: bool,
}

impl<'a> Column<'a> {
    /// Narrower than this nothing can be read.
    pub(super) const LEAST: f32 = 44.0;

    /// A column with a title.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self {
            title: title.into(),
            width: 120.0,
            fills: false,
            at_end: false,
            sortable: false,
            largest_first: false,
            editable: false,
            filterable: false,
        }
    }

    /// Width in points, until the user changes it.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(Self::LEAST);
        self
    }

    /// Takes the space that the others leave. Otherwise the last column does.
    pub fn fill(mut self) -> Self {
        self.fills = true;
        self
    }

    /// Puts the text at the end of the cells, as for numbers.
    pub fn at_end(mut self) -> Self {
        self.at_end = true;
        self
    }

    /// Lets a click on the title sort by this column.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Sorts the largest to the top with the first click, as is usual for numbers of which the
    /// largest matter. The second click turns it around.
    pub fn largest_first(mut self) -> Self {
        self.sortable = true;
        self.largest_first = true;
        self
    }

    /// Lets the user write into the cells, in a grid with
    /// [`DataGrid::by_cell`](crate::DataGrid::by_cell).
    pub fn editable(mut self) -> Self {
        self.editable = true;
        self
    }

    /// Shows a field below the title that hides rows, in a grid with
    /// [`DataGrid::filters`](crate::DataGrid::filters).
    pub fn filterable(mut self) -> Self {
        self.filterable = true;
        self
    }
}

/// The columns that stay at the left when a table is scrolled sideways.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Slide {
    pub(super) count: usize,
    /// Where they end.
    pub(super) end: f32,
}

impl Slide {
    /// Where the title of a column is in a strip whose content is scrolled by `shown`.
    pub(super) fn title(self, strip: Rect, places: &Places, column: usize, shown: f32) -> Rect {
        let (from, to) = places.span(column);
        // Pulled beyond the start, they come along.
        let shown = if column < self.count { shown.min(0.0) } else { shown };
        rect(strip.min.x + from - shown, strip.min.y, to - from, strip.height())
    }

    /// The part of an area in which a column can be seen.
    pub(super) fn room(self, area: Rect, column: usize) -> Rect {
        let from = if column < self.count { area.min.x } else { area.min.x + self.end };
        Rect::from_min_max(vec2(from.min(area.max.x), area.min.y), area.max)
    }
}

/// Where the columns begin and end, from the start of the content.
pub(super) struct Places(Vec<f32>);

impl Places {
    pub(super) fn new(columns: &[Column], widths: &[Option<f32>], room: f32) -> Self {
        let width = |(i, c): (usize, &Column)| widths.get(i).copied().flatten().unwrap_or(c.width);
        let mut widths: Vec<f32> = columns.iter().enumerate().map(width).collect();
        let left = (room - widths.iter().sum::<f32>()).max(0.0);
        let fills = columns.iter().filter(|c| c.fills).count();
        for (w, _) in widths.iter_mut().zip(columns).filter(|(_, c)| c.fills) {
            *w += left / fills as f32;
        }
        if let Some(last) = widths.last_mut().filter(|_| fills == 0) {
            *last += left;
        }
        let mut end = 0.0;
        let ends = widths.into_iter().map(|w| {
            end += w;
            end
        });
        Self(std::iter::once(0.0).chain(ends).collect())
    }

    pub(super) fn width(&self) -> f32 {
        self.0.last().copied().unwrap_or(0.0)
    }

    pub(super) fn span(&self, column: usize) -> (f32, f32) {
        (self.0[column], self.0[column + 1])
    }

    /// The column at a distance from the start.
    pub(super) fn at(&self, x: f32) -> usize {
        let last = self.0.len().saturating_sub(2);
        self.0.iter().skip(1).take_while(|end| x >= **end).count().min(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_space_that_is_left() {
        let columns = [Column::new("a").width(100.0), Column::new("b").width(50.0).fill()];
        assert_eq!(Places::new(&columns, &[], 400.0).0, [0.0, 100.0, 400.0]);
        assert_eq!(Places::new(&columns, &[], 90.0).0, [0.0, 100.0, 150.0], "it scrolls then");
        assert_eq!(Places::new(&columns, &[Some(200.0)], 400.0).0, [0.0, 200.0, 400.0]);
        assert_eq!(Places::new(&columns[..1], &[], 400.0).0, [0.0, 400.0]);
        assert_eq!(Places::new(&[], &[], 400.0).width(), 0.0);
    }

    #[test]
    fn every_place_belongs_to_one_column() {
        let places = Places(vec![0.0, 10.0, 30.0]);
        assert_eq!([0.0, 9.9, 10.0, 29.9].map(|x| places.at(x)), [0, 0, 1, 1]);
        assert_eq!([f32::INFINITY, 30.0].map(|x| places.at(x)), [1, 1]);
    }
}
