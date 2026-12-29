//! The part of a chart that is seen, and how the user changes it.

use alovira_core::input::Key;
use alovira_core::{Icon, Id, Rect, Response, Ui, rect, vec2};

use crate::button::Button;
use crate::numbers::steps;
use crate::tooltip::tooltip;

/// A part of the whole along one direction, both from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub(super) from: f32,
    pub(super) size: f32,
}

impl Default for View {
    fn default() -> Self {
        Self { from: 0.0, size: 1.0 }
    }
}

impl View {
    pub(super) fn is_whole(self) -> bool {
        self.size >= 1.0
    }

    /// Fits to the smallest part that makes sense.
    fn settle(&mut self, least: f32) {
        self.size = self.size.clamp(least.clamp(1e-6, 1.0), 1.0);
        self.from = self.from.clamp(0.0, 1.0 - self.size);
    }

    /// Makes everything larger, around a place from 0 to 1 in what is seen.
    fn zoom(&mut self, at: f32, scale: f32, least: f32) {
        let size = (self.size / scale).clamp(least.clamp(1e-6, 1.0), 1.0);
        self.from += at.clamp(0.0, 1.0) * (self.size - size);
        self.size = size;
        self.settle(least);
    }

    /// Goes on by a part of what is seen.
    fn go(&mut self, by: f32) {
        self.from = (self.from + by * self.size).clamp(0.0, 1.0 - self.size);
    }
}

/// What a chart remembers when it can be zoomed.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Views {
    pub(super) x: View,
    pub(super) y: View,
    /// Where the values were in the last frame.
    pub(super) plot: Rect,
}

impl Views {
    /// Changes what is seen with the pointer, two fingers and the keys. Without `least.1` it only
    /// goes from left to right.
    pub(super) fn follow(&mut self, ui: &mut Ui, r: &Response, least: (f32, Option<f32>)) {
        let before = (self.x, self.y);
        self.x.settle(least.0);
        let seen = r.rect.intersect(ui.clip());
        let plot = if self.plot.width() > 1.0 { self.plot } else { r.rect };
        let zoom = |v: &mut Self, (x, y): (f32, f32), scale: f32| {
            v.x.zoom(x, scale, least.0);
            if let Some(least) = least.1 {
                v.y.zoom(y, scale, least);
            }
        };
        let go = |v: &mut Self, x: f32, y: f32| {
            v.x.go(-x / plot.width());
            if least.1.is_some() {
                v.y.go(y / plot.height().max(1.0));
            }
        };
        if let Some(p) = ui.ctx.pinch(r.id, seen) {
            go(self, p.moved.x, p.moved.y);
            let at = p.center - plot.min;
            zoom(self, (at.x / plot.width(), 1.0 - at.y / plot.height().max(1.0)), p.scale);
        }
        if r.pressed {
            // Its keys work from now on.
            ui.ctx.set_focus(Some(r.id));
        }
        if r.held && !ui.ctx.has_finger() {
            go(self, r.delta.x, r.delta.y);
        }
        if r.double_clicked {
            (self.x, self.y) = Default::default();
        }
        if r.focused {
            let x = steps(ui, [Key::Left, Key::Right]) as f32;
            let y = if least.1.is_some() { steps(ui, [Key::Up, Key::Down]) as f32 } else { 0.0 };
            go(self, 0.1 * x * plot.width(), 0.1 * y * plot.height());
            for key in std::mem::take(&mut ui.ctx.input.text).chars() {
                match key {
                    '+' | '=' => zoom(self, (0.5, 0.5), 1.25),
                    '-' => zoom(self, (0.5, 0.5), 0.8),
                    '0' => (self.x, self.y) = Default::default(),
                    _ => {}
                }
            }
        }
        if (self.x, self.y) != before {
            ui.ctx.request_repaint();
        }
    }

    /// A button in the corner that shows everything again.
    pub(super) fn way_back(&mut self, ui: &mut Ui, id: Id) {
        if self.x.is_whole() && self.y.is_whole() {
            return;
        }
        let side = ui.ctx.theme.control_height;
        let place = rect(self.plot.max.x - side, self.plot.min.y, side, side);
        let name = ui.ctx.theme.words.show_all;
        let clicked = ui.at(id.with("way back"), place.translate(vec2(-4.0, 4.0)), |ui| {
            let r = ui.add(Button::icon_only(Icon::Maximize).small().name(name));
            tooltip(ui, &r, name);
            r.clicked
        });
        if clicked.inner {
            (self.x, self.y) = Default::default();
            ui.ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_stays_inside() {
        let mut v = View::default();
        v.zoom(1.0, 4.0, 0.1);
        assert_eq!(v, View { from: 0.75, size: 0.25 }, "what is at the pointer stays there");
        v.go(5.0);
        assert_eq!(v.from, 0.75);
        v.go(-99.0);
        assert_eq!(v.from, 0.0);
        v.zoom(0.5, 1000.0, 0.1);
        assert_eq!(v.size, 0.1);
        v.zoom(0.0, 1e-9, 0.1);
        assert!(v.is_whole() && v.from == 0.0);
        for scale in [0.0, f32::INFINITY] {
            v.zoom(0.5, scale, 0.1);
            assert!(v.from.is_finite() && v.size.is_finite(), "{v:?}");
        }
    }
}
