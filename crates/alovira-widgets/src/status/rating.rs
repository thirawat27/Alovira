//! Stars to rate something with.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Icon, Id, Rect, Response, Sense, Ui, Widget, vec2};

use crate::numbers::{Asked, arrows};
use crate::util::{Text, fade, offer_hand};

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
