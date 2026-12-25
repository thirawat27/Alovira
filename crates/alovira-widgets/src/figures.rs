//! Numbers to see at a glance.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Icon, Motion, Outline, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::chart::{Chart, usual_color};
use crate::navigate::flow;
use crate::numbers::digits;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, medium, one_line, readable, semibold, with};

/// One important number: what it is called, how it changed, and how it got there.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::Stat;
///
/// fn server(ui: &mut Ui, load: &[f32]) {
///     ui.add(Stat::new("Load", "42%").icon(Icon::Bolt).change(3.5).less_is_better().values(load));
///     ui.add(Stat::new("Visitors", "1,284").change(12.0).note("since Monday"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Stat<'a> {
    name: Text<'a>,
    value: Text<'a>,
    note: Text<'a>,
    icon: Option<Icon>,
    change: Option<f32>,
    less_is_better: bool,
    values: &'a [f32],
    tint: Option<Color>,
}

/// How a change reads: its text, and whether it goes up and is good. The latter is not there for
/// one that is too small to be seen.
#[derive(Debug, PartialEq)]
struct Change {
    text: String,
    way: Option<(bool, bool)>,
}

impl<'a> Stat<'a> {
    const GAP: f32 = 4.0;
    /// Height of the line with the change and the note.
    const NEWS: f32 = 20.0;
    /// Height of the picture of its values.
    const PICTURE: f32 = 44.0;

    /// A name, and the number as people should read it.
    pub fn new(name: impl Into<Text<'a>>, value: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            note: "".into(),
            icon: None,
            change: None,
            less_is_better: false,
            values: &[],
            tint: None,
        }
    }

    /// Shows an icon beside the name.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// By how many percent it changed. It got less when this is below zero.
    pub fn change(mut self, percent: f32) -> Self {
        self.change = percent.is_finite().then_some(percent);
        self
    }

    /// Small words beside the change, such as what it is compared with.
    pub fn note(mut self, note: impl Into<Text<'a>>) -> Self {
        self.note = note.into();
        self
    }

    /// Shows a loss as something good, such as for costs.
    pub fn less_is_better(mut self) -> Self {
        self.less_is_better = true;
        self
    }

    /// Draws a small line of the values up to now.
    pub fn values(mut self, values: &'a [f32]) -> Self {
        self.values = values;
        self
    }

    /// Color of the icon and the line, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    fn changed(&self) -> Option<Change> {
        let tenths = (f64::from(self.change?) * 10.0).round();
        let number = digits(tenths / 10.0, usize::from(tenths % 10.0 != 0.0));
        let sign = if tenths > 0.0 { "+" } else { "" };
        let up = tenths > 0.0;
        let way = (tenths != 0.0).then_some((up, up != self.less_is_better));
        Some(Change { text: format!("{sign}{number}%"), way })
    }

    /// Draws the change on a plate, and the note behind it.
    fn draw_news(&self, ui: &mut Ui, line: Rect, change: Option<&Change>) {
        const PADDING: f32 = 7.0;
        const ARROW: f32 = 14.0;
        let (mut x, y) = (line.min.x, line.center().y);
        if let Some(Change { text, way }) = change {
            let label = ui.layout_text(text, &semibold(11.5), None);
            let (theme, s) = (&ui.ctx.theme, ui.surface);
            let (fill, ink) = way.map_or((s.fill(), s.secondary()), |(_, good)| {
                let tint = if good { theme.success } else { theme.danger };
                (tint.alpha(0.18), readable(ui, tint))
            });
            let arrow = if way.is_some() { ARROW } else { 0.0 };
            let width = label.size.x + arrow + 2.0 * PADDING;
            let plate = rect(x, line.min.y, width, line.height());
            let mut painter = ui.painter();
            painter.fill(plate, Corners::Capsule, fill);
            if let Some((up, _)) = way {
                let icon = if *up { Icon::ArrowUp } else { Icon::ArrowDown };
                painter.icon(vec2(x + 12.0, y), 11.0, icon, ink);
            }
            let at = vec2(x + PADDING + arrow, y - 0.5 * label.size.y);
            painter.text(at, &label, ink);
            x = plate.max.x + 8.0;
        }
        if !self.note.is_empty() {
            let style = ui.ctx.theme.caption();
            let note = one_line(ui, &self.note, &style, line.max.x - x);
            let ink = ui.surface.secondary();
            ui.painter().text(vec2(x, y - 0.5 * note.size.y), &note, ink);
        }
    }
}

impl Widget for Stat<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const ICON: f32 = 22.0;
        /// Among others in a row, which would leave them no room.
        const IN_ROW: f32 = 180.0;
        let id = ui.name(("stat", &*self.name));
        let room = ui.available_width();
        let width = if ui.is_horizontal() { room.min(IN_ROW) } else { room };
        let inset = if self.icon.is_some() { ICON } else { 0.0 };
        let name = one_line(ui, &self.name, &medium(13.0), width - inset);
        let value = one_line(ui, &self.value, &semibold(27.0), width);
        let change = self.changed();
        let news = change.is_some() || !self.note.is_empty();

        let below_name = name.size.y + Self::GAP;
        let below_value = below_name + value.size.y;
        let mut height = below_value;
        if news {
            height += Self::GAP + Self::NEWS;
        }
        let top = height + 2.0 * Self::GAP;
        if !self.values.is_empty() {
            height = top + Self::PICTURE;
        }
        let r = ui.allocate_response(id, vec2(width, height), Sense::Hover);

        let (s, tint) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.accent));
        let corner = r.rect.min;
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.icon(corner + vec2(8.0, 0.5 * name.size.y), 16.0, icon, tint);
        }
        painter.text(corner + vec2(inset, 0.0), &name, s.secondary());
        painter.text(corner + vec2(0.0, below_name), &value, s.text());
        if news {
            let y = corner.y + below_value + Self::GAP;
            self.draw_news(ui, rect(corner.x, y, r.rect.width(), Self::NEWS), change.as_ref());
        }
        ui.describe(|| {
            let mut said = self.value.to_string();
            let change = change.as_ref().map_or("", |c| &c.text);
            for more in [change, &*self.note].into_iter().filter(|t| !t.is_empty()) {
                said.push(' ');
                said.push_str(more);
            }
            AccessNode::new(id, Role::Label, r.rect, &*self.name).value(said)
        });
        if !self.values.is_empty() {
            let place = rect(corner.x, corner.y + top, r.rect.width(), Self::PICTURE);
            ui.at(id.with("values"), place, |ui| {
                let chart = Chart::new(&*self.name).area(&*self.name, self.values).tint(tint);
                ui.add(chart.plain().height(Self::PICTURE))
            });
        }
        r
    }
}

/// The parts of a whole, as one bar in several colors with their names below it. The others fade
/// while the pointer is on one.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::Breakdown;
///
/// fn day(ui: &mut Ui) {
///     let day = Breakdown::new("Day").part("Sleep", 8.0).part("Work", 7.5);
///     ui.add(day.part("Everything else", 8.5).tint(Color::gray(0.5)));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Breakdown<'a> {
    name: Text<'a>,
    parts: Vec<Part<'a>>,
    height: f32,
}

#[derive(Clone, Debug)]
struct Part<'a> {
    name: Text<'a>,
    value: f32,
    color: Option<Color>,
}

impl<'a> Breakdown<'a> {
    /// A whole without parts yet. Its name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), parts: Vec::new(), height: 12.0 }
    }

    /// Adds a part. The values may be of any size, because only their sum counts.
    pub fn part(mut self, name: impl Into<Text<'a>>, value: f32) -> Self {
        self.parts.push(Part { name: name.into(), value, color: None });
        self
    }

    /// Gives the last part a color of its own.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(part) = self.parts.last_mut() {
            part.color = Some(color);
        }
        self
    }

    /// The old name of `tint`.
    #[deprecated(since = "0.10.0", note = "it has the name `tint` now")]
    pub fn color(self, color: Color) -> Self {
        self.tint(color)
    }

    /// Height of the bar in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }

    /// How much of the whole each part is, from 0 to 1. A value below zero, or that is no number,
    /// is nothing.
    fn shares(&self) -> Vec<f32> {
        let counts = |p: &Part| if p.value.is_finite() { f64::from(p.value.max(0.0)) } else { 0.0 };
        // The sum of the largest numbers is only finite in `f64`.
        let whole: f64 = self.parts.iter().map(counts).sum();
        let part = |p| if whole > 0.0 { (counts(p) / whole) as f32 } else { 0.0 };
        self.parts.iter().map(part).collect()
    }

    /// Draws the bar with a share and a color for each part. Returns the one that the pointer is on.
    fn draw(ui: &mut Ui, r: &Response, looks: &[(f32, Color)]) -> Option<usize> {
        const GAP: f32 = 2.0;
        let (bar, track) = (r.rect, ui.surface.fill());
        let pointer = r.pointer.filter(|_| r.hovered);
        // Behind the last one there is no gap, or the end of the bar would be cut off.
        let last = looks.iter().rposition(|(share, _)| *share > 0.0);
        let mut painter = ui.painter().inside(Outline::new(bar, Corners::Capsule));
        if last.is_none() {
            painter.fill(bar, Corners::Sharp, track);
        }
        let mut x = bar.min.x;
        let mut under = None;
        for (i, (share, color)) in looks.iter().enumerate().filter(|(_, l)| l.0 > 0.0) {
            let width = share * bar.width();
            let gap = if last == Some(i) { 0.0 } else { GAP.min(0.5 * width) };
            painter.fill(rect(x, bar.min.y, width - gap, bar.height()), Corners::Sharp, *color);
            if pointer.is_some_and(|p| (x..x + width).contains(&p.x)) {
                under = Some(i);
            }
            x += width;
        }
        under
    }
}

/// A share as text. One that is there is never written as none. Two halves of a percent do not
/// both grow, or the sum would be more than the whole.
fn percent(share: f32) -> String {
    let whole = (100.0 * share).round_ties_even();
    if whole == 0.0 && share > 0.0 { "<1%".into() } else { format!("{whole}%") }
}

impl Widget for Breakdown<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const DOT: f32 = 9.0;
        let id = ui.name(("breakdown", &*self.name));
        let was_under: Option<usize> = ui.ctx.get(id);
        let (shares, dark) = (self.shares(), ui.surface.darkness > 0.5);
        let mut looks = Vec::with_capacity(shares.len());
        for (i, (part, share)) in self.parts.iter().zip(&shares).enumerate() {
            let own = id.with(i);
            let share = ui.ctx.animate(own.with("share"), *share, Motion::new(0.5, 1.0));
            let faded = fade(ui.ctx, own.with("faded"), was_under.is_some_and(|u| u != i));
            let color = part.color.unwrap_or(usual_color(i, dark));
            looks.push((share.max(0.0), color.fade(1.0 - 0.65 * faded)));
        }

        let size = vec2(ui.available_width(), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let mut under = Self::draw(ui, &r, &looks);
        ui.describe(|| {
            let parts = self.parts.iter().zip(&shares);
            let said: Vec<_> = parts.map(|(p, s)| format!("{} {}", p.name, percent(*s))).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(", "))
        });
        let names = flow(ui, self.parts.len(), |ui, i| {
            const GAP: f32 = 7.0;
            let share = ui.layout_text(&percent(shares[i]), &medium(12.5), None);
            let rest = DOT + 2.0 * GAP + share.size.x;
            let room = ui.area().width().max(80.0) - rest;
            let name = one_line(ui, &self.parts[i].name, &medium(12.5), room);
            let size = vec2(name.size.x + rest + GAP, 20.0);
            let r = ui.allocate_response(id.with((i, "name")), size, Sense::Hover);
            if r.hovered {
                under = Some(i);
            }
            let (s, start, y) = (ui.surface, r.rect.min.x, r.rect.center().y);
            let mut painter = ui.painter();
            painter.fill(rect(start, y - 0.5 * DOT, DOT, DOT), Corners::Capsule, looks[i].1);
            let at = vec2(start + DOT + GAP, y - 0.5 * name.size.y);
            painter.text(at, &name, s.text());
            painter.text(at + vec2(name.size.x + GAP, 0.0), &share, s.secondary());
        });
        if under != was_under {
            ui.ctx.set(id, under);
            ui.ctx.request_repaint();
        }
        with(r, |new| new.rect = r.rect.union(names))
    }
}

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
        let mut free = f32::MIN;
        for (i, name) in self.row_names.iter().enumerate().take(rows) {
            let label = one_line(ui, name, &style, room);
            let y = squares.place(i * self.columns).center().y - 0.5 * label.size.y;
            if y >= free {
                ui.painter().text(vec2(area.min.x, y), &label, ink);
                free = y + label.size.y - 2.0;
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
        const NAMES: f32 = 18.0;
        let id = ui.name(("heatmap", &*self.name));
        let width = ui.available_width();
        let mut widest = 0.0f32;
        for name in self.row_names {
            widest = widest.max(ui.layout_text(name, &medium(11.0), None).size.x);
        }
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

    #[test]
    fn a_change_has_a_sign_and_is_good_or_bad() {
        let read = |stat: Stat| stat.changed().map(|c| (c.text, c.way));
        let change = |percent| Stat::new("", "").change(percent);
        assert_eq!(read(change(8.0)), Some(("+8%".into(), Some((true, true)))));
        assert_eq!(read(change(-0.25)), Some(("-0.3%".into(), Some((false, false)))));
        let costs = change(-0.25).less_is_better();
        assert_eq!(read(costs), Some(("-0.3%".into(), Some((false, true)))));
        assert_eq!(read(change(-0.01)), Some(("0%".into(), None)), "nobody sees that");
        assert_eq!(read(change(f32::INFINITY)), None);
    }

    #[test]
    fn shares_are_parts_of_the_sum() {
        let shares =
            |values: &[f32]| values.iter().fold(Breakdown::new(""), |b, v| b.part("", *v)).shares();
        assert_eq!(shares(&[1.0, f32::NAN, -8.0, 3.0]), [0.25, 0.0, 0.0, 0.75]);
        assert_eq!(shares(&[f32::MAX; 4]), [0.25; 4]);
        assert_eq!(shares(&[0.0, 0.0]), [0.0; 2]);
        assert_eq!([0.0, 0.004, 0.012, 1.0].map(percent), ["0%", "<1%", "1%", "100%"]);
        assert_eq!([0.625, 0.375].map(percent), ["62%", "38%"]);
    }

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
