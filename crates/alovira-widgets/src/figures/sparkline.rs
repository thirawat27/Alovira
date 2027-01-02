//! A small line of numbers between words.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::chart::thinned;
use crate::numbers::digits;
use crate::util::{Text, is_unseen};

/// How values went, as small as a word: for a cell of a table or the end of a line.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Sparkline, Widgets};
///
/// fn price(ui: &mut Ui, week: &[f32]) {
///     ui.row(|ui| {
///         ui.label("Rice");
///         ui.add(Sparkline::new("Price of rice", week));
///         ui.add(Sparkline::new("Sold", week).bars());
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Sparkline<'a> {
    name: Text<'a>,
    values: &'a [f32],
    size: Vec2,
    bars: bool,
    tint: Option<Color>,
}

impl<'a> Sparkline<'a> {
    /// A line through the values, with a dot at the last one.
    pub fn new(name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        Self { name: name.into(), values, size: vec2(84.0, 22.0), bars: false, tint: None }
    }

    /// Bars from zero instead of a line. Those below zero are red.
    pub fn bars(mut self) -> Self {
        self.bars = true;
        self
    }

    /// Width and height in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = vec2(width.max(8.0), height.max(8.0));
        self
    }

    /// Color instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    fn draw_bars(&self, ui: &mut Ui, area: Rect, color: Color) {
        let red = ui.ctx.theme.danger;
        let finite = || self.values.iter().copied().filter(|v| v.is_finite());
        let (low, high) = (finite().fold(0.0, f32::min), finite().fold(0.0, f32::max));
        let part = |v: f32| (v - low) / (high - low).max(f32::MIN_POSITIVE);
        let step = area.width() / self.values.len() as f32;
        let gap = if step > 3.0 { 1.0 } else { 0.0 };
        let pixels = ui.ctx.pixels_per_point();
        let mut painter = ui.painter();
        // Of many in one pixel the longest is seen.
        let bucket = (1.0 / (step * pixels)).ceil().max(1.0) as usize;
        for (n, bars) in self.values.chunks(bucket).enumerate() {
            let finite = bars.iter().filter(|v| v.is_finite());
            let Some(v) = finite.max_by(|a, b| a.abs().total_cmp(&b.abs())) else { continue };
            let x = area.min.x + step * (n * bucket) as f32;
            let [a, b] = [part(v.max(0.0)), part(v.min(0.0))];
            let top = area.max.y - a * area.height();
            let bottom = (area.max.y - b * area.height()).max(top + 1.0);
            let bar =
                Rect::from_min_max(vec2(x, top), vec2(x + step * bars.len() as f32 - gap, bottom));
            painter.fill(bar, Corners::Round(1.0), if *v < 0.0 { red } else { color });
        }
    }

    fn draw_line(&self, ui: &mut Ui, area: Rect, color: Color) {
        let finite = || self.values.iter().copied().filter(|v| v.is_finite());
        let low = finite().fold(f32::INFINITY, f32::min);
        let high = finite().fold(f32::NEG_INFINITY, f32::max);
        let area = area.shrink(2.5);
        let last = (self.values.len() - 1).max(1) as f32;
        let x = |i: usize| area.min.x + area.width() * i as f32 / last;
        let y = |v: f32| {
            // One that never changes lies in the middle.
            let part = if high > low { (v - low) / (high - low) } else { 0.5 };
            area.max.y - part * area.height()
        };
        let mut painter = ui.painter();
        // More points than there is room for would only cost time.
        let bucket = (self.values.len() as f32 / area.width().max(1.0)).ceil().max(1.0) as usize;
        for run in thinned(self.values, x, bucket) {
            for pair in run.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|(x, v)| vec2(x, y(v)));
                painter.line(a, b, 1.6, color);
            }
        }
        let end = self.values.iter().rposition(|v| v.is_finite());
        if let Some(i) = end {
            let end = vec2(x(i), y(self.values[i]));
            painter.fill(Rect::from_center_size(end, Vec2::splat(5.0)), Corners::Capsule, color);
        }
    }
}

impl Widget for Sparkline<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("sparkline", &*self.name));
        let size = self.size.min(vec2(ui.available_width().max(8.0), self.size.y));
        let r = ui.allocate_response(id, size, Sense::Hover);
        let color = self.tint.unwrap_or(ui.ctx.theme.accent);
        if !self.values.is_empty() && !is_unseen(ui, &r) {
            if self.bars {
                self.draw_bars(ui, r.rect, color);
            } else {
                self.draw_line(ui, r.rect, color);
            }
        }
        ui.describe(|| {
            let mut finite = self.values.iter().filter(|v| v.is_finite());
            let first = finite.next();
            let ends = [first, finite.next_back().or(first)];
            let said: Vec<_> =
                ends.into_iter().flatten().map(|v| digits(f64::from(*v), 2)).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(" – "))
        });
        r
    }
}
