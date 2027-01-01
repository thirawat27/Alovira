//! Several qualities of a thing around a center.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Motion, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use super::legend;
use crate::chart::usual_color;
use crate::util::{Text, medium, one_line};

/// Compares things by several qualities, each on a line of its own around a center.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Radar;
///
/// fn boats(ui: &mut Ui) {
///     let radar = Radar::new("Boats", &["Speed", "Room", "Price", "Weight", "Calm"], 10.0);
///     let radar = radar.series("Canoe", &[5.0, 9.0, 4.0, 3.0, 8.0]);
///     ui.add(radar.series("Kayak", &[9.0, 3.0, 6.0, 7.0, 4.0]));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Radar<'a, S> {
    name: Text<'a>,
    axes: &'a [S],
    most: f32,
    series: Vec<(Text<'a>, &'a [f32], Option<Color>)>,
    height: f32,
}

impl<'a, S: AsRef<str>> Radar<'a, S> {
    /// The names of the qualities, and the value at the outer edge. Zero is in the middle.
    pub fn new(name: impl Into<Text<'a>>, axes: &'a [S], most: f32) -> Self {
        let most = if most > 0.0 && most.is_finite() { most } else { 1.0 };
        Self { name: name.into(), axes, most, series: Vec::new(), height: 240.0 }
    }

    /// Adds a thing with a value for each quality.
    pub fn series(mut self, name: impl Into<Text<'a>>, values: &'a [f32]) -> Self {
        self.series.push((name.into(), values, None));
        self
    }

    /// Color of the last thing.
    pub fn tint(mut self, color: Color) -> Self {
        if let Some(series) = self.series.last_mut() {
            series.2 = Some(color);
        }
        self
    }

    /// Height in points, without the names of the things.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    /// How far out a value lies, from 0 to 1.
    fn part(&self, value: Option<&f32>) -> f32 {
        let part = value.copied().unwrap_or(0.0) / self.most;
        if part.is_finite() { part.clamp(0.0, 1.0) } else { 0.0 }
    }

    fn draw_web(&self, ui: &mut Ui, area: Rect, radius: f32, way: impl Fn(usize) -> Vec2) {
        /// Lines around the center.
        const LINES: usize = 4;
        let (n, center) = (self.axes.len(), area.center());
        let (line, ink) = (ui.surface.separator(), ui.surface.secondary());
        for (i, axis) in self.axes.iter().enumerate() {
            let mut painter = ui.painter();
            painter.line(center, center + way(i) * radius, 1.0, line);
            for step in 1..=LINES {
                let far = radius * step as f32 / LINES as f32;
                painter.line(center + way(i) * far, center + way((i + 1) % n) * far, 1.0, line);
            }
            // The name stands beyond the end, on the side where it leaves the web.
            let end = center + way(i) * (radius + 8.0);
            let side = way(i).x;
            let room = if side.abs() < 0.2 {
                0.5 * area.width()
            } else if side > 0.0 {
                area.max.x - end.x
            } else {
                end.x - area.min.x
            };
            let name = one_line(ui, axis.as_ref(), &medium(12.0), room);
            let across = 0.5 * (side / 0.2).clamp(-1.0, 1.0) - 0.5;
            let up = 0.5 * way(i).y - 0.5;
            let at = end + vec2(name.size.x * across, name.size.y * up);
            ui.painter().text(at, &name, ink);
        }
    }
}

impl<S: AsRef<str>> Widget for Radar<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("radar", &*self.name));
        let size = vec2(ui.available_width(), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let (n, dark) = (self.axes.len(), ui.surface.darkness > 0.5);
        let way = |i: usize| {
            let (sin, cos) = (TAU * i as f32 / n.max(1) as f32).sin_cos();
            vec2(sin, -cos)
        };
        // Names need room above, below and at both sides.
        let radius = (0.5 * size.y - 26.0).min(0.5 * size.x - 60.0).max(10.0);
        self.draw_web(ui, r.rect, radius, way);
        let center = r.rect.center();
        let mut names = Vec::new();
        for (i, (name, values, tint)) in self.series.iter().enumerate() {
            let color = tint.unwrap_or(usual_color(i, dark));
            names.push((&**name, color));
            let motion = Motion::new(0.5, 1.0);
            let ends: Vec<Vec2> = (0..n)
                .map(|axis| {
                    let part = self.part(values.get(axis));
                    center + way(axis) * radius * ui.ctx.animate(id.with((i, axis)), part, motion)
                })
                .collect();
            let mut painter = ui.painter();
            for (axis, end) in ends.iter().enumerate() {
                painter.line(*end, ends[(axis + 1) % n], 2.0, color);
            }
            for end in &ends {
                let dot = Rect::from_center_size(*end, Vec2::splat(6.0));
                painter.fill(dot, Corners::Capsule, color);
            }
        }
        legend(ui, &names);
        ui.describe(|| {
            let all = self.series.iter().map(|(name, values, _)| {
                let axes = self.axes.iter().zip(*values);
                let said: Vec<_> = axes.map(|(a, v)| format!("{} {v}", a.as_ref())).collect();
                format!("{name}: {}", said.join(", "))
            });
            let said = all.collect::<Vec<_>>().join("; ");
            AccessNode::new(id, Role::Image, r.rect, &*self.name).value(said)
        });
        r
    }
}
