//! Short labels that can be chosen or removed.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Icon, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::press::press;
use crate::util::{Text, fade, medium, offer_hand, one_line, room};

/// A small label to click on, such as a filter that is on or off, or a tag that can be removed.
#[derive(Clone, Debug)]
#[must_use = "a chip only appears with `ui.add`"]
pub struct Chip<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    selected: Option<bool>,
    removable: bool,
    tint: Option<Color>,
}

impl<'a> Chip<'a> {
    const HEIGHT: f32 = 28.0;

    /// A chip with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self { label: label.into(), icon: None, selected: None, removable: false, tint: None }
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows whether it is on.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = Some(on);
        self
    }

    /// Adds a cross that removes it. The program does that when the response has `changed`.
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Color while it is on, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Its size, for placing several of them.
    pub(crate) fn size(&self, ui: &mut Ui) -> Vec2 {
        let text = ui.layout_text(&self.label, &medium(13.0), None).size.x;
        let icon = if self.icon.is_some() { 20.0 } else { 0.0 };
        vec2(
            text + icon + if self.removable { 38.0 } else { 24.0 },
            ui.ctx.theme.dense(Self::HEIGHT),
        )
    }
}

impl Widget for Chip<'_> {
    /// `clicked` tells that the chip was clicked, `changed` that its cross was.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("chip", &*self.label));
        let size = self.size(ui);
        let size = size.min(vec2(room(ui), size.y));
        let mut r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let on = fade(ui.ctx, id.with("on"), self.selected == Some(true));
        let p = press(ui, &r, 0.5);
        let (s, accent) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.accent));
        let fill = s.fill().fade(1.0 + 0.7 * p.hover).lerp(accent, on);
        let ink = s.text().lerp(accent.contrasting(), on);
        let (left, y) = (p.rect.min.x + 12.0, p.rect.center().y);
        let icon = if self.icon.is_some() { 20.0 } else { 0.0 };
        let cross = if self.removable { 26.0 } else { 12.0 };
        let room = p.rect.width() - 12.0 - icon - cross;
        let label = one_line(ui, &self.label, &medium(13.0), room);
        let corners = ui.ctx.theme.pill(p.rect.size());
        let mut painter = ui.painter();
        painter.fill(p.rect, corners, fill);
        if let Some(i) = self.icon {
            painter.icon(vec2(left + 7.0, y), 15.0, i, ink);
        }
        painter.text(vec2(left + icon, y - label.size.y * 0.5), &label, ink);
        ui.focus_ring(id, r.rect, corners);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Button, r.rect, self.label.to_string());
            match self.selected {
                Some(on) => node.toggled(on),
                None => node,
            }
        });
        if self.removable {
            let at = Rect::from_center_size(vec2(r.rect.max.x - 14.0, y), Vec2::splat(24.0));
            let c = ui.interact(id.with("remove"), at, Sense::Click);
            let seen = fade(ui.ctx, c.id, c.hovered);
            ui.painter().icon(at.center(), 11.0, Icon::Close, ink.fade(0.6 + 0.4 * seen));
            let name = format!("{} {}", ui.ctx.theme.words.remove, self.label);
            ui.describe(|| AccessNode::new(c.id, Role::Button, at, name));
            let input = &mut ui.ctx.input;
            let key = r.focused && (input.take_key(Key::Delete) || input.take_key(Key::Backspace));
            r.changed = c.clicked || key;
        }
        r
    }
}
