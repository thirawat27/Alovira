//! The parts of a whole.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Id, Motion, Outline, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::chart::usual_color;
use crate::navigate::flow;
use crate::util::{Text, fade, medium, one_line, semibold, with};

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
///
/// // The same as a ring.
/// fn disk(ui: &mut Ui) {
///     let disk = Breakdown::new("Disk").part("Photos", 120.0).part("Music", 64.0);
///     ui.add(disk.ring(140.0).middle("184 GB"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Breakdown<'a> {
    name: Text<'a>,
    parts: Vec<Part<'a>>,
    height: f32,
    ring: Option<f32>,
    middle: Text<'a>,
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
        Self { name: name.into(), parts: Vec::new(), height: 12.0, ring: None, middle: "".into() }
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

    /// Shows a ring with this diameter in points instead of the bar. The names are beside it where
    /// there is room for them.
    pub fn ring(mut self, diameter: f32) -> Self {
        self.ring = Some(diameter.max(32.0));
        self
    }

    /// Text in the middle of the ring, such as the sum. While the pointer is on a part, that part
    /// has the place.
    pub fn middle(mut self, text: impl Into<Text<'a>>) -> Self {
        self.middle = text.into();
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

/// Where parts with these shares begin on a ring, and how far they go, in turns. Each that is there
/// has at least a `least` part of the ring, so that its round ends have room.
fn turns(shares: impl Iterator<Item = f32> + Clone, least: f32) -> Vec<(f32, f32)> {
    let there = shares.clone().filter(|s| *s > 0.0);
    // What the small ones have too much is taken from the others.
    let small = there.clone().filter(|s| *s <= least).count() as f32;
    let large: f32 = there.filter(|s| *s > least).sum();
    let rest = 1.0 - small * least;
    let mut at = 0.0;
    let turn = |share: f32| {
        let part = match share {
            s if s <= 0.0 => 0.0,
            s if s <= least => least,
            // Without room for all of them, they overlap as much as they have to.
            s => (s / large * rest).max(least),
        };
        at += part;
        (at - part, part)
    };
    shares.map(turn).collect()
}

/// A share as text. One that is there is never written as none. Two halves of a percent do not
/// both grow, or the sum would be more than the whole.
pub(super) fn percent(share: f32) -> String {
    let whole = (100.0 * share).round_ties_even();
    if whole == 0.0 && share > 0.0 { "<1%".into() } else { format!("{whole}%") }
}

impl Breakdown<'_> {
    /// Draws the ring with a share and a color for each part, and `text` in its middle. Returns the
    /// part that the pointer is on.
    fn draw_ring(ui: &mut Ui, r: &Response, looks: &[(f32, Color)], text: &str) -> Option<usize> {
        /// Between the round ends of two parts.
        const GAP: f32 = 2.5;
        let (center, d, s) = (r.rect.center(), r.rect.width(), ui.surface);
        let width = 0.13 * d;
        let ring = 0.5 * (d - width);
        let ends = (width + GAP) / (TAU * ring);
        let turns = turns(looks.iter().map(|l| l.0), ends);
        let alone = looks.iter().filter(|l| l.0 > 0.0).count() == 1;
        let way = r.pointer.filter(|_| r.hovered).map(|p| p - center);
        let way = way.filter(|w| (w.length() - ring).abs() <= 0.5 * width + GAP);
        let pointer = way.map(|w| (w.x.atan2(-w.y) / TAU).rem_euclid(1.0));

        let mut painter = ui.painter();
        if looks.iter().all(|l| l.0 <= 0.0) {
            painter.arc(center, ring, width, 0.0, TAU, [s.fill(); 2]);
        }
        let mut under = None;
        for (i, ((from, part), (share, color))) in turns.into_iter().zip(looks).enumerate() {
            if *share <= 0.0 {
                continue;
            }
            let gap = if alone { 0.0 } else { ends };
            // The round ends lie outside of what an arc is long.
            let sweep = (TAU * (part - gap)).max(0.001);
            painter.arc(center, ring, width, TAU * (from + 0.5 * gap), sweep, [*color; 2]);
            if pointer.is_some_and(|p| (from..from + part).contains(&p)) {
                under = Some(i);
            }
        }
        let inside = Rect::from_center_size(center, Vec2::splat(1.4 * (ring - width)));
        let size = (0.15 * d).clamp(11.0, 30.0);
        let text = one_line(ui, text, &semibold(size), inside.width());
        ui.painter().text_centered(inside, &text, s.text(), 1.0);
        under
    }

    /// Shows the names of the parts with their colors. Returns the place of them, and the one that
    /// the pointer is on.
    fn show_names(
        &self,
        ui: &mut Ui,
        id: Id,
        shares: &[f32],
        looks: &[(f32, Color)],
    ) -> (Rect, Option<usize>) {
        const DOT: f32 = 9.0;
        let mut under = None;
        let place = flow(ui, self.parts.len(), |ui, i| {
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
        (place, under)
    }

    /// Shows the ring with the names beside or below it.
    fn show_ring(
        &self,
        ui: &mut Ui,
        id: Id,
        (shares, looks): (&[f32], &[(f32, Color)]),
        was_under: Option<usize>,
    ) -> (Response, Rect, Option<usize>) {
        const GAP: f32 = 20.0;
        /// Room that names need beside it.
        const NAMES: f32 = 130.0;
        let width = ui.available_width();
        let d = self.ring.unwrap_or_default().min(width.max(32.0));
        let part = was_under.and_then(|i| shares.get(i)).map(|share| percent(*share));
        let text = part.as_deref().unwrap_or(&self.middle);
        let ring = |ui: &mut Ui| {
            let r = ui.allocate_response(id, Vec2::splat(d), Sense::Hover);
            let under = Self::draw_ring(ui, &r, looks, text);
            (r, under)
        };
        if width < d + GAP + NAMES {
            let (r, under) = ring(ui);
            let (names, named) = self.show_names(ui, id, shares, looks);
            return (r, names, named.or(under));
        }
        ui.row(|ui| {
            ui.spacing = GAP;
            let (r, under) = ring(ui);
            let names = ui.column(width - d - GAP, |ui| {
                ui.spacing = 8.0;
                self.show_names(ui, id, shares, looks)
            });
            let (names, named) = names.inner;
            (r, names, named.or(under))
        })
        .inner
    }
}

impl Widget for Breakdown<'_> {
    fn show(self, ui: &mut Ui) -> Response {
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

        let (r, names, under) = if self.ring.is_some() {
            self.show_ring(ui, id, (&shares, &looks), was_under)
        } else {
            let size = vec2(ui.available_width(), self.height);
            let r = ui.allocate_response(id, size, Sense::Hover);
            let under = Self::draw(ui, &r, &looks);
            let (names, named) = self.show_names(ui, id, &shares, &looks);
            (r, names, named.or(under))
        };
        ui.describe(|| {
            let parts = self.parts.iter().zip(&shares);
            let said: Vec<_> = parts.map(|(p, s)| format!("{} {}", p.name, percent(*s))).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(", "))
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

    #[test]
    fn small_parts_of_a_ring_keep_room_for_their_ends() {
        let of = |shares: &[f32], least| turns(shares.iter().copied(), least);
        assert_eq!(of(&[0.5, 0.0, 0.5], 0.1), [(0.0, 0.5), (0.5, 0.0), (0.5, 0.5)]);
        let parts = of(&[0.01, 0.89, 0.1], 0.1);
        assert_eq!(parts[0], (0.0, 0.1));
        let sum: f32 = parts.iter().map(|p| p.1).sum();
        assert!((sum - 1.0).abs() < 1e-5 && parts.iter().all(|p| p.1 >= 0.1), "{parts:?}");
        assert_eq!(of(&[0.0, 0.0], 0.1), [(0.0, 0.0); 2]);
        assert!(of(&[0.1; 10], 0.3).iter().all(|p| p.1 >= 0.29 && p.0.is_finite()));
    }
}
