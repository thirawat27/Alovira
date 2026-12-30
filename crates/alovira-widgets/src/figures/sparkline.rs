//! A small line of numbers between words.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::numbers::digits;
use crate::util::Text;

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
        let mut painter = ui.painter();
        for (i, v) in self.values.iter().enumerate().filter(|(_, v)| v.is_finite()) {
            let x = area.min.x + step * i as f32;
            let [a, b] = [part(v.max(0.0)), part(v.min(0.0))];
            let top = area.max.y - a * area.height();
            let bottom = (area.max.y - b * area.height()).max(top + 1.0);
            let bar = Rect::from_min_max(vec2(x, top), vec2(x + step - gap, bottom));
            painter.fill(bar, Corners::Round(1.0), if *v < 0.0 { red } else { color });
        }
    }

    fn draw_line(&self, ui: &mut Ui, area: Rect, color: Color) {
        let finite = || self.values.iter().copied().filter(|v| v.is_finite());
        let low = finite().fold(f32::INFINITY, f32::min);
        let high = finite().fold(f32::NEG_INFINITY, f32::max);
        let area = area.shrink(2.5);
        let last = (self.values.len() - 1).max(1) as f32;
        let at = |i: usize, v: f32| {
            // One that never changes lies in the middle.
            let part = if high > low { (v - low) / (high - low) } else { 0.5 };
            vec2(area.min.x + area.width() * i as f32 / last, area.max.y - part * area.height())
        };
        let mut painter = ui.painter();
        // More points than there is room for would only cost time.
        let step = (self.values.len() / (2.0 * area.width()).max(1.0) as usize).max(1);
        let mut before = None;
        let mut end = None;
        for (i, v) in self.values.iter().enumerate() {
            if i % step != 0 && i + 1 != self.values.len() {
                continue;
            }
            let now = v.is_finite().then(|| at(i, *v));
            if let (Some(a), Some(b)) = (before, now) {
                painter.line(a, b, 1.6, color);
            }
            (before, end) = (now, now.or(end));
        }
        if let Some(end) = end {
            painter.fill(Rect::from_center_size(end, Vec2::splat(5.0)), Corners::Capsule, color);
        }
    }
}

impl Widget for Sparkline<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("sparkline", &*self.name));
        let size = self.size.min(vec2(ui.available_width().max(8.0), self.size.y));
        let r = ui.allocate_response(id, size, Sense::Hover);
        let color = self.tint.unwrap_or(ui.ctx.theme.accent);
        if !self.values.is_empty() {
            if self.bars {
                self.draw_bars(ui, r.rect, color);
            } else {
                self.draw_line(ui, r.rect, color);
            }
        }
        ui.describe(|| {
            let ends = [self.values.first(), self.values.last()];
            let said: Vec<_> =
                ends.into_iter().flatten().map(|v| digits(f64::from(*v), 2)).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(" – "))
        });
        r
    }
}
