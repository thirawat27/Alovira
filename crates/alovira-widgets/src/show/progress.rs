//! How far something is: a bar, a ring, and a spinner for what takes nobody knows how long.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Motion, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::util::{Text, one_line, semibold};

/// A bar that fills from left to right.
#[must_use = "it only appears with `ui.add`"]
pub struct Progress<'a> {
    name: Text<'a>,
    value: f32,
    height: f32,
    width: Option<f32>,
    tint: Option<Color>,
    track: Option<Color>,
}

impl<'a> Progress<'a> {
    /// Progress from 0 to 1. The name is only read by screen readers.
    pub fn new(name: impl Into<Text<'a>>, value: f32) -> Self {
        let value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
        Self { name: name.into(), value, height: 6.0, width: None, tint: None, track: None }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Width in points. Otherwise it fills the space, up to 460.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Color of the filled part.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Color of the empty part.
    pub fn track(mut self, color: Color) -> Self {
        self.track = Some(color);
        self
    }
}

impl Widget for Progress<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("progress", &*self.name));
        let width = self.width.unwrap_or(ui.available_width().clamp(60.0, 460.0));
        let r = ui.allocate_response(id, vec2(width, self.height), Sense::Hover);
        let v = ui.ctx.animate(id.with("value"), self.value, Motion::new(0.5, 1.0));
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let track = self.track.unwrap_or(ui.surface.strong_fill());
        let corners = ui.ctx.theme.pill(r.rect.size());
        let mut painter = ui.painter();
        painter.fill(r.rect, corners, track);
        if v > 0.0005 {
            let w = r.rect.width() * v;
            // A short bar shrinks to a dot instead of squeezing its round ends.
            let h = self.height.min(w.max(self.height * 0.5));
            let at = vec2(r.rect.min.x, r.rect.center().y - h * 0.5);
            painter.fill(Rect::from_min_size(at, vec2(w.max(h), h)), corners, tint);
        }
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Progress, r.rect, self.name);
            node.number(self.value.into(), 0.0, 1.0, 0.01)
        });
        r
    }
}

/// A ring that fills clockwise, with a short label in the middle.
#[must_use = "it only appears with `ui.add`"]
pub struct Gauge<'a> {
    label: Text<'a>,
    value: f32,
    diameter: f32,
    tint: Option<Color>,
    thickness: Option<f32>,
    font: Option<f32>,
    padding: Option<f32>,
}

impl<'a> Gauge<'a> {
    /// A value from 0 to 1 and its label.
    pub fn new(label: impl Into<Text<'a>>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 },
            diameter: 64.0,
            tint: None,
            thickness: None,
            font: None,
            padding: None,
        }
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(4.0);
        self
    }

    /// Color of the ring, instead of [`Theme::success`](alovira_core::Theme::success).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Thickness of the ring.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    /// Largest font size of the label.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font = Some(size);
        self
    }

    /// Space between the label and the ring.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }
}

impl Widget for Gauge<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name("gauge");
        let (d, radius) = (self.diameter, self.diameter * 0.5);
        let r = ui.allocate_response(id, Vec2::splat(d), Sense::Hover);
        let v = ui.ctx.animate(id.with("value"), self.value, Motion::new(0.6, 0.85));
        let w = self.thickness.unwrap_or(0.11 * d).clamp(1.0, (0.6 * radius).max(1.0));
        let middle = radius - w * 0.5;
        let s = ui.surface;

        let size = self.font.unwrap_or(0.22 * d);
        let mut label = ui.layout_text(&self.label, &semibold(size), None);
        let room = (radius - w - self.padding.unwrap_or(0.09 * d)).max(1.0);
        let half = vec2(label.size.x, 0.74 * label.size.y).length() * 0.5;
        if half > room {
            let smaller = (size * room / half * 2.0).floor() * 0.5;
            label = one_line(ui, &self.label, &semibold(smaller.max(7.0)), 2.0 * room);
        }

        let tint = self.tint.unwrap_or(ui.ctx.theme.success);
        let mut painter = ui.painter();
        let center = r.rect.center();
        painter.arc(center, middle, w, 0.0, TAU, [s.fill(); 2]);
        if v > 0.001 {
            // The round ends never meet, so a full ring still shows where it starts.
            let sweep = (TAU * v).min(TAU - 0.35 * w / middle);
            let colors = [tint.lerp(Color::WHITE, 0.2), tint];
            painter.arc(center, middle, w, 0.0, sweep, colors);
        }
        painter.text_centered(r.rect, &label, s.text(), 1.0);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Meter, r.rect, self.label);
            node.number(self.value.into(), 0.0, 1.0, 0.01)
        });
        r
    }
}

/// Shows that something is going on.
#[derive(Clone, Copy, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Spinner {
    diameter: f32,
    tint: Option<Color>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// One that is 24 points large, in the color of the text.
    pub const fn new() -> Self {
        Self { diameter: 24.0, tint: None }
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(4.0);
        self
    }

    /// Color of the spokes.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

impl Widget for Spinner {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let ink = self.tint.unwrap_or(ui.surface.text());
        spinner(ui, self.diameter, ink)
    }
}

pub(super) fn spinner(ui: &mut Ui, diameter: f32, ink: Color) -> Response {
    const SPOKES: usize = 8;
    let id = ui.name("spinner");
    let r = ui.allocate_response(id, Vec2::splat(diameter), Sense::Hover);
    let head = (ui.ctx.time() * 1.1).fract() as f32;
    let (c, radius) = (r.rect.center(), diameter * 0.5);
    let mut painter = ui.painter();
    for i in 0..SPOKES {
        let at = i as f32 / SPOKES as f32;
        let age = (head - at).rem_euclid(1.0);
        let (sin, cos) = (at * TAU).sin_cos();
        let way = vec2(sin, -cos) * radius;
        let color = ink.fade(0.12 + 0.62 * (1.0 - age).powf(1.8));
        painter.line(c + way * 0.46, c + way * 0.86, 0.1 * diameter, color);
    }
    if !r.rect.intersect(ui.clip()).is_empty() {
        ui.ctx.request_repaint();
    }
    r
}
