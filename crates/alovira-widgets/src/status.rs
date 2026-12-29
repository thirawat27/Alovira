//! Small things that tell what something is and how it is doing.

mod avatar;
mod banner;
mod chip;

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Id, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

pub use self::avatar::Avatar;
pub use self::banner::Banner;
pub use self::chip::Chip;
use crate::numbers::{Asked, arrows};
use crate::util::{Text, fade, offer_hand, one_line, readable, room, semibold};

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
        let mut painter = ui.painter();
        painter.fill(r.rect, Corners::Capsule, fill);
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

/// Stars to click on.
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Rating<'a> {
    name: Text<'a>,
    value: &'a mut u32,
    most: u32,
    size: f32,
    icon: Icon,
    tint: Color,
    read_only: bool,
}

impl<'a> Rating<'a> {
    /// A rating of up to five stars, where 0 is none. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut u32) -> Self {
        let (icon, tint) = (Icon::Star, Color::hex(0xF5A800));
        Self { name: name.into(), value, most: 5, size: 22.0, icon, tint, read_only: false }
    }

    /// Number of stars.
    pub fn most(mut self, most: u32) -> Self {
        self.most = most.clamp(1, 20);
        self
    }

    /// Size of a star in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Something else than stars, such as hearts.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Color of the stars.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = color;
        self
    }

    /// Only shows the rating, such as the one that others gave.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

impl Widget for Rating<'_> {
    /// A click on the last star that is on takes the rating back.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("rating", &*self.name));
        let step = self.size * 1.25;
        let size = vec2(step * self.most as f32, self.size.max(28.0));
        // Not a click, or Enter and Space would set it to what is below the pointer.
        let sense = if self.read_only { Sense::Hover } else { Sense::Drag };
        let mut r = ui.allocate_response(id, size, sense);
        let before = (*self.value).min(self.most);
        if self.read_only {
            self.draw(ui, id, r.rect, (before, None));
            return r;
        }
        ui.focusable(&r);
        let under = r.pointer.map(|p| ((p.x - r.rect.min.x) / step).floor().max(0.0) as u32 + 1);
        let under = under.map(|n| n.min(self.most));
        let mut now = before;
        if let Some(n) = under.filter(|_| r.clicked && r.released) {
            now = if n == before { 0 } else { n };
        }
        let by = if r.focused { arrows(ui) } else { 0.0 };
        let wanted = Asked::take(ui, id).apply(f64::from(now) + by, 1.0);
        now = wanted.round().clamp(0.0, self.most.into()) as u32;
        if now != before {
            *self.value = now;
            r.changed = true;
        }
        offer_hand(ui, &r);
        // What a click would give.
        let preview = under.filter(|_| r.hovered && !ui.ctx.input.touch);
        self.draw(ui, id, r.rect, (now, preview));
        ui.focus_ring(id, r.rect, 6.0);
        r
    }
}

impl Rating<'_> {
    /// Draws `now` stars, and lights up those that a click would give.
    fn draw(self, ui: &mut Ui, id: Id, area: Rect, (now, preview): (u32, Option<u32>)) {
        let step = area.width() / self.most as f32;
        for i in 0..self.most {
            let lit = fade(ui.ctx, id.with(i), i < now);
            let over = fade(ui.ctx, id.with((i, "over")), preview.is_some_and(|n| i < n));
            let center = vec2(area.min.x + step * (i as f32 + 0.5), area.center().y);
            let off = ui.surface.strong_fill().lerp(self.tint.alpha(0.5), over);
            let grown = self.size * (1.0 + 0.08 * over);
            ui.painter().icon(center, grown, self.icon, off.lerp(self.tint, lit));
        }
        ui.describe(|| {
            let role = if self.read_only { Role::Meter } else { Role::Slider };
            let node = AccessNode::new(id, role, area, self.name);
            node.number(now.into(), 0.0, self.most.into(), 1.0)
        });
    }
}
