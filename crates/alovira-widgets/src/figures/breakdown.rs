//! The parts of a whole.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Motion, Outline, Response, Sense, Ui, Widget, rect, vec2};

use crate::chart::usual_color;
use crate::navigate::flow;
use crate::util::{Text, fade, medium, one_line, with};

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
pub(super) struct Part<'a> {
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
pub(super) fn percent(share: f32) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
