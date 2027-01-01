//! A place to sign with the pointer or a finger.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, Icon, Painter, Rect, Response, Sense, Ui, Vec2, Widget, vec2,
};

use crate::util::{Text, changed, one_line};
use crate::window::corner_button;

/// A place to sign, or to draw a few lines. It keeps every line as points from its upper left
/// corner. Backspace takes back the last line.
///
/// ```
/// use alovira_core::{Ui, Vec2};
/// use alovira_widgets::SignaturePad;
///
/// fn receipt(ui: &mut Ui, lines: &mut Vec<Vec<Vec2>>) {
///     ui.add(SignaturePad::new("Signature", lines).hint("Sign here").height(140.0));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct SignaturePad<'a> {
    name: Text<'a>,
    lines: &'a mut Vec<Vec<Vec2>>,
    hint: Text<'a>,
    height: f32,
    ink: Option<Color>,
}

impl<'a> SignaturePad<'a> {
    /// A place for these lines. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, lines: &'a mut Vec<Vec<Vec2>>) -> Self {
        Self { name: name.into(), lines, hint: "".into(), height: 160.0, ink: None }
    }

    /// Text at the bottom while there are no lines.
    pub fn hint(mut self, hint: impl Into<Text<'a>>) -> Self {
        self.hint = hint.into();
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Color of the lines, instead of that of the text.
    pub fn ink(mut self, color: Color) -> Self {
        self.ink = Some(color);
        self
    }

    /// Follows the hand. Returns whether there is something new.
    fn draw_on(&mut self, ui: &mut Ui, r: &Response) -> bool {
        /// Points closer together than this say nothing new.
        const LEAST: f32 = 1.2;
        let Some(p) = r.pointer.filter(|_| r.pressed || r.held) else { return false };
        let at = r.rect.clamp(p) - r.rect.min;
        if r.pressed {
            self.lines.push(vec![at]);
            ui.ctx.set(r.id, self.lines.len());
            return true;
        }
        // The line may have been taken away under the hand, and the one before it is done.
        if ui.ctx.try_get(r.id) != Some(self.lines.len()) {
            ui.ctx.take::<usize>(r.id);
            return false;
        }
        let Some(line) = self.lines.last_mut() else { return false };
        let new = line.last().is_none_or(|last| last.distance(at) >= LEAST);
        if new {
            line.push(at);
        }
        new
    }

    fn draw(&self, ui: &mut Ui, r: &Response) {
        const WIDTH: f32 = 2.4;
        const SIDE: f32 = 22.0;
        let (s, area) = (ui.surface, r.rect);
        let corners = ui.ctx.theme.corners(16.0, area.size());
        let hint = one_line(ui, &self.hint, &ui.ctx.theme.caption(), area.width() - 2.0 * SIDE);
        let base = area.max.y - 0.24 * area.height();
        let ink = self.ink.unwrap_or(s.text());
        let mut painter = ui.painter();
        painter.fill(area, corners, s.fill().fade(0.6));
        painter.stroke(area, corners, 1.0, s.separator());
        let ends = [vec2(area.min.x + SIDE, base), vec2(area.max.x - SIDE, base)];
        painter.line(ends[0], ends[1], 1.0, s.separator());
        if self.lines.is_empty() {
            painter.text(vec2(ends[0].x, base + 5.0), &hint, s.secondary());
        }
        let mut painter = painter.clipped(area);
        for line in self.lines.iter() {
            draw_line(&mut painter, area.min, line, WIDTH, ink);
        }
        ui.focus_ring(r.id, area, corners);
    }
}

/// Draws a line through the middle between each two of its points, with a bend at every point, so
/// that few points still give a smooth line.
fn draw_line(painter: &mut Painter<'_>, corner: Vec2, points: &[Vec2], width: f32, ink: Color) {
    /// Straight parts of a bend are about this long.
    const PART: f32 = 3.0;
    let at = |i: usize| corner + points[i];
    let Some(last) = points.len().checked_sub(1) else { return };
    let mut from = at(0);
    if last == 0 {
        let dot = Rect::from_center_size(from, Vec2::splat(1.4 * width));
        painter.fill(dot, Corners::Capsule, ink);
    }
    for i in 1..=last {
        let bend = at(i - 1);
        let to = if i == last { at(i) } else { bend.lerp(at(i), 0.5) };
        let parts = ((from.distance(bend) + bend.distance(to)) / PART).clamp(1.0, 32.0) as u32;
        let start = from;
        for n in 1..=parts {
            let t = n as f32 / parts as f32;
            let next = start.lerp(bend, t).lerp(bend.lerp(to, t), t);
            painter.line(from, next, width, ink);
            from = next;
        }
    }
}

impl Widget for SignaturePad<'_> {
    /// The response is `changed` while the user draws, and when lines were taken away.
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const CORNER: f32 = 22.0;
        let id = ui.name(("signature", &*self.name));
        let size = vec2(ui.available_width(), self.height);
        let r = ui.allocate_response(id, size, Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held {
            ui.ctx.set_cursor(Cursor::Crosshair);
        }
        let mut new = self.draw_on(ui, &r);
        if r.focused {
            for key in [Key::Backspace, Key::Delete] {
                while ui.ctx.input.take_key(key) {
                    new |= self.lines.pop().is_some();
                }
            }
        }
        let there = !self.lines.is_empty();
        self.draw(ui, &r);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Image, r.rect, &*self.name);
            if there || self.hint.is_empty() { node } else { node.value(&*self.hint) }
        });
        // Below the hand there is no button.
        if there && !r.held {
            let at = vec2(r.rect.max.x - CORNER, r.rect.min.y + CORNER);
            let name = ui.ctx.theme.words.clear;
            if corner_button(ui, id.with("clear"), at, Icon::Trash, name).clicked {
                self.lines.clear();
                new = true;
            }
        }
        if new {
            ui.ctx.request_repaint();
        }
        changed(r, new)
    }
}
