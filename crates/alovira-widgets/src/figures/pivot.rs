//! Sums of a list, by two of its names.

use std::collections::HashMap;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Id, Rect, Response, Sense, TextStyle, Ui, Widget, rect, vec2};

use crate::numbers::{digits, with_commas};
use crate::scroll::Scroll;
use crate::util::{Text, medium, one_line, semibold, widest};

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

/// Where the entries of the list belong. It stays from frame to frame, because finding out takes longer
/// than looking whether it is still true.
#[derive(Clone, Debug, Default)]
struct Places {
    rows: Vec<String>,
    columns: Vec<String>,
    /// The row and the column of each cell that has numbers. Like the names, in the order of the list.
    cells: Vec<(usize, usize)>,
    /// The cell of each entry, and its number.
    of: Vec<(u32, f64)>,
    sums: Sums,
}

impl Places {
    /// The cell of what is not a number.
    const NOWHERE: u32 = u32::MAX;

    fn is_at<S: AsRef<str>>(&self, cell: u32, (row, column, v): &(S, S, f64)) -> bool {
        if cell == Self::NOWHERE || !v.is_finite() {
            return cell == Self::NOWHERE && !v.is_finite();
        }
        let (r, c) = self.cells[cell as usize];
        self.rows[r] == row.as_ref() && self.columns[c] == column.as_ref()
    }

    /// Finds the places of a list, which is often the same as before or has some more at its end, and adds
    /// it up.
    fn update<S: AsRef<str>>(&mut self, entries: &[(S, S, f64)]) {
        let (mut known, mut same) = (0, true);
        while let Some((entry, (cell, v))) = entries.get(known).zip(self.of.get(known).copied())
            && self.is_at(cell, entry)
        {
            if v.to_bits() != entry.2.to_bits() {
                (self.of[known].1, same) = (entry.2, false);
            }
            known += 1;
        }
        if known < self.of.len() {
            self.keep(known);
            same = false;
        }
        if known < entries.len() {
            self.add(&entries[known..]);
            same = false;
        }
        if !same {
            self.sums = self.add_up();
        }
    }

    /// Finds the places of more entries.
    fn add<S: AsRef<str>>(&mut self, entries: &[(S, S, f64)]) {
        let index = |names: &[String]| -> HashMap<String, usize> {
            names.iter().cloned().zip(0..).collect()
        };
        let (mut rows, mut columns) = (index(&self.rows), index(&self.columns));
        let mut cells: HashMap<_, _> = self.cells.iter().copied().zip(0..).collect();
        for (row, column, v) in entries {
            if !v.is_finite() {
                self.of.push((Self::NOWHERE, *v));
                continue;
            }
            let at = (
                place(&mut rows, &mut self.rows, row.as_ref()),
                place(&mut columns, &mut self.columns, column.as_ref()),
            );
            let cell = *cells.entry(at).or_insert_with(|| {
                self.cells.push(at);
                self.cells.len() as u32 - 1
            });
            self.of.push((cell, *v));
        }
    }

    fn add_up(&self) -> Sums {
        let mut cells = vec![Sum::default(); self.cells.len()];
        let mut by_row = vec![Sum::default(); self.rows.len()];
        let mut by_column = vec![Sum::default(); self.columns.len()];
        let mut all = Sum::default();
        for (cell, v) in self.of.iter().filter(|c| c.0 != Self::NOWHERE) {
            let (row, column) = self.cells[*cell as usize];
            for sum in [&mut cells[*cell as usize], &mut by_row[row], &mut by_column[column]] {
                sum.add(*v);
            }
            all.add(*v);
        }
        Sums { cells: self.cells.iter().copied().zip(cells).collect(), by_row, by_column, all }
    }

    /// Forgets all but the first entries, with the names that only the others had.
    fn keep(&mut self, count: usize) {
        self.of.truncate(count);
        let last = self.of.iter().map(|c| c.0).filter(|c| *c != Self::NOWHERE).max();
        self.cells.truncate(last.map_or(0, |c| c as usize + 1));
        self.rows.truncate(self.cells.iter().map(|c| c.0 + 1).max().unwrap_or(0));
        self.columns.truncate(self.cells.iter().map(|c| c.1 + 1).max().unwrap_or(0));
    }
}

/// The place of a name, which is a new one if nothing had it before.
fn place(known: &mut HashMap<String, usize>, names: &mut Vec<String>, name: &str) -> usize {
    known.get(name).copied().unwrap_or_else(|| {
        names.push(name.to_owned());
        known.insert(name.to_owned(), names.len() - 1);
        names.len() - 1
    })
}

/// The list, added up.
#[derive(Clone, Debug, Default, PartialEq)]
struct Sums {
    cells: HashMap<(usize, usize), Sum>,
    by_row: Vec<Sum>,
    by_column: Vec<Sum>,
    all: Sum,
}

impl Sums {
    /// What is in a cell. Behind the last row and the last column are the totals.
    fn at(&self, row: usize, column: usize) -> Option<Sum> {
        match (row < self.by_row.len(), column < self.by_column.len()) {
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
        s.value(self.average).map(|v| self.write(v))
    }

    fn write(&self, v: f64) -> String {
        with_commas(&digits(v, self.decimals))
    }

    /// The least width of a column, in which all totals have room.
    fn column_width(&self, ui: &mut Ui, list: &Places, style: &TextStyle) -> f32 {
        const MOST: usize = 64;
        let mut wide = 56f32;
        let sums = &list.sums;
        let totals = sums.by_column.iter().chain(&sums.by_row).chain([&sums.all]);
        let mut totals: Vec<f64> = totals.filter_map(|s| s.value(self.average)).collect();
        // Of very many, only the smallest and the largest can be the widest.
        if totals.len() > 2 * MOST {
            totals.select_nth_unstable_by(MOST, f64::total_cmp);
            totals[MOST..].select_nth_unstable_by(MOST, |a, b| b.total_cmp(a));
            totals.truncate(2 * MOST);
        }
        for v in totals {
            let text = ui.layout_text(&self.write(v), style, None);
            wide = wide.max(text.size.x + 20.0);
        }
        let names = widest(ui, list.columns.iter().map(String::as_str), style);
        wide.max((names + 20.0).min(140.0))
    }

    /// All numbers of a row in words. The last row has the totals.
    fn row_in_words(&self, list: &Places, row: usize, total: &str) -> String {
        let (sums, columns) = (&list.sums, list.columns.iter().enumerate());
        let said =
            columns.filter_map(|(c, name)| Some(format!("{name} {}", self.say(sums.at(row, c)?)?)));
        let all = sums.at(row, list.columns.len()).filter(|_| self.totals);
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
    fn show_name(&self, ui: &mut Ui, id: Id, place: Rect, list: &Places, row: usize) {
        let total = ui.ctx.theme.words.total;
        let name = list.rows.get(row).map_or(total, String::as_str);
        if ui.clip().intersects(place) {
            let text = one_line(ui, name, &semibold(13.0), place.width() - 14.0);
            let at = vec2(place.min.x + 4.0, place.center().y - 0.5 * text.size.y);
            let ink = ui.surface.text();
            ui.painter().text(at, &text, ink);
        }
        ui.describe(|| {
            let said = self.row_in_words(list, row, total);
            AccessNode::new(id, Role::ListItem, place, name).value(said)
        });
    }
}

impl<S: AsRef<str>> Widget for Pivot<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("pivot", &*self.name));
        let mut list: Places = ui.ctx.take(id).unwrap_or_default();
        list.update(self.entries);
        let sums = &list.sums;
        let (rows, columns) = (list.rows.len(), list.columns.len());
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
        let names = widest(ui, list.rows.iter().map(String::as_str), &bold);
        let names = (names + 20.0).clamp(60.0, (0.4 * size.x).max(60.0));
        let cells = columns + more;
        let least = self.column_width(ui, &list, &bold);
        let wide = least.max((size.x - names) / cells.max(1) as f32);
        let top = r.rect.min;
        let (ink, quiet) = (ui.surface.text(), ui.surface.secondary());
        for row in 0..rows + more {
            let place = rect(top.x, top.y + line * (row + 1) as f32, names, line);
            self.show_name(ui, id.with(row), place, &list, row);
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
                    let head = list.columns.get(column).map_or(words.total, String::as_str);
                    draw_number(ui, cell(0), head, &plain, quiet);
                    for row in (0..rows + more).filter(|r| seen.intersects(cell(r + 1))) {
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
        ui.ctx.set(id, list);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::{Places, Sum};

    #[test]
    fn everything_is_counted_once() {
        let list = [("a", "x", 1.0), ("b", "y", 2.0), ("a", "x", 3.0), ("b", "x", f64::NAN)];
        let mut places = Places::default();
        places.update(&list);
        let s = &places.sums;
        assert_eq!(
            (&*places.rows, &*places.columns),
            (&["a", "b"].map(String::from)[..], &["x", "y"].map(String::from)[..])
        );
        assert_eq!(s.cells.get(&(0, 0)), Some(&Sum(4.0, 2)));
        assert_eq!((s.cells.get(&(1, 0)), s.all), (None, Sum(6.0, 3)));
        assert_eq!((s.by_row[1], s.by_column[0]), (Sum(2.0, 1), Sum(4.0, 2)));
        assert_eq!(Sum(4.0, 2).value(true), Some(2.0));
        assert_eq!(Sum::default().value(false), None);
    }

    /// What was known of the list before never shows in what is known of it now.
    #[test]
    fn a_list_that_changes_is_added_up_like_a_new_one() {
        let mut seed = 7u32;
        let mut any = |below: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize % below
        };
        let mut list: Vec<(String, String, f64)> = Vec::new();
        let mut places = Places::default();
        for _ in 0..3000 {
            let v = if any(6) == 0 { f64::NAN } else { any(100) as f64 };
            let entry = (format!("r{}", any(5)), format!("c{}", any(4)), v);
            let at = any(list.len().max(1));
            match any(7) {
                _ if list.is_empty() => list.push(entry),
                0 | 1 => list.push(entry),
                2 => list.insert(at, entry),
                3 => list[at] = entry,
                4 => list[at].2 = v,
                5 => _ = list.remove(at),
                _ => list.truncate(list.len() - any(3).min(list.len())),
            }
            places.update(&list);
            let mut new = Places::default();
            new.update(&list);
            assert_eq!((&places.rows, &places.columns), (&new.rows, &new.columns));
            assert_eq!(places.sums, new.sums);
        }
    }
}
