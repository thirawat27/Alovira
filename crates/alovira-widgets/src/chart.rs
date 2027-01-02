//! Charts of numbers: lines, areas and bars over one axis.

mod axis;
mod boxes;
mod histogram;
mod plot;
mod scatter;
mod thin;
mod view;
mod words;

use std::borrow::Cow;
use std::ops::{Range, RangeInclusive};

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

pub use self::boxes::BoxPlot;
pub use self::histogram::Histogram;
pub use self::scatter::Scatter;

use self::axis::{Axis, draw_axis};
use self::plot::{Plot, draw_bars, draw_candles, draw_line};
pub(crate) use self::thin::thinned;
use self::view::{View, Views};
use crate::util::{Text, is_unseen, widest};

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
    Candles,
}

/// What something cost during a time, for [`Chart::candles`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Candle {
    /// What it cost at first.
    pub open: f32,
    /// The most it cost.
    pub high: f32,
    /// The least it cost.
    pub low: f32,
    /// What it cost in the end.
    pub close: f32,
}

impl Candle {
    /// The first price, the highest, the lowest and the last.
    pub const fn new(open: f32, high: f32, low: f32, close: f32) -> Self {
        Self { open, high, low, close }
    }

    fn is_finite(&self) -> bool {
        [self.open, self.high, self.low, self.close].iter().all(|v| v.is_finite())
    }

    /// One that stands for several in a row.
    fn together(candles: &[Self]) -> Option<Self> {
        let known = || candles.iter().filter(|c| c.is_finite());
        Some(Self {
            open: known().next()?.open,
            high: known().map(|c| c.high.max(c.open).max(c.close)).fold(f32::MIN, f32::max),
            low: known().map(|c| c.low.min(c.open).min(c.close)).fold(f32::MAX, f32::min),
            close: known().next_back()?.close,
        })
    }
}

#[derive(Clone, Debug)]
struct Series<'a> {
    name: Text<'a>,
    /// For candles the last price of each.
    values: Cow<'a, [f32]>,
    candles: &'a [Candle],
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
    zooms: bool,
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
            zooms: false,
        }
    }

    fn with(mut self, name: Text<'a>, values: &'a [f32], kind: Kind) -> Self {
        self.series.push(Series { name, values: values.into(), candles: &[], kind, color: None });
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

    /// Adds prices. Each has a thin line from the lowest to the highest one, and a body between the
    /// first and the last. A hollow one went up. Lines and bars may lie over them.
    pub fn candles(mut self, name: impl Into<Text<'a>>, candles: &'a [Candle]) -> Self {
        let values = candles.iter().map(|c| c.close).collect();
        let (name, kind) = (name.into(), Kind::Candles);
        self.series.push(Series { name, values, candles, kind, color: None });
        self
    }

    /// Color of the series that was added last. Candles keep the ones of the theme for up and down.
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

    /// Lets the user look at a part: with Ctrl and the wheel, two fingers, a drag to the side, or the
    /// keys +, \u{2212} and the arrows. A double click shows everything again. The axis follows what
    /// is seen.
    pub fn zooms(mut self) -> Self {
        self.zooms = true;
        self
    }

    fn color_of(&self, i: usize, dark: bool) -> Color {
        self.series[i].color.unwrap_or(usual_color(i, dark))
    }

    /// The numbers at the side for some of the places.
    fn axis(&self, values: &[Vec<f32>], seen: &Range<usize>) -> Axis {
        let count = (self.height / 45.0).clamp(2.0, 6.0).floor();
        if let Some(r) = &self.range
            && r.end() > r.start()
            && (r.end() - r.start()).is_finite()
        {
            return Axis::exactly(*r.start(), *r.end(), count);
        }
        let part = |len: usize| seen.start.min(len)..seen.end.min(len);
        let lines = values.iter().flat_map(|v| &v[part(v.len())]).copied();
        let candles = self.series.iter().flat_map(|s| &s.candles[part(s.candles.len())]);
        let prices = candles.filter(|c| c.is_finite()).flat_map(|c| [c.low, c.high]);
        let finite = lines.chain(prices).filter(|v| v.is_finite());
        // Far enough from the largest numbers there are to add and subtract.
        let finite = finite.map(|v| v.clamp(-1e36, 1e36));
        let (low, high) = finite.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let (low, high) = if low > high { (0.0, 1.0) } else { (low, high) };
        if self.series.iter().any(|s| matches!(s.kind, Kind::Area | Kind::Bars)) {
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
            for (v, goal) in n.iter_mut().zip(&*s.values) {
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
}

impl Chart<'_> {
    /// Draws the names of the places, as many as there is room for.
    fn draw_labels(&self, ui: &mut Ui, whole: Rect, plot: &Plot) {
        let (caption, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let shown = self.labels.iter().take(plot.count);
        let widest = widest(ui, shown.clone().copied(), &caption) + 10.0;
        let pace = if plot.count > 1 { plot.x(1) - plot.x(0) } else { f32::MAX };
        let every = (widest / pace.max(0.01)).ceil().max(1.0) as usize;
        for (i, text) in shown.enumerate().step_by(every) {
            let middle = plot.x(i);
            if !(plot.rect.min.x - 0.5..=plot.rect.max.x + 0.5).contains(&middle) {
                continue;
            }
            let text = ui.layout_text(text, &caption, None);
            let x = middle - text.size.x * 0.5;
            let x = x.min(whole.max.x - text.size.x).max(whole.min.x);
            ui.painter().text(vec2(x, plot.rect.max.y + 8.0), &text, soft);
        }
    }

    /// Draws all series. Bars beside the place under the pointer step back.
    fn draw_series(&self, ui: &mut Ui, plot: &Plot, values: &[Vec<f32>], place: Option<usize>) {
        let mut bar = 0;
        for (n, (s, values)) in self.series.iter().zip(values).enumerate() {
            let color = self.color_of(n, plot.dark);
            match s.kind {
                Kind::Bars => {
                    draw_bars(ui, plot, bar, values, color, place);
                    bar += 1;
                }
                Kind::Candles => {
                    let colors = (ui.ctx.theme.success, ui.ctx.theme.danger);
                    draw_candles(ui, plot, s.candles, colors, place);
                }
                _ => draw_line(ui, plot, values, color, s.kind == Kind::Area),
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
            if matches!(s.kind, Kind::Line | Kind::Area) {
                let dot = |d| Rect::from_center_size(vec2(x, plot.y(*v)), Vec2::splat(d));
                painter.fill(dot(12.0), Corners::Capsule, ring);
                painter.fill(dot(8.0), Corners::Capsule, self.color_of(n, plot.dark));
            }
        }
    }
}

impl Widget for Chart<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("chart", &*self.name));
        let width = if ui.is_horizontal() && self.plain { 120.0 } else { ui.available_width() };
        let width = width.min(ui.available_width()).max(1.0);
        let size = vec2(width, self.height);
        let r = if self.plain {
            Response::idle(id, ui.allocate(size))
        } else {
            let sense = if self.zooms { ui.ctx.drag_sense() } else { Sense::Hover };
            ui.allocate_response(id, size, sense)
        };
        let to = ui.ctx.theme.words.to;
        let tell = |ui: &mut Ui| {
            let summary = || self.summary(to);
            ui.describe(|| AccessNode::new(id, Role::Image, r.rect, &*self.name).value(summary()));
        };
        if !self.zooms && is_unseen(ui, &r) {
            // Once it is seen it shows its values at once.
            _ = ui.ctx.take::<Shown>(id);
            tell(ui);
            return r;
        }
        let values = self.follow(ui, id);
        let count = values.iter().map(Vec::len).max().unwrap_or(0);
        let zooms = self.zooms && !self.plain;
        let views = zooms.then(|| {
            ui.focusable(&r);
            let mut views: Views = ui.ctx.take(id.with("views")).unwrap_or_default();
            // A few places are the least that says something.
            views.follow(ui, &r, (4.0 / count.max(1) as f32, None));
            views
        });
        let view = views.map_or(View::default(), |v| v.x);
        let seen = Plot::seen_of(view, count);
        let axis = self.axis(&values, &seen);
        let dark = ui.surface.darkness > 0.5;

        let mut space = r.rect.shrink(if self.plain { 2.0 } else { 0.0 });
        space.min.y = (space.min.y + self.draw_legend(ui, r.rect, dark)).min(space.max.y - 1.0);
        let plot = Plot {
            rect: if self.plain {
                space
            } else {
                {
                    let names = if self.labels.is_empty() { 0.0 } else { 18.0 };
                    draw_axis(ui, space, axis, &self.unit, names)
                }
            },
            axis,
            view,
            count,
            bars: self.series.iter().filter(|s| s.kind == Kind::Bars).count(),
            bands: self.series.iter().any(|s| matches!(s.kind, Kind::Bars | Kind::Candles)),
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
            self.tip(ui, id, (plot.rect, plot.x(i)), i, axis);
        }
        if let Some(views) = views {
            let mut views = Views { plot: plot.rect, ..views };
            views.way_back(ui, id);
            ui.ctx.set(id.with("views"), views);
            ui.focus_ring(id, r.rect, 8.0);
        }
        tell(ui);
        if !self.live {
            ui.ctx.set(id, Shown(values));
        }
        r
    }
}
