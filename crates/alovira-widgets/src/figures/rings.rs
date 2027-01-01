//! Rings inside each other.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Motion, Response, Sense, Ui, Vec2, Widget};

use crate::chart::usual_color;
use crate::util::Text;

/// Several goals as rings inside each other, the first one outside.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::Rings;
///
/// fn day(ui: &mut Ui) {
///     let day = Rings::new("Today").ring("Steps", 0.7).tint(Color::RED).ring("Water", 0.4);
///     ui.add(day.diameter(120.0));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Rings<'a> {
    name: Text<'a>,
    rings: Vec<(Text<'a>, f32, Option<Color>)>,
    diameter: f32,
}

impl<'a> Rings<'a> {
    /// Without a ring yet. The names are what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), rings: Vec::new(), diameter: 96.0 }
    }

    /// Adds a ring that is full at 1.
    pub fn ring(mut self, name: impl Into<Text<'a>>, value: f32) -> Self {
        let value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
        self.rings.push((name.into(), value, None));
        self
    }

    /// Color of the last ring.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(ring) = self.rings.last_mut() {
            ring.2 = Some(color);
        }
        self
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(24.0);
        self
    }
}

impl Widget for Rings<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("rings", &*self.name));
        let r = ui.allocate_response(id, Vec2::splat(self.diameter), Sense::Hover);
        let dark = ui.surface.darkness > 0.5;
        // The middle stays free, however many there are.
        let width = (0.4 * self.diameter / self.rings.len().max(3) as f32).min(14.0);
        let gap = 0.18 * width;
        for (i, (_, value, tint)) in self.rings.iter().enumerate() {
            let v = ui.ctx.animate(id.with(i), *value, Motion::new(0.6, 1.0)).clamp(0.0, 1.0);
            let color = tint.unwrap_or(usual_color(i, dark));
            let radius = 0.5 * (self.diameter - width) - (width + gap) * i as f32;
            let mut painter = ui.painter();
            painter.arc(r.rect.center(), radius, width, 0.0, TAU, [color.fade(0.2); 2]);
            if v > 0.002 {
                let ends = [color, color.lerp(Color::WHITE, 0.22)];
                painter.arc(r.rect.center(), radius, width, 0.0, TAU * v, ends);
            }
        }
        ui.describe(|| {
            let said = self.rings.iter().map(|(n, v, _)| format!("{n} {}", super::percent(*v)));
            let said = said.collect::<Vec<_>>().join(", ");
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said)
        });
        r
    }
}
