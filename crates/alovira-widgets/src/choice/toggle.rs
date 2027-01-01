//! A switch that is on or off.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Motion, Rect, Response, Sense, TextLayout, Ui, Vec2, Widget, rect, vec2,
};

use super::{TAP, pulled};
use crate::thumb::{Flex, Goal, Thumb, thumb_glass};
use crate::util::{Text, is_unseen, offer_hand, wrap_width};

/// A switch with a label.
#[must_use = "a switch only appears with `ui.add`"]
pub struct Toggle<'a> {
    label: Text<'a>,
    on: &'a mut bool,
    tint: Option<Color>,
    scale: f32,
    shows_label: bool,
}

impl<'a> Toggle<'a> {
    /// A switch with a label.
    pub fn new(label: impl Into<Text<'a>>, on: &'a mut bool) -> Self {
        Self { label: label.into(), on, tint: None, scale: 1.0, shows_label: true }
    }

    /// Color while it is on, instead of [`Theme::success`](alovira_core::Theme::success).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Enlarges the switch.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.max(0.1);
        self
    }

    /// Does not draw the label. Screen readers still say it.
    pub fn hide_label(mut self) -> Self {
        self.shows_label = false;
        self
    }
}

impl Toggle<'_> {
    /// Moves the thumb along with the pointer, or to its `home`.
    fn step_thumb(&self, ui: &Ui, t: &mut Thumb, held: bool, dragged: Option<f32>, home: f32) {
        let (rest, lifted) = (vec2(36.0, 23.0) * self.scale, vec2(52.0, 35.0) * self.scale);
        let follow =
            if dragged.is_some() { Motion::new(0.14, 0.9) } else { Motion::new(0.32, 0.80) };
        let flex = Flex::thumb(rest.y).liquid(ui.ctx.theme.lens.liquidity);
        let target = dragged.unwrap_or(home);
        let goal = Goal { target, follow, raised: held, rest, lifted, flex };
        t.step(&goal, &ui.ctx.theme, ui.ctx.dt());
    }

    /// Draws the label at the start of the row, and the switch, of which this `part` is on.
    fn draw(
        &self,
        ui: &mut Ui,
        (row, track): (Rect, Rect),
        label: Option<&Arc<TextLayout>>,
        t: &Thumb,
        part: f32,
    ) {
        let y = row.center().y;
        let thumb = t.rect(track.min.x, y, ui.ctx.pixels_per_point());
        let corners = ui.ctx.theme.pill(track.size());
        let (s, tint) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.success));
        let mut painter = ui.painter();
        if let Some(l) = label {
            painter.text(vec2(row.min.x, y - l.size.y * 0.5), l, s.text());
        }
        painter.fill(track, corners, s.strong_fill());
        painter.fill(track, corners, tint.fade(part));
        let g = thumb_glass(ui, t, thumb, self.scale, s.thumb());
        ui.painter().glass(g);
    }
}

/// Whether a switch that was `before` is on now. The hand pulled it by `pull` points, and the thumb
/// may be `beyond` the middle.
fn switched(ui: &mut Ui, r: &Response, before: bool, beyond: bool, pull: f32) -> bool {
    // A press that was dragged off the switch sideways still ends the drag.
    let now = if r.released && pull > TAP && !ui.ctx.input.canceled {
        beyond
    } else {
        before ^ r.clicked
    };
    let key = r.focused && (ui.ctx.input.take_key(Key::Space) || ui.ctx.input.take_key(Key::Enter));
    now ^ key
}

impl Toggle<'_> {
    /// The label, and the size of all of it around a track of this size.
    fn measure(&self, ui: &mut Ui, track: Vec2) -> (Option<Arc<TextLayout>>, Vec2) {
        const GAP: f32 = 12.0;
        let label = (self.shows_label && !self.label.is_empty()).then(|| {
            let (style, wrap) = (ui.ctx.theme.body(), wrap_width(ui, track.x + GAP));
            ui.layout_text(&self.label, &style, wrap)
        });
        let needed = track.x + label.as_ref().map_or(0.0, |l| l.size.x + GAP);
        let tall = label.as_ref().map_or(0.0, |l| l.size.y).max(track.y + 4.0);
        let wide = if label.is_some() && !ui.is_horizontal() {
            ui.available_width().max(needed)
        } else {
            needed
        };
        (label, vec2(wide, tall))
    }
}

impl Widget for Toggle<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        self.scale *= ui.ctx.theme.dense(100.0) / 100.0;
        let k = self.scale;
        let id = ui.name(("switch", &*self.label));
        let (width, height) = (60.0 * k, 27.0 * k);
        let (label, size) = self.measure(ui, vec2(width, height));
        let mut r = ui.allocate_response(id, size, Sense::Drag);
        ui.focusable(&r);
        if is_unseen(ui, &r) {
            Thumb::forget(ui.ctx, id);
            let on = *self.on;
            ui.describe(|| AccessNode::new(id, Role::Switch, r.rect, self.label).toggled(on));
            return r;
        }
        offer_hand(ui, &r);
        let y = r.rect.center().y;
        let track = rect(r.rect.max.x - width, y - height * 0.5, width, height);
        let track = track.snap(ui.ctx.pixels_per_point());

        let ends = (20.0 * k, width - 20.0 * k);
        let home = |v: bool| if v { ends.1 } else { ends.0 };
        let before = *self.on;
        let mut t = Thumb::load(ui.ctx, id, home(before));
        let left = track.min.x;
        let pull = pulled(ui, &r);
        let dragged = t.drag(&r, left, ends, 5.0 * k).filter(|_| pull > 3.0);
        let beyond = t.position() > (ends.0 + ends.1) * 0.5;
        *self.on = switched(ui, &r, before, beyond, pull);
        r.changed = *self.on != before;
        if r.changed {
            t.hop();
        }
        self.step_thumb(ui, &mut t, r.held, dragged, home(*self.on));

        let part = ((t.position() - ends.0) / (ends.1 - ends.0)).clamp(0.0, 1.0);
        self.draw(ui, (r.rect, track), label.as_ref(), &t, part);
        let corners = ui.ctx.theme.pill(track.size());
        ui.focus_ring(id, track, corners);
        t.save(ui.ctx, id);
        let on = *self.on;
        ui.describe(|| AccessNode::new(id, Role::Switch, r.rect, self.label).toggled(on));
        r
    }
}
