//! Words over a page that tell whose it is.

use std::f32::consts::PI;

use alovira_core::paint::Op;
use alovira_core::{Color, Placed, Rect, TextStyle, Ui, Vec2, vec2};

use crate::util::{Text, semibold};

/// Pale words all over something, such as "Draft" or the name of the reader. Clicks go through it.
///
/// It only marks what is shown. It does not keep anyone from taking a picture without it.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Watermark, Widgets};
///
/// fn page(ui: &mut Ui) {
///     Watermark::new("Draft").show(ui, |ui| {
///         ui.heading("Report");
///         ui.label("Nobody has read this yet.");
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Watermark<'a> {
    text: Text<'a>,
    size: f32,
    gap: Vec2,
    angle: f32,
    color: Option<Color>,
}

/// Where the words begin that are seen, so that they cover an area when they are turned by an angle.
fn places(area: Rect, seen: Rect, words: Vec2, gap: Vec2, angle: f32) -> Vec<Vec2> {
    /// More would only be slow, not more to see.
    const MOST: f32 = 60.0;
    let seen = area.intersect(seen);
    if seen.width() <= 0.0 || seen.height() <= 0.0 || words.x <= 0.0 {
        return Vec::new();
    }
    let step = (words + gap).max(Vec2::splat(8.0));
    let (along, down) = (vec2(angle.cos(), angle.sin()), vec2(-angle.sin(), angle.cos()));
    // What is turned reaches this far from its middle.
    let far = 0.5 * seen.size().length();
    let from_middle = seen.center() - area.center();
    // The words keep their places while the area is scrolled.
    let near = |way: Vec2, words: f32, step: f32| {
        let middle = (from_middle.x * way.x + from_middle.y * way.y) / step;
        let count = ((far + 0.5 * words) / step).ceil().min(MOST);
        (middle - count).floor() as i32..=(middle + count).ceil() as i32
    };
    let (rows, columns) = (near(down, words.y, step.y), near(along, words.x, step.x));
    let mut out = Vec::new();
    for row in rows {
        // Every other line is moved, or the words would stand in columns.
        let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
        for column in columns.clone() {
            let x = (column as f32 + shift) * step.x - 0.5 * words.x;
            let y = row as f32 * step.y - 0.5 * words.y;
            let at = area.center() + along * x + down * y;
            let middle = at + along * (0.5 * words.x) + down * (0.5 * words.y);
            let reach = 0.5 * words.length();
            if seen.expand(reach).contains(middle) {
                out.push(at);
            }
        }
    }
    out
}

impl<'a> Watermark<'a> {
    /// The words.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self { text: text.into(), size: 18.0, gap: vec2(72.0, 64.0), angle: -PI / 8.0, color: None }
    }

    /// Size of the letters in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(6.0, 200.0);
        self
    }

    /// Space between the words, beside and below them.
    pub fn gap(mut self, x: f32, y: f32) -> Self {
        self.gap = vec2(x.max(0.0), y.max(0.0));
        self
    }

    /// How far the words are turned clockwise, in radians.
    pub fn angle(mut self, angle: f32) -> Self {
        self.angle = if angle.is_finite() { angle } else { 0.0 };
        self
    }

    /// Another color than a pale one of the text.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Shows something with the words over it.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let width = ui.available_width();
        let placed = ui.column(width, content);
        let style: TextStyle = semibold(self.size).max_lines(1);
        let layout = ui.layout_text(&self.text, &style, None);
        let color = self.color.unwrap_or(ui.surface.text().fade(0.1));
        let mut painter = ui.painter().clipped(placed.rect);
        let seen = placed.rect.intersect(painter.clip());
        for origin in places(placed.rect, seen, layout.size, self.gap, self.angle) {
            let layout = layout.clone();
            painter.add(Op::Text { origin, layout, color, scale: 1.0, angle: self.angle });
        }
        placed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::rect;

    #[test]
    fn words_reach_into_every_corner() {
        let area = rect(20.0, 10.0, 500.0, 300.0);
        for angle in [0.0, -0.4, 1.2] {
            let all = places(area, area, vec2(80.0, 20.0), vec2(40.0, 40.0), angle);
            for corner in [area.min, area.max, vec2(area.min.x, area.max.y)] {
                let near = all.iter().map(|p| (*p - corner).length()).fold(f32::MAX, f32::min);
                assert!(near < 160.0, "{angle}: {near}");
            }
        }
        let none = rect(0.0, 0.0, 0.0, 9.0);
        assert!(places(none, none, vec2(9.0, 9.0), Vec2::ZERO, 0.0).is_empty());
        let huge = rect(0.0, 0.0, 1e6, 1e6);
        let many = places(huge, huge, vec2(9.0, 9.0), Vec2::ZERO, 0.0);
        assert!(many.len() < 20_000);
    }
}
