//! Parts of parts as rings around each other.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Painter, Rect, Sense, Ui, Vec2, vec2};

use super::percent;
use crate::chart::usual_color;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, offer_hand, one_line, semibold};

/// A whole with parts that have parts again, as rings around each other: what lies in a part is outside of it. A
/// [`Treemap`](crate::Treemap) shows sizes better, this shows better what belongs to what.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Sunburst;
///
/// fn costs(ui: &mut Ui) {
///     let costs = Sunburst::new("Costs")
///         .part(0, "Home", 0.0)
///         .part(1, "Rent", 900.0)
///         .part(1, "Power", 120.0)
///         .part(0, "Food", 400.0);
///     costs.middle("1420").show(ui);
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Sunburst<'a> {
    name: Text<'a>,
    parts: Vec<Part<'a>>,
    middle: Text<'a>,
    size: f32,
}

#[derive(Clone, Debug)]
struct Part<'a> {
    name: Text<'a>,
    level: usize,
    value: f64,
    color: Option<Color>,
}

/// Where a part is, in turns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    from: f64,
    share: f64,
}

/// Draws a part of a ring with corners that are only a little round.
fn sector(
    painter: &mut Painter,
    center: Vec2,
    [inner, outer]: [f32; 2],
    [from, to]: [f32; 2],
    c: Color,
) {
    const GAP: f32 = 0.8;
    let corner = 3.0f32.min(0.25 * (outer - inner));
    let (first, last) = (inner + GAP + corner, outer - GAP - corner);
    if last <= first {
        return;
    }
    let steps = ((last - first) / corner).ceil().max(1.0);
    for i in 0..=steps as usize {
        let radius = first + (last - first) * i as f32 / steps;
        // The round ends and half of the gap belong to its own angle.
        let ends = (GAP + corner) / radius;
        let sweep = to - from - 2.0 * ends;
        if sweep > 0.0 {
            painter.arc(center, radius, 2.0 * corner, from + ends, sweep, [c; 2]);
        } else {
            // Too thin for round corners, so it only is as wide as it can be.
            let width = ((to - from) * radius - GAP).max(0.4);
            let way = vec2(f32::sin(0.5 * (from + to)), -f32::cos(0.5 * (from + to)));
            painter.line(center + way * first, center + way * last, width.min(2.0 * corner), c);
            return;
        }
    }
}

impl<'a> Sunburst<'a> {
    /// A whole without parts yet.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), parts: Vec::new(), middle: "".into(), size: 260.0 }
    }

    /// Adds a part. Those of level 0 are the inner ring, and one of level 1 lies in the last one of level 0, and
    /// so on. A part is at least as large as all that lies in it, so it may have the value 0.
    pub fn part(mut self, level: usize, name: impl Into<Text<'a>>, value: f32) -> Self {
        let value = if value.is_finite() { f64::from(value.max(0.0)) } else { 0.0 };
        // It cannot lie in a part that is not there.
        let level = level.min(self.parts.last().map_or(0, |p| p.level + 1));
        self.parts.push(Part { name: name.into(), level, value, color: None });
        self
    }

    /// Color of the last part. Those in it get it too.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(part) = self.parts.last_mut() {
            part.color = Some(color);
        }
        self
    }

    /// Text in the middle. While the pointer is on a part, that part has the place.
    pub fn middle(mut self, text: impl Into<Text<'a>>) -> Self {
        self.middle = text.into();
        self
    }

    /// Diameter in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(80.0);
        self
    }

    fn places(&self) -> Vec<Place> {
        // A part has the size of what is in it, if that is more.
        let mut sizes: Vec<f64> = self.parts.iter().map(|p| p.value).collect();
        let mut inside = vec![0.0; self.parts.iter().map(|p| p.level + 2).max().unwrap_or(1)];
        for (i, part) in self.parts.iter().enumerate().rev() {
            sizes[i] = sizes[i].max(std::mem::take(&mut inside[part.level + 1]));
            inside[part.level] += sizes[i];
        }
        let whole = inside[0];
        if whole <= 0.0 {
            return vec![Place::default(); self.parts.len()];
        }
        // Where the next part of each level begins.
        let mut next = vec![0.0; inside.len()];
        let mut places = Vec::with_capacity(sizes.len());
        for (part, size) in self.parts.iter().zip(sizes) {
            let (from, share) = (next[part.level], size / whole);
            places.push(Place { from, share });
            next[part.level] = from + share;
            next[part.level + 1] = from;
        }
        places
    }

    /// Shows it. Returns the index of the part that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui));
        }
        let id = ui.name(("sunburst", &*self.name));
        let d = self.size.min(ui.available_width().max(80.0));
        let r = ui.allocate_response(id, Vec2::splat(d), Sense::Click);
        ui.focusable(&r);
        let places = self.places();
        let levels = self.parts.iter().map(|p| p.level + 1).max().unwrap_or(1) as f32;
        let (center, outer) = (r.rect.center(), 0.5 * d);
        let hole = 0.34 * outer;
        let ring = (outer - hole) / levels;

        let way = r.pointer.filter(|_| r.hovered || r.clicked).map(|p| p - center);
        let under = way.and_then(|w| {
            let level = (w.length() - hole) / ring;
            let turn = f64::from((w.x.atan2(-w.y) / TAU).rem_euclid(1.0));
            let mut all = self.parts.iter().zip(&places);
            let hit = |(part, at): (&Part, &Place)| {
                part.level as f32 == level.floor() && (at.from..at.from + at.share).contains(&turn)
            };
            all.position(hit).filter(|_| level >= 0.0)
        });
        // The arrow keys go to the next part and the one before.
        let was: Option<usize> = ui.ctx.get(id);
        let mut at = under.or(was).filter(|i| *i < self.parts.len());
        if r.focused && !self.parts.is_empty() {
            let last = self.parts.len() - 1;
            while ui.ctx.input.take_key(Key::Right) || ui.ctx.input.take_key(Key::Down) {
                at = Some(at.map_or(0, |i| (i + 1).min(last)));
            }
            while ui.ctx.input.take_key(Key::Left) || ui.ctx.input.take_key(Key::Up) {
                at = Some(at.map_or(0, |i| i.saturating_sub(1)));
            }
        } else {
            at = under;
        }
        if at != was {
            ui.ctx.set(id, at);
            ui.ctx.request_repaint();
        }
        if under.is_some() {
            offer_hand(ui, &r);
        }

        let (dark, plain) = (ui.surface.darkness > 0.5, ui.ctx.theme.page_color());
        let mut given: Vec<Option<Color>> = Vec::new();
        let mut roots = 0;
        for (i, (part, place)) in self.parts.iter().zip(&places).enumerate() {
            given.truncate(part.level);
            let from_around = given.last().copied().flatten();
            let base = part.color.or(from_around).unwrap_or(usual_color(roots, dark));
            roots += usize::from(part.level == 0);
            given.push(Some(base));
            // Farther outside they are paler, and stay solid, as they are drawn in overlapping lines.
            let pale = base.lerp(plain, (0.16 * part.level as f32).min(0.6));
            let other = at.is_some_and(|a| a != i);
            let faded = fade(ui.ctx, id.with(("faded", i)), other);
            let color = pale.lerp(plain, 0.45 * faded);
            let inner = hole + ring * part.level as f32;
            let [a, b] = [place.from, place.from + place.share].map(|t| t as f32 * TAU);
            sector(&mut ui.painter(), center, [inner, inner + ring], [a, b], color);
        }
        self.show_middle(ui, center, hole, at.map(|i| (i, places[i].share)));
        ui.focus_ring(id, r.rect.expand(2.0), 0.5 * d);
        ui.describe(|| {
            let parts = self.parts.iter().zip(&places);
            let said: Vec<_> =
                parts.map(|(p, at)| format!("{} {}", p.name, percent(at.share as f32))).collect();
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said.join(", "))
        });
        if let Some(i) = under {
            let share = percent(places[i].share as f32);
            tooltip(ui, &r, &format!("{} {share}", self.parts[i].name));
        }
        // A click beside the parts means none of them, whichever one the keys went to.
        if r.released { under } else { at }.filter(|_| r.clicked)
    }

    fn show_middle(&self, ui: &mut Ui, center: Vec2, hole: f32, at: Option<(usize, f64)>) {
        let room = 1.5 * hole;
        let size = (0.34 * hole).clamp(11.0, 24.0);
        let (text, name) = match at {
            Some((i, share)) => (percent(share as f32), &*self.parts[i].name),
            None => (self.middle.to_string(), ""),
        };
        let text = one_line(ui, &text, &semibold(size), room);
        let name = one_line(ui, name, &semibold((0.55 * size).max(10.0)), room);
        let (ink, soft) = (ui.surface.text(), ui.surface.secondary());
        let lift = if at.is_some() { 0.5 * name.size.y } else { 0.0 };
        let mut painter = ui.painter();
        let place = Rect::from_center_size(center - vec2(0.0, lift), Vec2::splat(room));
        painter.text_centered(place, &text, ink, 1.0);
        if at.is_some() {
            let below = vec2(0.0, 0.5 * text.size.y + 1.0);
            let place = Rect::from_center_size(center + below, Vec2::splat(room));
            painter.text_centered(place, &name, soft, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_lie_in_what_is_around_them() {
        let s = Sunburst::new("")
            .part(0, "a", 0.0)
            .part(1, "b", 2.0)
            .part(1, "c", 1.0)
            .part(2, "d", 0.5)
            .part(0, "e", 1.0)
            .part(7, "f", f32::NAN);
        let got: Vec<_> = s.places().iter().map(|p| (p.from, p.share)).collect();
        assert_eq!(
            got,
            [(0.0, 0.75), (0.0, 0.5), (0.5, 0.25), (0.5, 0.125), (0.75, 0.25), (0.75, 0.0)]
        );
        assert_eq!(s.parts[5].level, 1);
        assert!(Sunburst::new("").places().is_empty());
        assert_eq!(Sunburst::new("").part(0, "", 0.0).places(), [Place::default()]);
    }
}
