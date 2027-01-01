//! Two versions of the same thing, one over the other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Cursor, Mask, Outline, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use crate::numbers::part_by_keys;
use crate::split::Pane;
use crate::util::{Text, changed, turning_arrow};

/// Two things in the same place, such as a picture before and after a change, with a line to drag
/// between them.
///
/// ```
/// use alovira_core::{ImageId, Ui};
/// use alovira_widgets::{Compare, Pane};
///
/// fn repaired(ui: &mut Ui, photos: [ImageId; 2], at: &mut f32) {
///     Compare::new("Before and after", at).height(240.0).show(ui, |ui, pane| {
///         let (area, photo) = (ui.area(), photos[usize::from(pane == Pane::Second)]);
///         ui.painter().image(area, 0.0, photo);
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Compare<'a> {
    name: Text<'a>,
    at: &'a mut f32,
    height: f32,
}

impl<'a> Compare<'a> {
    /// `at` is where the line is, from 0 at the left to 1 at the right. The name is what a screen
    /// reader says.
    pub fn new(name: impl Into<Text<'a>>, at: &'a mut f32) -> Self {
        Self { name: name.into(), at, height: 220.0 }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }

    /// Shows it. `content` runs once for what is at the left of the line and once for what is at the
    /// right, and both have the whole region. The response tells whether the line was moved.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, Pane)) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui, content));
        }
        /// How far beside the line the hand may be.
        const REACH: f32 = 14.0;
        let id = ui.name(("compare", &*self.name));
        let frame = ui.allocate(vec2(ui.available_width(), self.height));
        let before = *self.at;
        let mut at = if before.is_nan() { 0.5 } else { before.clamp(0.0, 1.0) };
        let line = |at: f32| frame.min.x + at * frame.width();

        // What is in it lies above, and gets its clicks.
        let whole = ui.interact(id.with("whole"), frame, Sense::Drag);
        let corners = ui.ctx.theme.corners(18.0, frame.size());
        let sides = [
            (Pane::First, rect(frame.min.x, frame.min.y, line(at) - frame.min.x, frame.height())),
            (Pane::Second, Rect::from_min_max(vec2(line(at), frame.min.y), frame.max)),
        ];
        ui.masked(Mask::inside(Outline::new(frame, corners)), |ui| {
            for (pane, side) in sides {
                let own = id.with(pane);
                ui.clipped(side, |ui| ui.at(own, frame, |ui| content(ui, pane)));
            }
        });
        let grip = Rect::from_center_size(
            vec2(line(at), frame.center().y),
            vec2(2.0 * REACH, frame.height()),
        );
        let r = ui.interact(id, grip, Sense::Drag);
        ui.focusable(&r);
        if r.hovered || r.held || whole.held {
            ui.ctx.set_cursor(Cursor::ResizeHorizontal);
        }
        // The line keeps its distance to a hand that took it, and jumps to one beside it.
        if r.pressed {
            let x = r.pointer.map_or(0.0, |p| p.x - line(at));
            ui.ctx.set(id, x);
        }
        let grabbed: f32 = if r.held { ui.ctx.get(id) } else { 0.0 };
        let moves = r.held && r.delta.x != 0.0 || whole.held;
        if let Some(p) = r.pointer.filter(|_| moves && frame.width() > 0.0) {
            at = ((p.x - grabbed - frame.min.x) / frame.width()).clamp(0.0, 1.0);
        }
        at = part_by_keys(ui, &r, at, 0.05);

        draw_line(ui, &r, frame, line(at));
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Slider, frame, &*self.name);
            node.number(f64::from(at * 100.0).round(), 0.0, 100.0, 5.0)
        });
        let moved = at != before && !before.is_nan();
        if at != before {
            *self.at = at;
            // Both sides were drawn for the old place.
            ui.ctx.request_repaint();
        }
        changed(r, moved)
    }
}

/// Draws the line with a grip in its middle.
fn draw_line(ui: &mut Ui, r: &Response, frame: Rect, x: f32) {
    const WIDTH: f32 = 2.0;
    const GRIP: f32 = 34.0;
    /// It does not leave the frame with the line.
    const INSIDE: f32 = 0.5 * GRIP + 4.0;
    let room = (frame.min.x + INSIDE, (frame.max.x - INSIDE).max(frame.min.x + INSIDE));
    let center = vec2(x.clamp(room.0, room.1), frame.center().y);
    let grip = Rect::from_center_size(center, Vec2::splat(GRIP.min(frame.height())));
    let (shade, ink) = (Color::BLACK.alpha(0.3), Color::gray(0.25));
    let mut painter = ui.painter().clipped(frame);
    painter.fill(rect(x - 0.5 * WIDTH, frame.min.y, WIDTH, frame.height()), 0.0, Color::WHITE);
    painter.shadow(grip.translate(vec2(0.0, 2.0)), Corners::Capsule, 8.0, shade);
    painter.fill(grip, Corners::Capsule, Color::WHITE);
    turning_arrow(&mut painter, center + vec2(6.0, 0.0), 0.0, (4.0, 1.8), ink);
    turning_arrow(&mut painter, center - vec2(6.0, 0.0), 2.0, (4.0, 1.8), ink);
    ui.focus_ring(r.id, grip, Corners::Capsule);
}
