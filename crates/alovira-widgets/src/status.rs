//! Small things that tell what something is and how it is doing.

mod avatar;
mod banner;
mod chip;
mod rating;

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Response, Sense, Ui, Vec2, Widget, vec2};

pub use self::avatar::Avatar;
pub use self::banner::Banner;
pub use self::chip::Chip;
pub use self::rating::Rating;
use crate::util::{Text, one_line, readable, room, semibold};

/// A short word or number on a small plate, such as a state or how many are new.
#[derive(Clone, Debug)]
#[must_use = "a badge only appears with `ui.add`"]
pub struct Badge<'a> {
    text: Text<'a>,
    tint: Option<Color>,
    icon: Option<Icon>,
    solid: bool,
}

impl<'a> Badge<'a> {
    /// A badge with a text.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self { text: text.into(), tint: None, icon: None, solid: false }
    }

    /// Color of the plate.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Puts an icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Fills the plate with the whole color, for something that needs attention.
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
}

impl Widget for Badge<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("badge", &*self.text));
        let icon = if self.icon.is_some() { 15.0 } else { 0.0 };
        let room = room(ui) - icon - 16.0;
        let text = one_line(ui, &self.text, &semibold(11.5), room);
        let r = ui.allocate_response(
            id,
            vec2((text.size.x + icon + 16.0).max(20.0), 20.0),
            Sense::Hover,
        );
        let accent = ui.ctx.theme.accent;
        let (fill, ink) = match (self.solid, self.tint) {
            (true, tint) => {
                let tint = tint.unwrap_or(accent);
                (tint, tint.contrasting())
            }
            (false, Some(tint)) => (tint.alpha(0.2), readable(ui, tint)),
            (false, None) => (ui.surface.fill(), ui.surface.text()),
        };
        let left = r.rect.center().x - 0.5 * (text.size.x + icon);
        let y = r.rect.center().y;
        let corners = ui.ctx.theme.pill(r.rect.size());
        let mut painter = ui.painter();
        painter.fill(r.rect, corners, fill);
        if let Some(i) = self.icon {
            painter.icon(vec2(left + 5.5, y), 12.0, i, ink);
        }
        painter.text(vec2(left + icon, y - text.size.y * 0.5), &text, ink);
        ui.describe(|| AccessNode::new(id, Role::Label, r.rect, self.text));
        r
    }
}

/// What seems to be behind everything, for a gap around something that lies on a picture.
pub(crate) fn paper(ui: &Ui) -> Color {
    if ui.surface.darkness > 0.5 { Color::gray(0.12) } else { Color::WHITE }
}

/// Shows where something will be that is still loading.
pub(crate) fn skeleton(ui: &mut Ui, size: Vec2, corners: Corners) -> Response {
    let id = ui.name("skeleton");
    let r = ui.allocate_response(id, size, Sense::Hover);
    let mut seen = 1.0;
    if !ui.ctx.theme.reduce_motion && !r.rect.intersect(ui.clip()).is_empty() {
        let t = (ui.ctx.time() * 0.7).fract() as f32;
        seen = 0.75 + 0.25 * (t * TAU).cos();
        ui.ctx.request_repaint();
    }
    let color = ui.surface.strong_fill().fade(seen);
    ui.painter().fill(r.rect, corners, color);
    r
}
