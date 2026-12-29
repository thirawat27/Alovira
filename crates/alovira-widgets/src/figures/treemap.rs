//! Areas that are as large as what they stand for.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Motion, Rect, Sense, Ui, rect, vec2};

use crate::chart::usual_color;
use crate::util::{Text, fade, medium, offer_hand, one_line, semibold};

/// The parts of a whole as areas that together fill a rectangle, for many parts of very different sizes.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Treemap;
///
/// fn disk(ui: &mut Ui) {
///     let disk = Treemap::new("Disk").part("Films", 82.0).part("Photos", 41.0).part("Mail", 3.0);
///     if let Some(part) = disk.height(260.0).show(ui) {
///         println!("{part} was clicked");
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Treemap<'a> {
    name: Text<'a>,
    parts: Vec<(Text<'a>, f32, Option<Color>)>,
    height: f32,
}

/// Divides an area among shares that are in order, the largest first. Each strip gets as many as keep
/// them close to squares.
fn squares(shares: &[f64], area: Rect) -> Vec<Rect> {
    let mut out = Vec::with_capacity(shares.len());
    let (mut rest, mut left) = (area, shares);
    while !left.is_empty() {
        let sum: f64 = left.iter().sum();
        let (w, h) = (f64::from(rest.width()), f64::from(rest.height()));
        if sum <= 0.0 || w <= 0.0 || h <= 0.0 {
            out.extend(left.iter().map(|_| rect(rest.min.x, rest.min.y, 0.0, 0.0)));
            break;
        }
        let short = w.min(h);
        // How far the worst of the first `n` is from a square.
        let worst = |n: usize| {
            let strip: f64 = left[..n].iter().sum::<f64>() / sum * w * h;
            let deep = strip / short;
            let long = |s: &f64| s / sum * w * h / deep;
            let far = left[..n].iter().map(|s| (long(s) / deep).max(deep / long(s)));
            far.fold(0.0, f64::max)
        };
        let mut n = 1;
        while n < left.len() && worst(n + 1) <= worst(n) {
            n += 1;
        }
        let strip: f64 = left[..n].iter().sum();
        let deep = (strip / sum * w.max(h)) as f32;
        let mut at = 0.0f32;
        for share in &left[..n] {
            let long = (share / strip * short) as f32;
            out.push(if w >= h {
                rect(rest.min.x, rest.min.y + at, deep, long)
            } else {
                rect(rest.min.x + at, rest.min.y, long, deep)
            });
            at += long;
        }
        if w >= h {
            rest.min.x = (rest.min.x + deep).min(rest.max.x);
        } else {
            rest.min.y = (rest.min.y + deep).min(rest.max.y);
        }
        left = &left[n..];
    }
    out
}

impl<'a> Treemap<'a> {
    /// A whole without parts yet.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), parts: Vec::new(), height: 220.0 }
    }

    /// Adds a part. Only the sum of the values counts.
    pub fn part(mut self, name: impl Into<Text<'a>>, value: f32) -> Self {
        let value = if value.is_finite() { value.max(0.0) } else { 0.0 };
        self.parts.push((name.into(), value, None));
        self
    }

    /// Color of the last part.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(part) = self.parts.last_mut() {
            part.2 = Some(color);
        }
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(20.0);
        self
    }

    /// Shows it. Returns the index of the part that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let id = ui.name(("treemap", &*self.name));
        let area = ui.allocate(vec2(ui.available_width(), self.height));
        let whole: f64 = self.parts.iter().map(|p| f64::from(p.1)).sum();
        let mut order: Vec<usize> =
            (0..self.parts.len()).filter(|i| self.parts[*i].1 > 0.0).collect();
        order.sort_by(|a, b| self.parts[*b].1.total_cmp(&self.parts[*a].1));
        let shares: Vec<f64> = order.iter().map(|i| f64::from(self.parts[*i].1) / whole).collect();
        ui.describe(|| AccessNode::new(id, Role::Group, area, &*self.name));
        let dark = ui.surface.darkness > 0.5;
        let mut clicked = None;
        for ((i, place), share) in order.iter().zip(squares(&shares, area)).zip(&shares) {
            let (name, _, tint) = &self.parts[*i];
            let own = id.with(*i);
            let place = ui.ctx.animate_rect(own.with("place"), place, Motion::SMOOTH);
            let color = tint.unwrap_or(usual_color(*i, dark));
            if self.show_part(ui, own, place, (name, *share as f32, color)) {
                clicked = Some(*i);
            }
        }
        clicked
    }

    /// Returns whether it was clicked.
    fn show_part(
        &self,
        ui: &mut Ui,
        id: alovira_core::Id,
        place: Rect,
        (name, share, color): (&str, f32, Color),
    ) -> bool {
        let tile = place.shrink((0.02 * place.width().min(place.height())).min(1.5));
        let r = ui.interact(id, tile, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let corners = ui.ctx.theme.corners(8.0, tile.size());
        let ink = color.contrasting();
        ui.painter().fill(tile, corners, color.lerp(ink, 0.1 * hover));
        let share = super::percent(share);
        // Only what can be read. The tooltip has the rest.
        let room = tile.width() - 16.0;
        if room > 30.0 && tile.height() > 24.0 {
            let title = one_line(ui, name, &semibold(13.0), room);
            let at = tile.min + vec2(8.0, 6.0);
            ui.painter().text(at, &title, ink);
            if tile.height() > 44.0 {
                let share = one_line(ui, &share, &medium(12.0), room);
                ui.painter().text(at + vec2(0.0, title.size.y), &share, ink);
            }
        }
        crate::tooltip::tooltip(ui, &r, &format!("{name} {share}"));
        ui.focus_ring(id, tile, corners);
        ui.describe(|| AccessNode::new(id, Role::Button, tile, name).value(share));
        r.clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_are_as_large_as_their_shares() {
        let area = rect(10.0, 20.0, 300.0, 200.0);
        let shares = [0.4, 0.25, 0.15, 0.1, 0.06, 0.04];
        let places = squares(&shares, area);
        for (place, share) in places.iter().zip(shares) {
            let got = place.width() * place.height() / (300.0 * 200.0);
            assert!((got - share as f32).abs() < 1e-3, "{got} {share}");
            assert!(area.expand(0.1).contains_rect(*place), "{place:?}");
            let far = place.width() / place.height();
            assert!((0.2..5.0).contains(&far), "{place:?} is close to a square");
        }
        for (i, a) in places.iter().enumerate() {
            assert!(places[..i].iter().all(|b| !a.shrink(0.1).intersects(b.shrink(0.1))));
        }
        assert_eq!(squares(&[1.0], rect(0.0, 0.0, 0.0, 50.0)).len(), 1);
        assert!(squares(&[], area).is_empty());
    }
}
