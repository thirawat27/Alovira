//! Editors for the motion and the colors of a design.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Icon, Id, Paint, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::color::ColorPicker;
use crate::numbers::steps;
use crate::util::{Text, changed, fade, offer_hand};
use crate::window::corner_button;

/// How fast something moves on its way, as a curve with two handles, like `cubic-bezier` of web pages: from
/// the lower left corner to the upper right one.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::CurveEditor;
///
/// fn motion(ui: &mut Ui, curve: &mut [f32; 4], time: f32) -> f32 {
///     ui.add(CurveEditor::new("Motion", curve));
///     CurveEditor::value_at(curve, time)
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct CurveEditor<'a> {
    name: Text<'a>,
    curve: &'a mut [f32; 4],
    size: f32,
}

/// How far a handle may be above and below the ends.
const BEYOND: f32 = 0.5;

/// A number of the curve that is usable, whatever the program has given.
fn sound(curve: [f32; 4]) -> [f32; 4] {
    let mut out = curve;
    for (i, v) in out.iter_mut().enumerate() {
        let (low, high) = if i % 2 == 0 { (0.0, 1.0) } else { (-BEYOND, 1.0 + BEYOND) };
        *v = if v.is_finite() { v.clamp(low, high) } else { 0.5 };
    }
    out
}

/// One coordinate of the curve at a place `t` along it.
fn along(a: f32, b: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
}

impl<'a> CurveEditor<'a> {
    /// A curve by its two handles: x and y of the first one, and x and y of the second one.
    pub fn new(name: impl Into<Text<'a>>, curve: &'a mut [f32; 4]) -> Self {
        Self { name: name.into(), curve, size: 180.0 }
    }

    /// Width in points. It is a third higher, so that the curve may go beyond its ends.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(60.0);
        self
    }

    /// How far something is that moves by this curve, after a part of its time from 0 to 1.
    pub fn value_at(curve: &[f32; 4], time: f32) -> f32 {
        let [x1, y1, x2, y2] = sound(*curve);
        let time = if time.is_nan() { 0.0 } else { time.clamp(0.0, 1.0) };
        if time == 0.0 || time == 1.0 {
            return time;
        }
        // The time only grows along the curve, so halves of the way lead to the place.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..24 {
            let t = 0.5 * (low + high);
            if along(x1, x2, t) < time { low = t } else { high = t }
        }
        along(y1, y2, 0.5 * (low + high))
    }
}

impl Widget for CurveEditor<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const LINES: usize = 40;
        const HANDLE: f32 = 14.0;
        let id = ui.name(("curve", &*self.name));
        let before = *self.curve;
        let mut c = sound(before);
        let width = self.size.min(ui.available_width().max(60.0));
        let r = ui.allocate_response(id, vec2(width, width * 4.0 / 3.0), Sense::Hover);
        let corners = ui.ctx.theme.corners(12.0, r.rect.size());
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        ui.painter().fill(r.rect, corners, s.fill());
        // Room for handles that stand at an edge.
        let field = r.rect.shrink(0.5 * HANDLE + 2.0);
        let tall = field.height() / (1.0 + 2.0 * BEYOND);
        let at = |x: f32, y: f32| {
            vec2(field.min.x + field.width() * x, field.max.y - tall * (y + BEYOND))
        };
        let mut held = [0.0; 2];
        for i in 0..2 {
            let own = id.with(i);
            let place =
                Rect::from_center_size(at(c[2 * i], c[2 * i + 1]), Vec2::splat(2.0 * HANDLE));
            let h = ui.interact(own, place, Sense::Drag);
            ui.focusable(&h);
            offer_hand(ui, &h);
            if let Some(p) = h.pointer.filter(|_| h.held && h.delta != Vec2::ZERO) {
                c[2 * i] = (p.x - field.min.x) / field.width();
                c[2 * i + 1] = (field.max.y - p.y) / tall - BEYOND;
            }
            if h.focused {
                c[2 * i] += 0.02 * steps(ui, [Key::Right, Key::Left]) as f32;
                c[2 * i + 1] += 0.02 * steps(ui, [Key::Up, Key::Down]) as f32;
            }
            c = sound(c);
            held[i] = fade(ui.ctx, own.with("held"), h.hovered || h.held);
        }
        let ends = [at(0.0, 0.0), at(1.0, 1.0)];
        let mut painter = ui.painter();
        for end in ends {
            let line = rect(field.min.x, end.y - 0.5, field.width(), 1.0);
            painter.fill(line, Corners::Sharp, s.separator());
        }
        let point = |i: usize| {
            let t = i as f32 / LINES as f32;
            at(along(c[0], c[2], t), along(c[1], c[3], t))
        };
        for i in 0..LINES {
            painter.line(point(i), point(i + 1), 2.5, s.text());
        }
        for i in 0..2 {
            let center = at(c[2 * i], c[2 * i + 1]);
            painter.line(ends[i], center, 1.5, accent.alpha(0.7));
            let dot = Rect::from_center_size(center, Vec2::splat(HANDLE + 3.0 * held[i]));
            painter.fill(dot, Corners::Capsule, accent);
        }
        for i in 0..2 {
            let center = at(c[2 * i], c[2 * i + 1]);
            let place = Rect::from_center_size(center, Vec2::splat(HANDLE + 4.0));
            let own = id.with(i);
            ui.focus_ring(own, place, Corners::Capsule);
            ui.describe(|| {
                let node =
                    AccessNode::new(own, Role::Slider, place, format!("{} {}", self.name, i + 1));
                node.value(format!("{:.2}, {:.2}", c[2 * i], c[2 * i + 1]))
            });
        }
        let new = c != before;
        if new {
            *self.curve = c;
            ui.ctx.request_repaint();
        }
        changed(r, new)
    }
}

/// Colors that blend into each other along a line. A click on the bar adds one, the handles below it are
/// dragged, and Delete takes the chosen one away.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::GradientEditor;
///
/// fn sky(ui: &mut Ui, sky: &mut Vec<(f32, Color)>) {
///     if ui.add(GradientEditor::new("Sky", sky)).changed {
///         let noon = GradientEditor::color_at(sky, 0.5);
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct GradientEditor<'a> {
    name: Text<'a>,
    stops: &'a mut Vec<(f32, Color)>,
}

/// A place from 0 to 1, whatever the program has given.
fn part(v: f32) -> f32 {
    if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) }
}

/// The colors in the order they come in.
fn in_order(stops: &[(f32, Color)]) -> Vec<(f32, Color)> {
    let mut all: Vec<(f32, Color)> = stops.iter().map(|(at, c)| (part(*at), *c)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

impl<'a> GradientEditor<'a> {
    /// Colors, each with its place from 0 to 1. The order in the list does not matter.
    pub fn new(name: impl Into<Text<'a>>, stops: &'a mut Vec<(f32, Color)>) -> Self {
        Self { name: name.into(), stops }
    }

    /// The color at a place from 0 to 1. Without any it is transparent.
    pub fn color_at(stops: &[(f32, Color)], at: f32) -> Color {
        let (all, at) = (in_order(stops), part(at));
        let next = all.partition_point(|s| s.0 < at);
        match (next.checked_sub(1).map(|i| all[i]), all.get(next)) {
            (Some(a), Some(b)) => a.1.lerp(b.1, (at - a.0) / (b.0 - a.0).max(1e-6)),
            (Some(one), None) => one.1,
            (None, Some(one)) => one.1,
            (None, None) => Color::TRANSPARENT,
        }
    }

    fn draw(&self, ui: &mut Ui, bar: Rect) {
        let corners = ui.ctx.theme.corners(9.0, bar.size());
        let all = in_order(self.stops);
        let line = ui.surface.separator();
        let mut from = (0.0, Self::color_at(&all, 0.0));
        let last = (1.0, Self::color_at(&all, 1.0));
        for to in all.into_iter().chain([last]) {
            let place = rect(
                bar.min.x + bar.width() * from.0,
                bar.min.y,
                bar.width() * (to.0 - from.0),
                bar.height(),
            );
            if place.width() > 0.0 {
                // Each blend has the shape of the whole bar, and only its own part of that is seen.
                let part = |x: f32| vec2((x - bar.min.x) / bar.width(), 0.0);
                let (start, end) = (part(place.min.x), part(place.max.x));
                let paint = Paint::Linear { from: from.1, to: to.1, start, end };
                ui.painter().clipped(place).fill(bar, corners, paint);
            }
            from = to;
        }
        ui.painter().stroke(bar, corners, 1.0, line);
    }
}

/// Size of a handle in points.
const HANDLE: f32 = 20.0;

impl GradientEditor<'_> {
    /// The handle of a color, below its place on the bar. The response tells whether it moved.
    fn show_handle(
        &mut self,
        ui: &mut Ui,
        id: Id,
        i: usize,
        (bar, y): (Rect, f32),
        chosen: &mut usize,
    ) -> Response {
        let stop = &mut self.stops[i];
        let place = |at: f32| {
            let center = vec2(bar.min.x + bar.width() * at, y);
            Rect::from_center_size(center, Vec2::splat(HANDLE))
        };
        let before = part(stop.0);
        let r = ui.interact(id, place(before), Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let mut at = before;
        if r.pressed || r.focused {
            *chosen = i;
        }
        if let Some(p) = r.pointer.filter(|_| r.held && r.delta.x != 0.0) {
            at = part((p.x - bar.min.x) / bar.width());
        }
        at = crate::numbers::part_by_keys(ui, &r, at, 0.01);
        if at != before {
            stop.0 = at;
        }
        let (place, on) = (place(at), *chosen == i);
        let (accent, ink) = (ui.ctx.theme.accent, ui.surface.tertiary());
        let mut painter = ui.painter();
        painter.fill(place, Corners::Capsule, Color::WHITE);
        painter.fill(place.shrink(2.5), Corners::Capsule, stop.1);
        let (wide, edge) = if on { (2.5, accent) } else { (1.0, ink) };
        painter.stroke(place, Corners::Capsule, wide, edge);
        ui.focus_ring(id, place.expand(1.0), Corners::Capsule);
        ui.describe(|| {
            let name = format!("{} {}", self.name, i + 1);
            let node = AccessNode::new(id, Role::Slider, place, name);
            node.number(f64::from(100.0 * at), 0.0, 100.0, 1.0)
        });
        changed(r, at != before)
    }
}

impl Widget for GradientEditor<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const BAR: f32 = 30.0;
        const ROW: f32 = 36.0;
        let id = ui.name(("gradient", &*self.name));
        let width = ui.available_width().max(60.0);
        let size = vec2(width, BAR + 6.0 + HANDLE);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let inset = 0.5 * HANDLE;
        let bar = rect(r.rect.min.x + inset, r.rect.min.y, width - HANDLE, BAR);
        let mut chosen: usize = ui.ctx.get(id);
        let mut new = false;

        let add = ui.interact(id.with("bar"), bar, Sense::Click);
        offer_hand(ui, &add);
        if let Some(p) = add.pointer.filter(|_| add.clicked) {
            let at = part((p.x - bar.min.x) / bar.width());
            self.stops.push((at, Self::color_at(self.stops, at)));
            chosen = self.stops.len() - 1;
            new = true;
        }
        let mut gone = None;
        for i in 0..self.stops.len() {
            let h = self.show_handle(ui, id.with(i), i, (bar, r.rect.max.y - inset), &mut chosen);
            new |= h.changed;
            let keys = [Key::Delete, Key::Backspace];
            if h.focused && keys.iter().any(|k| ui.ctx.input.take_key(*k)) {
                gone = Some(i);
            }
        }
        self.draw(ui, bar);
        // The color of the chosen one, and what takes it away.
        if let Some(stop) = self.stops.get_mut(chosen) {
            let name = format!("{} {}", self.name, chosen + 1);
            let line = ui.allocate(vec2(width, ROW));
            let area = Rect::from_min_max(line.min + vec2(inset, 0.0), line.max);
            let picker = |ui: &mut Ui| ui.add(ColorPicker::new(name, &mut stop.1).hex_field());
            new |= ui.at(id.with(("color", chosen)), area, picker).inner.changed;
            let center = vec2(line.max.x - 0.5 * ROW, line.center().y);
            let remove = ui.ctx.theme.words.remove;
            let more = self.stops.len() > 2;
            let away =
                |ui: &mut Ui| corner_button(ui, id.with("away"), center, Icon::Trash, remove);
            if ui.enabled(more, away).clicked {
                gone = Some(chosen);
            }
        }
        // With fewer than two there is nothing to blend.
        if let Some(i) = gone.filter(|_| self.stops.len() > 2) {
            self.stops.remove(i);
            chosen = chosen.min(self.stops.len() - 1);
            new = true;
        }
        ui.ctx.set(id, chosen);
        if new {
            ui.ctx.request_repaint();
        }
        changed(r, new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_go_from_the_start_to_the_end() {
        let line = [0.25, 0.25, 0.75, 0.75];
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            assert!((CurveEditor::value_at(&line, t) - t).abs() < 1e-3, "{t}");
        }
        let ease_in = [0.42, 0.0, 1.0, 1.0];
        assert!(CurveEditor::value_at(&ease_in, 0.3) < 0.2, "it starts slowly");
        let broken = [f32::NAN, f32::INFINITY, -4.0, 1e30];
        assert!((0..=10).all(|i| CurveEditor::value_at(&broken, i as f32 / 10.0).is_finite()));
        assert_eq!(CurveEditor::value_at(&line, f32::NAN), 0.0);
    }

    #[test]
    fn colors_blend_between_their_places() {
        let stops = [(1.0, Color::WHITE), (0.5, Color::BLACK)];
        assert_eq!(GradientEditor::color_at(&stops, 0.0), Color::BLACK);
        assert_eq!(GradientEditor::color_at(&stops, 1.0), Color::WHITE);
        let half = GradientEditor::color_at(&stops, 0.75);
        assert!((half.r - 0.5).abs() < 1e-3, "{half:?}");
        assert_eq!(GradientEditor::color_at(&[], 0.5), Color::TRANSPARENT);
        // Two at the same place are a hard edge.
        let edge = [(0.0, Color::BLACK), (0.5, Color::BLACK), (0.5, Color::WHITE)];
        assert_eq!(GradientEditor::color_at(&edge, 0.51), Color::WHITE);
    }
}
