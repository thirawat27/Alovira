//! Charts of numbers: lines, areas and bars over one axis.

mod axis;
mod plot;

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Order, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use self::axis::{Axis, number, tick};
use self::plot::{Plot, draw_bars, draw_line};
use crate::util::{Text, glass, keep_inside, medium, on_glass, semibold};

/// Colors of series on light and on dark surfaces. Neighbours can be told apart with every kind of
/// color blindness, as long as the order stays.
const COLORS: [(u32, u32); 8] = [
    (0x257DE0, 0x338CED),
    (0xF47230, 0xE76624),
    (0x00B894, 0x00A888),
    (0xF2A600, 0xD28E05),
    (0xEE7FAC, 0xE24D8B),
    (0x008A17, 0x0AAC23),
    (0x6A4CE2, 0x9887EF),
    (0xEC4647, 0xEB6263),
];

/// The color that something gets by its number, on a dark surface or a light one.
pub(crate) fn usual_color(i: usize, dark: bool) -> Color {
    let (on_light, on_dark) = COLORS[i % COLORS.len()];
    Color::hex(if dark { on_dark } else { on_light })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Line,
    Area,
    Bars,
}

#[derive(Clone, Debug)]
struct Series<'a> {
    name: Text<'a>,
    values: &'a [f32],
    kind: Kind,
    color: Option<Color>,
}

/// A chart with one or more series of numbers. Values that are not finite leave a gap. The pointer
/// shows the numbers of a place.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Chart;
///
/// fn week(ui: &mut Ui, high: &[f32], low: &[f32]) {
///     let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
///     ui.add(Chart::new("Temperature").line("High", high).line("Low", low).labels(&days).unit("°"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Chart<'a> {
    name: Text<'a>,
    series: Vec<Series<'a>>,
    labels: &'a [&'a str],
    range: Option<RangeInclusive<f32>>,
    height: f32,
    unit: Text<'a>,
    decimals: Option<usize>,
    plain: bool,
    legend: bool,
    live: bool,
}

/// What is shown while it is on the way to new values.
#[derive(Default)]
struct Shown(Vec<Vec<f32>>);

impl<'a> Chart<'a> {
    /// A chart without any series yet. Screen readers read its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            series: Vec::new(),
            labels: &[],
            range: None,
            height: 180.0,
            unit: "".into(),
            decimals: None,
            plain: false,
            legend: false,
            live: false,
        }
    }

    fn with(mut self, name: Text<'a>, values: &'a [f32], kind: Kind) -> Self {
        self.series.push(Series { name, values, kind, color: None });
        self
    }

    /// Adds a line.
    pub fn line(self, name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        self.with(name.into(), values, Kind::Line)
    }

    /// Adds a line with the area down to zero filled.
    pub fn area(self, name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        self.with(name.into(), values, Kind::Area)
    }

    /// Adds bars. Bars of several series stand side by side.
    pub fn bars(self, name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        self.with(name.into(), values, Kind::Bars)
    }

    /// Color of the series that was added last.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(s) = self.series.last_mut() {
            s.color = Some(color);
        }
        self
    }

    /// The old name of `tint`.
    #[deprecated(since = "0.10.0", note = "it has the name `tint` now")]
    pub fn color(self, color: Color) -> Self {
        self.tint(color)
    }

    /// Names of the places from left to right. Those that find no room are left out.
    pub fn labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = labels;
        self
    }

    /// Limits of the axis. Otherwise they follow the values, and hold zero for areas and bars.
    pub fn range(mut self, range: RangeInclusive<f32>) -> Self {
        self.range = Some(range);
        self
    }

    /// Height in points, with everything.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// What follows every number, such as `" ms"`.
    pub fn unit(mut self, unit: impl Into<Text<'a>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Digits after the point in the numbers below the pointer.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals.min(6));
        self
    }

    /// Leaves out the axis, the lines of the grid and the names, for a small chart in a
    /// row. It leaves the pointer to what it lies on.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Shows the names and colors of the series above a [`Chart::plain`] one too. Others do it by
    /// themselves as soon as there are two series.
    pub fn legend(mut self) -> Self {
        self.legend = true;
        self
    }

    /// Shows new values at once instead of moving to them, for numbers that come in all the time.
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }

    fn color_of(&self, i: usize, dark: bool) -> Color {
        self.series[i].color.unwrap_or(usual_color(i, dark))
    }

    fn axis(&self, values: &[Vec<f32>]) -> Axis {
        let count = (self.height / 45.0).clamp(2.0, 6.0).floor();
        if let Some(r) = &self.range
            && r.end() > r.start()
            && (r.end() - r.start()).is_finite()
        {
            return Axis::exactly(*r.start(), *r.end(), count);
        }
        let finite = values.iter().flatten().copied().filter(|v| v.is_finite());
        // Far enough from the largest numbers there are to add and subtract.
        let finite = finite.map(|v| v.clamp(-1e36, 1e36));
        let (low, high) = finite.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let (low, high) = if low > high { (0.0, 1.0) } else { (low, high) };
        if self.series.iter().any(|s| s.kind != Kind::Line) {
            Axis::around(low.min(0.0), high.max(0.0), count)
        } else {
            Axis::around(low, high, count)
        }
    }

    /// The values to draw in this frame, which follow the real ones.
    fn follow(&self, ui: &mut Ui, id: alovira_core::Id) -> Vec<Vec<f32>> {
        let wanted = || self.series.iter().map(|s| s.values.to_vec()).collect();
        if self.live || ui.ctx.theme.reduce_motion {
            return wanted();
        }
        let Some(Shown(mut now)) = ui.ctx.take::<Shown>(id) else { return wanted() };
        let same = now.len() == self.series.len()
            && now.iter().zip(&self.series).all(|(n, s)| n.len() == s.values.len());
        if !same {
            return wanted();
        }
        let part = 1.0 - (-11.0 * ui.ctx.dt()).exp();
        let mut moving = false;
        for (n, s) in now.iter_mut().zip(&self.series) {
            let most = s.values.iter().filter(|v| v.is_finite()).fold(0f32, |m, v| m.max(v.abs()));
            for (v, goal) in n.iter_mut().zip(s.values) {
                // From another order of magnitude the way would take too long to be of use.
                let way = (*v - goal).abs();
                if way > 0.002 * most && way < 1e3 * most {
                    *v += (goal - *v) * part;
                    moving = true;
                } else {
                    *v = *goal;
                }
            }
        }
        if moving {
            ui.ctx.request_repaint();
        }
        now
    }

    /// Names and colors of all series in one line. Returns the height it took.
    fn draw_legend(&self, ui: &mut Ui, r: Rect, dark: bool) -> f32 {
        if !self.legend && (self.plain || self.series.len() < 2) {
            return 0.0;
        }
        let style = medium(ui.ctx.theme.caption_size).max_lines(1);
        let ink = ui.surface.secondary();
        let (mut x, mut y) = (r.min.x, r.min.y);
        for (i, s) in self.series.iter().enumerate() {
            let text = ui.layout_text(&s.name, &style, Some((r.width() - 14.0).max(8.0)));
            let width = 14.0 + text.size.x;
            if x > r.min.x && x + width > r.max.x {
                (x, y) = (r.min.x, y + 18.0);
            }
            let dot = rect(x, y + 4.0, 8.0, 8.0);
            let mut painter = ui.painter();
            painter.fill(dot, 2.5, self.color_of(i, dark));
            painter.text(vec2(x + 14.0, y + 8.0 - text.size.y * 0.5), &text, ink);
            x += width + 16.0;
        }
        y + 26.0 - r.min.y
    }

    /// Shows the numbers of one place beside the pointer.
    fn tip(&self, ui: &mut Ui, id: alovira_core::Id, plot: Rect, x: f32, i: usize, axis: Axis) {
        let decimals = self.decimals.unwrap_or(axis.decimals() + 1);
        let exact = |v: f32| {
            // Whole numbers need no digits after the point.
            let whole = self.decimals.is_none() && v.fract() == 0.0;
            format!("{}{}", number(v, if whole { 0 } else { decimals }), self.unit)
        };
        let title = self.labels.get(i).copied().unwrap_or("");
        let (small, strong) = (medium(ui.ctx.theme.caption_size), semibold(13.0));
        let title = (!title.is_empty()).then(|| ui.layout_text(title, &small, None));
        let surface = on_glass(&ui.ctx.theme);
        let lines: Vec<_> = self
            .series
            .iter()
            .enumerate()
            .filter_map(|(n, s)| {
                let v = s.values.get(i).copied().filter(|v| v.is_finite())?;
                let name = if self.series.len() > 1 { &*s.name } else { "" };
                let color = self.color_of(n, surface.darkness > 0.5);
                Some((
                    color,
                    ui.layout_text(&exact(v), &strong, None),
                    ui.layout_text(name, &small, None),
                ))
            })
            .collect();
        if lines.is_empty() {
            return;
        }
        let widest = |f: &dyn Fn(&(Color, _, _)) -> f32| lines.iter().map(f).fold(0.0, f32::max);
        let numbers =
            widest(&|l: &(Color, std::sync::Arc<alovira_core::TextLayout>, _)| l.1.size.x);
        let names = lines.iter().map(|l| l.2.size.x).fold(0.0, f32::max);
        let gap = if names > 0.0 { 8.0 } else { 0.0 };
        let head = title.as_ref().map_or(0.0, |t| t.size.y + 4.0);
        let width = (14.0 + numbers + gap + names).max(title.as_ref().map_or(0.0, |t| t.size.x));
        let size = vec2(width + 24.0, head + 19.0 * lines.len() as f32 + 15.0);
        // On the side with more room, so it does not cover what it tells about.
        let left = if x + 14.0 + size.x < plot.max.x { x + 14.0 } else { x - 14.0 - size.x };
        let place = Rect::from_min_size(vec2(left, plot.min.y + 4.0), size);
        let screen = ui.ctx.screen();
        let place = keep_inside(place, screen.shrink(4.0));
        ui.layer(Order::Tooltip, id.with("tip"), screen, surface, |ui| {
            let thick = ui.ctx.theme.thick;
            let corners = ui.ctx.theme.corners(Corners::Smooth(13.0), place.size());
            let s = ui.glass(id.with("tip glass"), glass(place, corners, thick), false);
            let mut at = place.min + vec2(12.0, 8.0);
            let mut painter = ui.painter();
            if let Some(t) = &title {
                painter.text(at, t, s.secondary());
                at.y += head;
            }
            for (color, value, name) in &lines {
                let middle = at.y + 9.5;
                painter.fill(rect(at.x, middle - 4.0, 8.0, 8.0), 2.5, *color);
                painter.text(vec2(at.x + 14.0, middle - value.size.y * 0.5), value, s.text());
                let x = at.x + 14.0 + numbers + gap;
                painter.text(vec2(x, middle - name.size.y * 0.5), name, s.secondary());
                at.y += 19.0;
            }
        });
    }

    /// What a screen reader reads: the last number and the limits of every series.
    fn summary(&self, to: &str) -> String {
        let mut parts = Vec::new();
        for s in &self.series {
            let finite = || s.values.iter().copied().filter(|v| v.is_finite());
            let (Some(last), low, high) = (
                finite().next_back(),
                finite().fold(f32::MAX, f32::min),
                finite().fold(f32::MIN, f32::max),
            ) else {
                continue;
            };
            let digits = self.decimals.unwrap_or(Axis::around(low, high, 4.0).decimals());
            let say = |v| format!("{}{}", number(v, digits), self.unit);
            parts.push(format!("{}: {}, {} {to} {}", s.name, say(last), say(low), say(high)));
        }
        parts.join("; ")
    }
}

impl Chart<'_> {
    /// Draws the axis with its lines. Returns the space that is left for the values.
    fn draw_axis(&self, ui: &mut Ui, space: Rect, axis: Axis) -> Rect {
        let (caption, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let ticks: Vec<_> = axis
            .ticks()
            .map(|v| (v, ui.layout_text(&(tick(v, axis) + &self.unit), &caption, None)))
            .collect();
        let gutter = ticks.iter().map(|t| t.1.size.x).fold(0.0, f32::max) + 10.0;
        let names = if self.labels.is_empty() { 0.0 } else { 18.0 };
        let min = space.min + vec2(gutter, 7.0);
        let max = vec2(space.max.x - 6.0, space.max.y - 7.0 - names);
        let left = Rect::from_min_max(min, max.max(min + Vec2::splat(1.0)));
        let ppp = ui.ctx.pixels_per_point();
        let line = ui.surface.separator();
        let mut painter = ui.painter();
        for (v, text) in &ticks {
            let y = left.max.y - axis.part(*v) * left.height();
            let rule = rect(left.min.x, y - 0.5, left.width(), 1.0).snap(ppp);
            painter.fill(rule, Corners::Sharp, line);
            let at = vec2(left.min.x - 10.0 - text.size.x, y - text.size.y * 0.5);
            painter.text(at, text, soft);
        }
        left
    }

    /// Draws the names of the places, as many as there is room for.
    fn draw_labels(&self, ui: &mut Ui, whole: Rect, plot: &Plot) {
        let (caption, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let shown = self.labels.iter().take(plot.count);
        let texts: Vec<_> = shown.map(|l| ui.layout_text(l, &caption, None)).collect();
        let widest = texts.iter().map(|t| t.size.x).fold(0.0, f32::max) + 10.0;
        let pace = if plot.count > 1 { plot.x(1) - plot.x(0) } else { f32::MAX };
        let every = (widest / pace.max(0.01)).ceil().max(1.0) as usize;
        let mut painter = ui.painter();
        for (i, text) in texts.iter().enumerate().step_by(every) {
            let x = plot.x(i) - text.size.x * 0.5;
            let x = x.min(whole.max.x - text.size.x).max(whole.min.x);
            painter.text(vec2(x, plot.rect.max.y + 8.0), text, soft);
        }
    }

    /// Draws all series. Bars beside the place under the pointer step back.
    fn draw_series(&self, ui: &mut Ui, plot: &Plot, values: &[Vec<f32>], place: Option<usize>) {
        let mut bar = 0;
        for (n, (s, values)) in self.series.iter().zip(values).enumerate() {
            let color = self.color_of(n, plot.dark);
            if s.kind == Kind::Bars {
                draw_bars(ui, plot, bar, values, color, place);
                bar += 1;
            } else {
                draw_line(ui, plot, values, color, s.kind == Kind::Area);
            }
        }
    }

    /// Marks the place under the pointer.
    fn draw_mark(&self, ui: &mut Ui, plot: &Plot, values: &[Vec<f32>], i: usize) {
        let (x, soft) = (plot.x(i), ui.surface.secondary());
        let mut painter = ui.painter().clipped(plot.clip());
        if plot.bars == 0 {
            let line = rect(x - 0.5, plot.rect.min.y, 1.0, plot.rect.height()).snap(plot.ppp);
            painter.fill(line, Corners::Sharp, soft.fade(0.6));
        }
        let ring = if plot.dark { Color::gray(0.10) } else { Color::WHITE };
        for (n, (s, values)) in self.series.iter().zip(values).enumerate() {
            let Some(v) = values.get(i).filter(|v| v.is_finite()) else { continue };
            if s.kind != Kind::Bars {
                let dot = |d| Rect::from_center_size(vec2(x, plot.y(*v)), Vec2::splat(d));
                painter.fill(dot(12.0), Corners::Capsule, ring);
                painter.fill(dot(8.0), Corners::Capsule, self.color_of(n, plot.dark));
            }
        }
    }
}

impl Widget for Chart<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("chart", &*self.name));
        let width = if ui.is_horizontal() && self.plain { 120.0 } else { ui.available_width() };
        let width = width.min(ui.available_width()).max(1.0);
        let size = vec2(width, self.height);
        let r = if self.plain {
            Response::idle(id, ui.allocate(size))
        } else {
            ui.allocate_response(id, size, Sense::Hover)
        };
        let values = self.follow(ui, id);
        let axis = self.axis(&values);
        let dark = ui.surface.darkness > 0.5;

        let mut space = r.rect.shrink(if self.plain { 2.0 } else { 0.0 });
        space.min.y = (space.min.y + self.draw_legend(ui, r.rect, dark)).min(space.max.y - 1.0);
        let plot = Plot {
            rect: if self.plain { space } else { self.draw_axis(ui, space, axis) },
            axis,
            count: values.iter().map(Vec::len).max().unwrap_or(0),
            bars: self.series.iter().filter(|s| s.kind == Kind::Bars).count(),
            dark,
            ppp: ui.ctx.pixels_per_point(),
        };
        if !self.plain && plot.count > 0 {
            self.draw_labels(ui, r.rect, &plot);
        }
        let near = plot.rect.expand(8.0);
        let hovered = r.pointer.filter(|p| r.hovered && plot.count > 0 && near.contains(*p));
        let place = hovered.map(|p| plot.place(p.x));
        self.draw_series(ui, &plot, &values, place);
        if let Some(i) = place {
            self.draw_mark(ui, &plot, &values, i);
            self.tip(ui, id, plot.rect, plot.x(i), i, axis);
        }
        let to = ui.ctx.theme.words.to;
        let summary = || self.summary(to);
        ui.describe(|| AccessNode::new(id, Role::Image, r.rect, &*self.name).value(summary()));
        if !self.live {
            ui.ctx.set(id, Shown(values));
        }
        r
    }
}
