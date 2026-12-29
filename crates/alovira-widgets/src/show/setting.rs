//! A row of a list of settings.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Paint, Rect, Ui, Vec2, rect, vec2};

use crate::util::{Text, one_line};

/// A row of a list of settings: a title, and controls at the end.
#[must_use = "it only appears with `show`"]
pub struct Setting<'a> {
    title: Text<'a>,
    icon: Option<(Icon, Color)>,
}

impl<'a> Setting<'a> {
    /// A row with a title. Controls in it take it as their name when they have none.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), icon: None }
    }

    /// Adds an icon on a colored badge.
    pub fn icon(mut self, icon: Icon, color: Color) -> Self {
        self.icon = Some((icon, color));
        self
    }

    /// Shows the row with its controls.
    pub fn show<R>(self, ui: &mut Ui, controls: impl FnOnce(&mut Ui) -> R) -> R {
        const GAP: f32 = 16.0;
        let id = ui.name(("setting", &*self.title));
        let r = ui.allocate(vec2(ui.available_width(), 40.0));
        let used: Vec2 = ui.ctx.get(id);
        let style = ui.ctx.theme.body();
        let badge = if self.icon.is_some() { 40.0 } else { 0.0 };
        let natural = ui.layout_text(&self.title, &style, None).size.x;
        // What the title leaves to the controls, which always get enough to be of use. They do not
        // depend on how the title is cut off, or both would push each other around.
        let least = (0.5 * r.width()).min(100.0);
        let free = (r.width() - badge - natural - GAP).max(least);
        let room = (r.width() - badge - used.x - GAP).max(0.3 * r.width());
        let title = one_line(ui, &self.title, &style, room);
        let (s, y) = (ui.surface, r.center().y);
        let mut x = r.min.x;
        let corners = ui.ctx.theme.corners(Corners::Smooth(8.0), Vec2::splat(28.0));
        let mut painter = ui.painter();
        if let Some((icon, color)) = self.icon {
            let badge = rect(x, y - 14.0, 28.0, 28.0);
            painter.fill(badge, corners, Paint::vertical(color.lerp(Color::WHITE, 0.14), color));
            painter.icon(badge.center(), 17.0, icon, color.contrasting());
            x += 40.0;
        }
        painter.text(vec2(x, y - title.size.y * 0.5), &title, s.text());
        ui.describe(|| AccessNode::new(id, Role::Label, r, &*self.title));

        let described = ui.ctx.described();
        let left = (r.max.x - used.x).max(x + title.size.x + GAP);
        let top = y - used.y * 0.5;
        // All of the room, wherever they start, or what adapts to it stays as small as at first.
        let area = Rect::from_min_max(vec2(left, top), vec2(left + free, r.max.y));
        let placed = ui.at(id.with("controls"), area, |ui| ui.row(controls));
        let size = placed.inner.rect.size();
        if (size - used).length() > 0.25 {
            ui.ctx.set(id, size);
            ui.ctx.request_relayout();
        }
        ui.ctx.name_described(described, &self.title);
        placed.inner.inner
    }
}
