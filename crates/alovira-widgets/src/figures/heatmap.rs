//! Values as the strength of a color.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::numbers::digits;
use crate::tooltip::tooltip;
use crate::util::{Text, medium, one_line, widest, with};

/// A table of values as squares, which are the more colorful the higher the value is. The value
/// itself appears below the pointer.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Heatmap;
///
/// fn rain(ui: &mut Ui, rain: &[f32; 24]) {
///     let map = Heatmap::new("Rain", rain, 12).rows(&["Last year", "This year"]);
///     ui.add(map.columns(&["Jan", "", "", "Apr", "", "", "Jul", "", "", "Oct"]).unit(" mm"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Heatmap<'a> {
    name: Text<'a>,
    values: &'a [f32],
    columns: usize,
    row_names: &'a [&'a str],
    column_names: &'a [&'a str],
    unit: Text<'a>,
    decimals: usize,
    tint: Option<Color>,
    cell: f32,
}

/// Where the squares of a map are.
struct Squares {
    corner: Vec2,
    side: f32,
    columns: usize,
    count: usize,
}

impl Squares {
    const GAP: f32 = 3.0;

    fn pitch(&self) -> f32 {
        self.side + Self::GAP
    }

    fn place(&self, i: usize) -> Rect {
        let cell = vec2((i % self.columns) as f32, (i / self.columns) as f32);
        Rect::from_min_size(self.corner + cell * self.pitch(), Vec2::splat(self.side))
    }

    /// The square that a point is on, or in the gap behind.
    fn at(&self, p: Vec2) -> Option<usize> {
        let cell = (p - self.corner) / self.pitch();
        if cell.x < 0.0 || cell.y < 0.0 || cell.x >= self.columns as f32 {
            return None;
        }
        let i = (cell.y as usize).checked_mul(self.columns)?.checked_add(cell.x as usize)?;
        (i < self.count).then_some(i)
    }

    /// The squares of all rows that a part of the window shows.
    fn within(&self, seen: Rect) -> std::ops::Range<usize> {
        let row = |y: f32| ((y - self.corner.y) / self.pitch()).max(0.0) as usize;
        let from = row(seen.min.y).saturating_mul(self.columns).min(self.count);
        let end = row(seen.max.y).saturating_add(1).saturating_mul(self.columns);
        from..end.clamp(from, self.count)
    }
}

impl<'a> Heatmap<'a> {
    /// The values one row after the other, of which each has so many `columns`. A value that is no
    /// number is an empty square. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, values: &'a [f32], columns: usize) -> Self {
        Self {
            name: name.into(),
            values,
            columns: columns.max(1),
            row_names: &[],
            column_names: &[],
            unit: "".into(),
            decimals: 0,
            tint: None,
            cell: 22.0,
        }
    }

    /// Names of the rows, at the left.
    pub fn rows(mut self, names: &'a [&'a str]) -> Self {
        self.row_names = names;
        self
    }

    /// Names of the columns, at the top. A name may be longer than its square when the next ones
    /// are empty.
    pub fn columns(mut self, names: &'a [&'a str]) -> Self {
        self.column_names = names;
        self
    }

    /// Text behind each value, such as `" mm"`.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// How many digits a value has after the point.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Color of the highest value, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Side of a square in points, as far as there is room for that.
    pub fn cell(mut self, side: f32) -> Self {
        self.cell = side.clamp(3.0, 200.0);
        self
    }

    /// The lowest and the highest value.
    fn ends(&self) -> Option<(f32, f32)> {
        self.values.iter().filter(|v| v.is_finite()).fold(None, |ends, v| {
            let (low, high) = ends.unwrap_or((*v, *v));
            Some((v.min(low), v.max(high)))
        })
    }

    fn write(&self, value: f32) -> String {
        format!("{}{}", digits(value.into(), self.decimals), self.unit)
    }

    /// What is said about a square.
    fn about(&self, i: usize) -> Option<String> {
        let value = self.values.get(i).filter(|v| v.is_finite())?;
        let names = [self.row_names.get(i / self.columns), self.column_names.get(i % self.columns)];
        let names: Vec<&str> =
            names.into_iter().flatten().copied().filter(|n| !n.is_empty()).collect();
        let value = self.write(*value);
        Some(if names.is_empty() { value } else { format!("{}: {value}", names.join(", ")) })
    }

    /// Draws the names of columns and rows. One that would touch the one before it is left out.
    fn draw_names(&self, ui: &mut Ui, area: Rect, squares: &Squares) {
        let (style, ink) = (medium(11.0), ui.surface.secondary());
        let mut free = f32::MIN;
        for (i, name) in self.column_names.iter().enumerate().take(self.columns) {
            let left = squares.corner.x + squares.pitch() * i as f32;
            if name.is_empty() || left < free {
                continue;
            }
            let label = ui.layout_text(name, &style, None);
            // A short one stands in the middle of its column.
            let x = left + (0.5 * (squares.side - label.size.x)).max(0.0);
            let end = x + label.size.x;
            if end > area.max.x {
                break;
            }
            ui.painter().text(vec2(x, area.min.y), &label, ink);
            free = end + 4.0;
        }
        let rows = squares.count.div_ceil(self.columns);
        let room = squares.corner.x - area.min.x - 8.0;
        if self.row_names.is_empty() {
            return;
        }
        // All names are as high as each other.
        let height = ui.layout_text("x", &style, None).size.y;
        let every = ((height - 2.0) / squares.pitch()).ceil().max(1.0) as usize;
        let seen = ui.clip();
        for (i, name) in self.row_names.iter().enumerate().take(rows).step_by(every) {
            let y = squares.place(i * self.columns).center().y - 0.5 * height;
            if y > seen.max.y {
                break;
            }
            if y + height >= seen.min.y {
                let label = one_line(ui, name, &style, room);
                ui.painter().text(vec2(area.min.x, y), &label, ink);
            }
        }
    }

    fn draw_squares(&self, ui: &mut Ui, squares: &Squares, corners: Corners, ends: (f32, f32)) {
        let (fill, tint) = (ui.surface.fill(), self.tint.unwrap_or(ui.ctx.theme.accent));
        let seen = ui.clip();
        // The way from the lowest to the highest number that there is does not fit into `f32`.
        let (low, high) = (0.5 * ends.0, 0.5 * ends.1);
        let mut painter = ui.painter();
        for i in squares.within(seen) {
            let (place, v) = (squares.place(i), self.values[i]);
            if !place.intersects(seen) {
                continue;
            }
            let color = if !v.is_finite() {
                fill.fade(0.4)
            } else if high > low {
                fill.lerp(tint, (0.5 * v - low) / (high - low))
            } else {
                // All are the same, and only nothing has no color.
                fill.lerp(tint, if v == 0.0 { 0.0 } else { 1.0 })
            };
            painter.fill(place, corners, color);
        }
    }
}

impl Widget for Heatmap<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const NAMES: f32 = 18.0;
        let id = ui.name(("heatmap", &*self.name));
        let width = ui.available_width();
        let widest = widest(ui, self.row_names.iter().copied(), &medium(11.0));
        let left = if widest > 0.0 { widest.min(0.35 * width) + 8.0 } else { 0.0 };
        let top = if self.column_names.is_empty() { 0.0 } else { NAMES };
        let columns = self.columns as f32;
        let fitting = (width - left + Squares::GAP) / columns - Squares::GAP;
        let side = self.cell.min(fitting).max(1.0);
        let rows = self.values.len().div_ceil(self.columns) as f32;
        let cells = vec2(columns, rows) * (side + Squares::GAP) - Vec2::splat(Squares::GAP);
        let size = vec2(left, top) + cells.max(Vec2::ZERO);
        let r = ui.allocate_response(id, size, Sense::Hover);

        let corner = r.rect.min + vec2(left, top);
        let squares = Squares { corner, side, columns: self.columns, count: self.values.len() };
        let corners = ui.ctx.theme.corners((0.22 * side).min(6.0), Vec2::splat(side));
        let ends = self.ends();
        self.draw_names(ui, r.rect, &squares);
        self.draw_squares(ui, &squares, corners, ends.unwrap_or_default());
        ui.describe(|| {
            let said = ends.map(|(low, high)| {
                format!("{} – {}", digits(low.into(), self.decimals), self.write(high))
            });
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.unwrap_or_default())
        });
        let under = r.pointer.filter(|_| r.hovered).and_then(|p| squares.at(p));
        if let Some(i) = under
            && let Some(about) = self.about(i)
        {
            let (place, ink) = (squares.place(i), ui.surface.text());
            ui.painter().stroke(place, corners, 1.5, ink);
            tooltip(
                ui,
                &with(r, |r| {
                    r.id = id.with(i);
                    r.rect = place;
                }),
                &about,
            );
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::rect;

    #[test]
    fn squares_are_found_and_only_those_in_sight_are_drawn() {
        let s = Squares { corner: vec2(5.0, 50.0), side: 7.0, columns: 4, count: 4002 };
        for i in [0, 3, 4, 4001] {
            assert_eq!(s.at(s.place(i).center()), Some(i));
        }
        let past = [s.place(4002).center(), vec2(4.0, 55.0), vec2(46.0, 55.0), vec2(9.0, 49.0)];
        assert_eq!(past.map(|p| s.at(p)), [None; 4]);
        // Ten points a row.
        assert_eq!(s.within(rect(0.0, 100.0, 90.0, 25.0)), 20..32);
        assert_eq!(s.within(Rect::EVERYTHING), 0..4002);
        assert!(s.within(rect(0.0, 9e6, 90.0, 25.0)).is_empty());
        assert_eq!(s.within(rect(0.0, -90.0, 90.0, 25.0)), 0..4, "the first row is never left out");
    }
}
