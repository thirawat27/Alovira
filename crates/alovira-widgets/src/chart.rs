//! Charts of numbers: lines, areas and bars over one axis.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Order, Paint, Painter, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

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

/// The numbers at the left side.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Axis {
    low: f32,
    high: f32,
    step: f32,
}

impl Axis {
    /// An axis with round numbers that holds all values, with about `count` steps.
    fn around(low: f32, high: f32, count: f32) -> Self {
        // One value alone gets some space around it.
        let (low, high) = if high - low > f32::EPSILON * high.abs().max(low.abs()).max(1e-30) {
            (low, high)
        } else {
            let room = if high == 0.0 { 1.0 } else { 0.5 * high.abs() };
            (low - room, high + room)
        };
        let step = Self::round_step((high - low) / count);
        Self { low: (low / step).floor() * step, high: (high / step).ceil() * step, step }
    }

    /// Exactly these limits.
    fn exactly(low: f32, high: f32, count: f32) -> Self {
        Self { low, high, step: Self::round_step((high - low) / count) }
    }

    fn round_step(raw: f32) -> f32 {
        let power = 10f32.powf(raw.max(1e-30).log10().floor());
        let n = raw / power;
        let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|s| n <= s * 1.0001);
        nice.unwrap_or(10.0) * power
    }

    /// How far up a value is, from 0 to 1.
    fn part(self, v: f32) -> f32 {
        (v - self.low) / (self.high - self.low)
    }

    fn ticks(self) -> impl Iterator<Item = f32> {
        let first = (self.low / self.step - 1e-3).ceil();
        let count = ((self.high / self.step + 1e-3).floor() - first).clamp(0.0, 50.0) as u32;
        (0..=count).map(move |i| (first + i as f32) * self.step)
    }

    /// Digits that tell neighbouring ticks apart.
    fn decimals(self) -> usize {
        (0..6)
            .find(|d| {
                let scaled = self.step * 10f32.powi(*d as i32);
                (scaled - scaled.round()).abs() < 1e-3 * scaled.max(1.0)
            })
            .unwrap_or(6)
    }
}

/// Writes a number with commas between thousands.
fn number(v: f32, decimals: usize) -> String {
    // No number has more of them, and formatting takes no more than 65535.
    let decimals = decimals.min(149);
    let plain = format!("{:.decimals$}", v.abs());
    let (whole, rest) = plain.split_at(plain.find('.').unwrap_or(plain.len()));
    let mut out = String::new();
    if v < 0.0 && plain.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        out.push('\u{2212}');
    }
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

/// Writes a tick of an axis, short when the axis reaches large numbers.
fn tick(v: f32, axis: Axis) -> String {
    let most = axis.low.abs().max(axis.high.abs());
    let sizes = [(1e9, "B"), (1e6, "M"), (1e3, "K")];
    match sizes.into_iter().find(|(size, _)| most >= 1e4 && most >= *size) {
        Some((size, letter)) if v != 0.0 => {
            let short = Axis { step: axis.step / size, ..axis };
            number(v / size, short.decimals()) + letter
        }
        Some(_) => "0".into(),
        None => number(v, axis.decimals()),
    }
}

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

/// Points of a line, at most a few per pixel. Of many values in one pixel the lowest and the
/// highest are kept, so no peak gets lost.
fn thinned(values: &[f32], x: impl Fn(usize) -> f32, pixels: f32) -> Vec<Vec<(f32, f32)>> {
    let bucket = (values.len() as f32 / pixels.max(1.0)).ceil().max(1.0) as usize;
    let mut runs = vec![Vec::new()];
    for (n, part) in values.chunks(bucket).enumerate() {
        let start = n * bucket;
        let finite = || part.iter().enumerate().filter(|(_, v)| v.is_finite());
        let low = finite().min_by(|a, b| a.1.total_cmp(b.1));
        let high = finite().max_by(|a, b| a.1.total_cmp(b.1));
        let Some(((a, low), (b, high))) = low.zip(high) else {
            runs.push(Vec::new());
            continue;
        };
        let mut both = [(a, *low), (b, *high)];
        both.sort_by_key(|p| p.0);
        let run = runs.last_mut().expect("there is always one");
        run.push((x(start + both[0].0), both[0].1));
        if a != b {
            run.push((x(start + both[1].0), both[1].1));
        }
    }
    runs.retain(|r| !r.is_empty());
    runs
}

/// Where the values of a chart go.
#[derive(Clone, Copy)]
struct Plot {
    rect: Rect,
    axis: Axis,
    /// Places from left to right.
    count: usize,
    /// Series of bars, which stand side by side at every place.
    bars: usize,
    dark: bool,
    ppp: f32,
}

impl Plot {
    fn y(&self, v: f32) -> f32 {
        self.rect.max.y - self.axis.part(v).clamp(0.0, 1.0) * self.rect.height()
    }

    /// The line of zero, or the end of the axis that is closest to it.
    fn base(&self) -> f32 {
        self.y(0f32.clamp(self.axis.low, self.axis.high))
    }

    fn band(&self) -> f32 {
        self.rect.width() / self.count.max(1) as f32
    }

    /// Lines alone reach from side to side. Bars stand in the middle of their place.
    fn reaches(&self) -> bool {
        self.bars == 0 && self.count > 1
    }

    fn x(&self, i: usize) -> f32 {
        if self.reaches() {
            self.rect.min.x + self.rect.width() * i as f32 / (self.count - 1) as f32
        } else {
            self.rect.min.x + self.band() * (i as f32 + 0.5)
        }
    }

    /// The place that is closest to the pointer.
    fn place(&self, x: f32) -> usize {
        let x = x - self.rect.min.x;
        let last = self.count.saturating_sub(1) as f32;
        let i = if self.reaches() {
            (x / self.rect.width() * last).round()
        } else {
            (x / self.band()).floor()
        };
        i.clamp(0.0, last) as usize
    }

    /// Lines at the edge are drawn in full.
    fn clip(&self) -> Rect {
        self.rect.expand(6.0)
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

/// The bars that are seen when `each` of them share a pixel: the one that goes up the most, and the
/// one that goes down the most.
fn longest(values: &[f32], each: usize) -> impl Iterator<Item = (usize, f32)> {
    values.chunks(each).enumerate().flat_map(move |(n, part)| {
        let mut ends: [Option<(usize, f32)>; 2] = [None; 2];
        for (i, v) in part.iter().enumerate().filter(|(_, v)| v.is_finite()) {
            let place = (n * each + i, *v);
            if ends[0].is_none_or(|e| *v > e.1) {
                ends[0] = Some(place);
            }
            if ends[1].is_none_or(|e| *v < e.1) {
                ends[1] = Some(place);
            }
        }
        if ends[0] == ends[1] {
            ends[1] = None;
        }
        ends.into_iter().flatten()
    })
}

/// Draws the bars of one series, which is the one at `n` of those with bars.
fn draw_bars(
    ui: &mut Ui,
    plot: &Plot,
    n: usize,
    values: &[f32],
    color: Color,
    place: Option<usize>,
) {
    const MOST: f32 = 24.0;
    let (bars, base) = (plot.bars as f32, plot.base());
    let gap = if plot.bars > 1 { 2.0 } else { 0.0 };
    let room = plot.band() * 0.74 / bars - gap;
    let width = room.clamp(1.0 / plot.ppp, MOST);
    let left = (n as f32 - 0.5 * bars) * (width + gap) + 0.5 * gap;
    let pixels = (plot.rect.width() * plot.ppp).max(1.0) as usize;
    let each = values.len().div_ceil(pixels).max(1);
    for (i, v) in longest(values, each) {
        let (x, y) = (plot.x(i) + left, plot.y(v));
        let body = Rect::from_min_max(vec2(x, y.min(base)), vec2(x + width, y.max(base)));
        let body = if width > 3.0 { body.snap(plot.ppp) } else { body };
        if body.height() < 0.5 {
            continue;
        }
        // Only the end is round. The other corners lie behind the line of zero.
        let mut whole = body;
        if y <= base {
            whole.max.y += 8.0;
        } else {
            whole.min.y -= 8.0;
        }
        let calm = if place.is_some_and(|p| p / each != i / each) { 0.55 } else { 1.0 };
        let corners = Corners::Round(4f32.min(width * 0.4));
        let mut painter = ui.painter().clipped(plot.clip().intersect(body));
        painter.fill(whole, corners, color.fade(calm));
    }
}

/// Draws the line of one series, over a thin color when it is an area.
fn draw_line(ui: &mut Ui, plot: &Plot, values: &[f32], color: Color, area: bool) {
    let mut painter = ui.painter().clipped(plot.clip());
    for run in &thinned(values, |i| plot.x(i), plot.rect.width()) {
        if area {
            wash(&mut painter, run, plot, color);
        }
        for pair in run.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, v)| vec2(x, plot.y(v)));
            painter.line(a, b, 2.0, color);
        }
        // A value between two gaps is a dot.
        if let [(x, v)] = run[..] {
            let dot = Rect::from_center_size(vec2(x, plot.y(v)), Vec2::splat(5.0));
            painter.fill(dot, Corners::Capsule, color);
        }
    }
}

/// Fills the space between a line and the one of zero with a thin color, in narrow strips.
fn wash(painter: &mut Painter<'_>, run: &[(f32, f32)], plot: &Plot, color: Color) {
    let (Some(first), Some(last)) = (run.first(), run.last()) else { return };
    let base = plot.base();
    let strip = 2.0 / plot.ppp;
    let start = (first.0 / strip).ceil() as i64;
    let end = (last.0 / strip).floor() as i64;
    let mut at = 0;
    for n in start..end {
        let x = n as f32 * strip;
        let middle = x + 0.5 * strip;
        while at + 2 < run.len() && run[at + 1].0 < middle {
            at += 1;
        }
        let (a, b) = (run[at], run[(at + 1).min(run.len() - 1)]);
        let t = ((middle - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
        let y = plot.y(a.1) + (plot.y(b.1) - plot.y(a.1)) * t;
        // Strong at the line, and gone where a line at the edge of the chart would end.
        let reach = plot.rect.height().max(1.0);
        let edge = 0.26 * ((y - base).abs() / reach).clamp(0.15, 1.0).sqrt();
        let (from, to) = (color.alpha(edge), color.alpha(0.02));
        let r = Rect::from_min_max(vec2(x, y.min(base)), vec2(x + strip, y.max(base)));
        let paint = if y <= base { Paint::vertical(from, to) } else { Paint::vertical(to, from) };
        painter.fill(r, Corners::Sharp, paint);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_have_round_numbers() {
        let said = |low, high| -> Vec<String> {
            let a = Axis::around(low, high, 4.0);
            a.ticks().map(|v| tick(v, a)).collect()
        };
        assert_eq!(said(0.0, 97.0), ["0", "25", "50", "75", "100"]);
        assert_eq!(said(-3.0, 4.0), ["\u{2212}4", "\u{2212}2", "0", "2", "4"]);
        assert_eq!(said(0.12, 0.31), ["0.10", "0.15", "0.20", "0.25", "0.30", "0.35"]);
        assert_eq!(said(0.0, 7200.0), ["0", "2,000", "4,000", "6,000", "8,000"]);
        assert_eq!(said(0.0, 48_000.0), ["0", "20K", "40K", "60K"]);
        assert_eq!(said(5.0, 5.0), ["2", "4", "6", "8"], "one value gets space around it");
        assert!(!said(0.0, 0.0).is_empty());
        for (low, high) in [(1e30, 2e30), (-1e-20, 1e-20), (16_777_216.0, 16_777_217.0)] {
            let a = Axis::around(low, high, 4.0);
            assert!(a.low <= low && a.high >= high && a.ticks().count() < 60, "{a:?}");
        }
    }

    #[test]
    fn numbers_are_easy_to_read() {
        assert_eq!(number(1_234_567.0, 0), "1,234,567");
        assert_eq!(number(-1234.5, 1), "\u{2212}1,234.5");
        assert_eq!(number(-0.001, 1), "0.0", "there is no negative zero");
        assert_eq!(number(999.0, 0), "999");
    }

    #[test]
    fn peaks_survive_and_gaps_stay() {
        let mut many = vec![0.0; 100_000];
        many[54_321] = 9.0;
        let runs = thinned(&many, |i| i as f32, 200.0);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].len() <= 400 && runs[0].contains(&(54_321.0, 9.0)));
        assert!(runs[0].windows(2).all(|p| p[0].0 < p[1].0));
        let runs = thinned(&[1.0, f32::NAN, 2.0, 3.0, f32::INFINITY], |i| i as f32, 200.0);
        assert_eq!(runs, [vec![(0.0, 1.0)], vec![(2.0, 2.0), (3.0, 3.0)]]);
    }
}
