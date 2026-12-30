//! Sums of a list, by two of its names.

use std::collections::HashMap;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Id, Rect, Response, Sense, TextStyle, Ui, Widget, rect, vec2};

use crate::numbers::{digits, with_commas};
use crate::scroll::Scroll;
use crate::util::{Text, medium, one_line, semibold};

/// A table that adds up a long list by two names, such as sales by product and month. Rows and columns come
/// from the list, in the order in which they are there first.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Pivot;
///
/// fn sales(ui: &mut Ui, sold: &[(&str, &str, f64)]) {
///     // Such as ("Rice", "June", 120.0).
///     ui.add(Pivot::new("Sales", sold).decimals(2).shaded());
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Pivot<'a, S> {
    name: Text<'a>,
    entries: &'a [(S, S, f64)],
    decimals: usize,
    average: bool,
    totals: bool,
    shaded: bool,
}

/// A sum, and how many it is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sum(f64, u32);

impl Sum {
    fn add(&mut self, v: f64) {
        (self.0, self.1) = (self.0 + v, self.1 + 1);
    }

    fn value(self, average: bool) -> Option<f64> {
        let by = if average { f64::from(self.1) } else { 1.0 };
        (self.1 > 0).then_some(self.0 / by)
    }
}

/// The list, added up.
#[derive(Debug, Default)]
struct Sums<'a> {
    rows: Vec<&'a str>,
    columns: Vec<&'a str>,
    cells: HashMap<(usize, usize), Sum>,
    by_row: Vec<Sum>,
    by_column: Vec<Sum>,
    all: Sum,
}

impl<'a> Sums<'a> {
    /// What is in a cell. Behind the last row and the last column are the totals.
    fn at(&self, row: usize, column: usize) -> Option<Sum> {
        match (row < self.rows.len(), column < self.columns.len()) {
            (true, true) => self.cells.get(&(row, column)).copied(),
            (true, false) => Some(self.by_row[row]),
            (false, true) => Some(self.by_column[column]),
            (false, false) => Some(self.all),
        }
    }

    /// The smallest and the largest number in a cell.
    fn ends(&self, average: bool) -> (f64, f64) {
        let all = self.cells.values().filter_map(|s| s.value(average));
        all.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
    }

    fn of<S: AsRef<str>>(entries: &'a [(S, S, f64)]) -> Self {
        let mut out = Self::default();
        let mut places: [HashMap<&str, usize>; 2] = Default::default();
        let mut place = |side: usize, names: &mut Vec<&'a str>, name: &'a str| {
            *places[side].entry(name).or_insert_with(|| {
                names.push(name);
                names.len() - 1
            })
        };
        for (row, column, v) in entries.iter().filter(|e| e.2.is_finite()) {
            let at = (
                place(0, &mut out.rows, row.as_ref()),
                place(1, &mut out.columns, column.as_ref()),
            );
            out.by_row.resize(out.rows.len(), Sum::default());
            out.by_column.resize(out.columns.len(), Sum::default());
            out.cells.entry(at).or_default().add(*v);
            out.by_row[at.0].add(*v);
            out.by_column[at.1].add(*v);
            out.all.add(*v);
        }
        out
    }
}

impl<'a, S: AsRef<str>> Pivot<'a, S> {
    /// Each entry has the name of its row, the name of its column, and a number.
    pub fn new(name: impl Into<Text<'a>>, entries: &'a [(S, S, f64)]) -> Self {
        let name = name.into();
        Self { name, entries, decimals: 0, average: false, totals: true, shaded: false }
    }

    /// Digits behind the point.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Shows averages instead of sums.
    pub fn average(mut self) -> Self {
        self.average = true;
        self
    }

    /// Leaves out the last row and the last column with the sums of the others.
    pub fn without_totals(mut self) -> Self {
        self.totals = false;
        self
    }

    /// Gives large numbers a stronger color behind them.
    pub fn shaded(mut self) -> Self {
        self.shaded = true;
        self
    }
}

impl<S> Pivot<'_, S> {
    fn say(&self, s: Sum) -> Option<String> {
        s.value(self.average).map(|v| with_commas(&digits(v, self.decimals)))
    }

    /// The least width of a column, in which all totals have room.
    fn column_width(&self, ui: &mut Ui, sums: &Sums, style: &TextStyle) -> f32 {
        let mut wide = 56f32;
        for s in sums.by_column.iter().chain(&sums.by_row).chain([&sums.all]) {
            if let Some(text) = self.say(*s) {
                wide = wide.max(ui.layout_text(&text, style, None).size.x + 20.0);
            }
        }
        for name in &sums.columns {
            wide = wide.max((ui.layout_text(name, style, None).size.x + 20.0).min(140.0));
        }
        wide
    }

    /// All numbers of a row in words. The last row has the totals.
    fn row_in_words(&self, sums: &Sums, row: usize, total: &str) -> String {
        let columns = sums.columns.iter().enumerate();
        let said =
            columns.filter_map(|(c, name)| Some(format!("{name} {}", self.say(sums.at(row, c)?)?)));
        let all = sums.at(row, sums.columns.len()).filter(|_| self.totals);
        let all = all.and_then(|s| self.say(s)).map(|s| format!("{total} {s}"));
        said.chain(all).collect::<Vec<_>>().join(", ")
    }
}

/// Draws what is in a cell, at its right side.
fn draw_number(ui: &mut Ui, cell: Rect, text: &str, style: &TextStyle, color: Color) {
    let text = one_line(ui, text, style, cell.width() - 12.0);
    let at = vec2(cell.max.x - 10.0 - text.size.x, cell.center().y - 0.5 * text.size.y);
    ui.painter().text(at, &text, color);
}

impl<S: AsRef<str>> Pivot<'_, S> {
    /// The name of a row at its left, which also says all its numbers.
    fn show_name(&self, ui: &mut Ui, id: Id, place: Rect, sums: &Sums, row: usize) {
        let total = ui.ctx.theme.words.total;
        let name = sums.rows.get(row).copied().unwrap_or(total);
        let text = one_line(ui, name, &semibold(13.0), place.width() - 14.0);
        let at = vec2(place.min.x + 4.0, place.center().y - 0.5 * text.size.y);
        let ink = ui.surface.text();
        ui.painter().text(at, &text, ink);
        ui.describe(|| {
            let said = self.row_in_words(sums, row, total);
            AccessNode::new(id, Role::ListItem, place, name).value(said)
        });
    }
}

impl<S: AsRef<str>> Widget for Pivot<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("pivot", &*self.name));
        let sums = Sums::of(self.entries);
        let (rows, columns) = (sums.rows.len(), sums.columns.len());
        let more = usize::from(self.totals);
        let line = ui.ctx.theme.dense(34.0);
        let size = vec2(ui.available_width().max(1.0), line * (rows + 1 + more) as f32);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let words = ui.ctx.theme.words;
        ui.describe(|| {
            let all = self.say(sums.all).unwrap_or_else(|| words.nothing_here.into());
            AccessNode::new(id, Role::Group, r.rect, &*self.name).value(all)
        });
        // The names stay while the numbers beside them move.
        let (bold, plain) = (semibold(13.0), medium(13.0));
        let mut names = 0f32;
        for name in &sums.rows {
            names = names.max(ui.layout_text(name, &bold, None).size.x);
        }
        let names = (names + 20.0).clamp(60.0, (0.4 * size.x).max(60.0));
        let cells = columns + more;
        let least = self.column_width(ui, &sums, &bold);
        let wide = least.max((size.x - names) / cells.max(1) as f32);
        let top = r.rect.min;
        let (ink, quiet) = (ui.surface.text(), ui.surface.secondary());
        for row in 0..rows + more {
            let place = rect(top.x, top.y + line * (row + 1) as f32, names, line);
            self.show_name(ui, id.with(row), place, &sums, row);
        }
        let (least, most) = sums.ends(self.average);
        let accent = ui.ctx.theme.accent;
        let area = Rect::from_min_max(vec2(top.x + names, top.y), r.rect.max);
        ui.at(id.with("cells"), area, |ui| {
            let scroll = Scroll::horizontal().id(id).height(area.height());
            scroll.show(ui, |ui| {
                let all = ui.allocate(vec2(wide * cells as f32, area.height()));
                let seen = ui.clip();
                for column in 0..cells {
                    let x = all.min.x + wide * column as f32;
                    if x + wide < seen.min.x || x > seen.max.x {
                        continue;
                    }
                    let cell = |row: usize| rect(x, all.min.y + line * row as f32, wide, line);
                    let head = sums.columns.get(column).copied().unwrap_or(words.total);
                    draw_number(ui, cell(0), head, &plain, quiet);
                    for row in 0..rows + more {
                        let sum = sums.at(row, column);
                        let Some(text) = sum.and_then(|s| self.say(s)) else { continue };
                        let inside = row < rows && column < columns;
                        if self.shaded && inside && most > least {
                            let v = sum.and_then(|s| s.value(self.average)).unwrap_or(least);
                            let part = ((v - least) / (most - least)) as f32;
                            let corners = ui.ctx.theme.corners(6.0, vec2(wide, line));
                            let color = accent.fade(0.05 + 0.3 * part);
                            ui.painter().fill(cell(row + 1).shrink(1.0), corners, color);
                        }
                        let style = if inside { &plain } else { &bold };
                        draw_number(ui, cell(row + 1), &text, style, ink);
                    }
                }
            });
        });
        let ppp = ui.ctx.pixels_per_point();
        let rule = ui.surface.separator();
        let last = (self.totals && rows > 0).then_some(rows + 1);
        for y in [1].into_iter().chain(last) {
            let y = top.y + line * y as f32;
            ui.painter().fill(rect(top.x, y, size.x, 1.0).snap(ppp), 0.0, rule);
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::{Sum, Sums};

    #[test]
    fn everything_is_counted_once() {
        let list = [("a", "x", 1.0), ("b", "y", 2.0), ("a", "x", 3.0), ("b", "x", f64::NAN)];
        let s = Sums::of(&list);
        assert_eq!((s.rows.as_slice(), s.columns.as_slice()), (&["a", "b"][..], &["x", "y"][..]));
        assert_eq!(s.cells.get(&(0, 0)), Some(&Sum(4.0, 2)));
        assert_eq!((s.cells.get(&(1, 0)), s.all), (None, Sum(6.0, 3)));
        assert_eq!((s.by_row[1], s.by_column[0]), (Sum(2.0, 1), Sum(4.0, 2)));
        assert_eq!(Sum(4.0, 2).value(true), Some(2.0));
        assert_eq!(Sum::default().value(false), None);
    }
}
