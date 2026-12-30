//! What a chart says about its values: the legend, the tip at the pointer, and the summary for
//! screen readers.

use std::sync::Arc;

use alovira_core::{Color, Corners, Id, Order, Rect, Surface, TextLayout, Ui, Vec2, rect, vec2};

use super::Chart;
use super::axis::{Axis, number};
use crate::util::{glass, keep_inside, medium, on_glass, semibold};

/// Draws a title and lines from `at` on. The names begin `names` points from there.
fn draw_tip(
    ui: &mut Ui,
    (mut at, s): (Vec2, Surface),
    title: Option<&Arc<TextLayout>>,
    lines: &[TipLine],
    names: f32,
) {
    let mut painter = ui.painter();
    if let Some(t) = title {
        painter.text(at, t, s.secondary());
        at.y += t.size.y + 4.0;
    }
    for TipLine { color, value, name } in lines {
        let middle = at.y + 9.5;
        painter.fill(rect(at.x, middle - 4.0, 8.0, 8.0), 2.5, *color);
        painter.text(vec2(at.x + 14.0, middle - value.size.y * 0.5), value, s.text());
        let x = at.x + names;
        painter.text(vec2(x, middle - name.size.y * 0.5), name, s.secondary());
        at.y += 19.0;
    }
}

/// What the tip says about one series.
pub(super) struct TipLine {
    color: Color,
    value: Arc<TextLayout>,
    name: Arc<TextLayout>,
}

impl TipLine {
    pub(super) fn new(ui: &mut Ui, color: Color, value: &str, name: &str) -> Self {
        let small = medium(ui.ctx.theme.caption_size);
        let (value, name) =
            (ui.layout_text(value, &semibold(13.0), None), ui.layout_text(name, &small, None));
        Self { color, value, name }
    }
}

/// Shows numbers beside a place of a chart.
pub(super) fn show_tip(
    ui: &mut Ui,
    id: Id,
    (plot, x): (Rect, f32),
    title: &str,
    lines: &[TipLine],
) {
    if lines.is_empty() {
        return;
    }
    let small = medium(ui.ctx.theme.caption_size);
    let title = (!title.is_empty()).then(|| ui.layout_text(title, &small, None));
    let surface = on_glass(&ui.ctx.theme);
    let widest = |size: fn(&TipLine) -> f32| lines.iter().map(size).fold(0.0, f32::max);
    let (numbers, names) = (widest(|l| l.value.size.x), widest(|l| l.name.size.x));
    let gap = if names > 0.0 { 8.0 } else { 0.0 };
    let head = title.as_ref().map_or(0.0, |t| t.size.y + 4.0);
    let width = (14.0 + numbers + gap + names).max(title.as_ref().map_or(0.0, |t| t.size.x));
    let size = vec2(width + 24.0, head + 19.0 * lines.len() as f32 + 15.0);
    // On the side with more room, so it does not cover what it tells about.
    let left = if x + 14.0 + size.x < plot.max.x { x + 14.0 } else { x - 14.0 - size.x };
    let place = Rect::from_min_size(vec2(left, plot.min.y + 4.0), size);
    let screen = ui.ctx.safe_area();
    let place = keep_inside(place, screen.shrink(4.0));
    ui.layer(Order::Tooltip, id.with("tip"), screen, surface, |ui| {
        let thick = ui.ctx.theme.thick;
        let corners = ui.ctx.theme.corners(Corners::Smooth(13.0), place.size());
        let s = ui.glass(id.with("tip glass"), glass(place, corners, thick), false);
        let names = 14.0 + numbers + gap;
        draw_tip(ui, (place.min + vec2(12.0, 8.0), s), title.as_ref(), lines, names);
    });
}

/// Names and colors in one line above a chart, or in more when it is narrow. Returns the height that
/// it took.
pub(super) fn draw_names(ui: &mut Ui, r: Rect, names: &[(&str, Color)]) -> f32 {
    let style = medium(ui.ctx.theme.caption_size).max_lines(1);
    let ink = ui.surface.secondary();
    let (mut x, mut y) = (r.min.x, r.min.y);
    for (name, color) in names {
        let text = ui.layout_text(name, &style, Some((r.width() - 14.0).max(8.0)));
        let width = 14.0 + text.size.x;
        if x > r.min.x && x + width > r.max.x {
            (x, y) = (r.min.x, y + 18.0);
        }
        let mut painter = ui.painter();
        painter.fill(rect(x, y + 4.0, 8.0, 8.0), 2.5, *color);
        painter.text(vec2(x + 14.0, y + 8.0 - text.size.y * 0.5), &text, ink);
        x += width + 16.0;
    }
    y + 26.0 - r.min.y
}

impl Chart<'_> {
    /// Names and colors of all series in one line. Returns the height it took.
    pub(super) fn draw_legend(&self, ui: &mut Ui, r: Rect, dark: bool) -> f32 {
        if !self.legend && (self.plain || self.series.len() < 2) {
            return 0.0;
        }
        let names: Vec<_> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| (&*s.name, self.color_of(i, dark)))
            .collect();
        draw_names(ui, r, &names)
    }

    /// The numbers of all series at one place.
    fn tip_lines(&self, ui: &mut Ui, i: usize, axis: Axis, dark: bool) -> Vec<TipLine> {
        let decimals = self.decimals.unwrap_or(axis.decimals() + 1);
        let exact = |v: f32| {
            // Whole numbers need no digits after the point.
            let whole = self.decimals.is_none() && v.fract() == 0.0;
            format!("{}{}", number(v, if whole { 0 } else { decimals }), self.unit)
        };
        let words = ui.ctx.theme.words;
        let mut lines = Vec::new();
        for (n, s) in self.series.iter().enumerate() {
            let color = self.color_of(n, dark);
            if let Some(c) = s.candles.get(i).filter(|c| c.is_finite()) {
                let color =
                    if c.close >= c.open { ui.ctx.theme.success } else { ui.ctx.theme.danger };
                for (v, name) in [
                    (c.open, words.opened),
                    (c.high, words.highest),
                    (c.low, words.lowest),
                    (c.close, words.closed),
                ] {
                    lines.push(TipLine::new(ui, color, &exact(v), name));
                }
            } else if let Some(v) = s.values.get(i).copied().filter(|v| v.is_finite()) {
                let name = if self.series.len() > 1 { &*s.name } else { "" };
                lines.push(TipLine::new(ui, color, &exact(v), name));
            }
        }
        lines
    }

    /// Shows the numbers of one place beside the pointer.
    pub(super) fn tip(&self, ui: &mut Ui, id: Id, (plot, x): (Rect, f32), i: usize, axis: Axis) {
        let title = self.labels.get(i).copied().unwrap_or("");
        let dark = on_glass(&ui.ctx.theme).darkness > 0.5;
        let lines = self.tip_lines(ui, i, axis, dark);
        show_tip(ui, id, (plot, x), title, &lines);
    }

    /// What a screen reader reads: the last number and the limits of every series.
    pub(super) fn summary(&self, to: &str) -> String {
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
