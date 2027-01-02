//! Buttons that open a menu, and the choice of options made of one.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Part, Rect, Response, Sense, Surface, TextLayout, Ui, vec2};

use super::item::MenuItem;
use super::{popup, presence};
use crate::press::{Press, press};
use crate::util::{Text, glass, offer_hand, one_line, room, semibold};

/// A button that opens a menu.
#[must_use = "a menu button only appears with `show`"]
pub struct MenuButton<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    chevron: bool,
    menu_width: f32,
    min_width: f32,
    /// Keeps the menu at its own width, however wide the button is.
    narrow: bool,
    name: Option<Text<'a>>,
}

impl<'a> MenuButton<'a> {
    /// A button with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            chevron: false,
            menu_width: 230.0,
            min_width: 0.0,
            narrow: false,
            name: None,
        }
    }

    /// A round button with only an icon.
    pub fn icon_only(icon: Icon) -> Self {
        Self::new("").icon(icon)
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows arrows at the end, as for a choice.
    pub fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    /// Width of the menu.
    pub fn menu_width(mut self, width: f32) -> Self {
        self.menu_width = width;
        self
    }

    /// Keeps the menu at this width, even below a wider button.
    pub(crate) fn exact_menu_width(mut self, width: f32) -> Self {
        self.narrow = true;
        self.menu_width(width)
    }

    /// Makes the button at least this wide, with the label at its start.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// Identity and name for screen readers, for a button whose label changes.
    pub fn name(mut self, name: impl Into<Text<'a>>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Draws the icon, the label and the arrows on a button that can only be seen as far as
    /// `presence`. They are in the middle if they are all `wide` together, and begin at the left
    /// otherwise.
    fn draw_label(
        &self,
        ui: &mut Ui,
        p: &Press,
        (surface, presence): (Surface, f32),
        label: Option<&Arc<TextLayout>>,
        (icon, gap): (f32, f32),
        wide: Option<f32>,
    ) {
        let (ink, k, center) = (surface.text(), p.scale, p.rect.center());
        let start = wide.map_or(p.rect.min.x + 15.0 * k, |wide| center.x - wide * k * 0.5);
        let mut painter = ui.painter().faded(presence);
        if let Some(i) = self.icon {
            painter.icon(vec2(start + icon * k * 0.5, center.y), icon * k, i, ink);
        }
        if let Some(l) = label {
            let at = vec2(start + (icon + gap) * k, center.y - l.size.y * k * 0.5);
            painter.text_scaled(at, l, ink, k);
        }
        if self.chevron {
            let at = vec2(p.rect.max.x - 18.0 * k, center.y);
            painter.icon(at, 15.0 * k, Icon::ChevronUpDown, surface.secondary());
        }
    }

    /// What a screen reader calls it. `menu` is the word for one without a name of its own.
    fn spoken(&self, menu: &str) -> String {
        match (&self.name, self.icon) {
            (Some(n), _) => n.to_string(),
            (None, Some(i)) if self.label.is_empty() => i.label().into(),
            (None, None) if self.label.is_empty() => menu.into(),
            _ => self.label.to_string(),
        }
    }

    /// Shows the button and, while it is open, the menu. Returns what the menu returned.
    pub fn show<R>(self, ui: &mut Ui, menu: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.show_with_button(ui, menu).1
    }

    /// Tells screen readers about the button at this place.
    fn tell(&self, ui: &mut Ui, id: Id, place: Rect, open: bool) {
        let menu_word = ui.ctx.theme.words.menu;
        ui.describe(|| {
            let role = if self.chevron { Role::ComboBox } else { Role::Button };
            let node = AccessNode::new(id, role, place, self.spoken(menu_word)).expanded(open);
            if self.chevron { node.value(self.label.to_string()) } else { node }
        });
    }

    /// The same, with the response of the button.
    pub(crate) fn show_with_button<R>(
        self,
        ui: &mut Ui,
        menu: impl FnOnce(&mut Ui) -> R,
    ) -> (Response, Option<R>) {
        let key = self.name.as_deref().unwrap_or(&self.label);
        // With a name of its own it stays the same when its icon changes, such as by what the menu does.
        let id = ui.name(("menu", key, self.icon.filter(|_| self.name.is_none())));
        let height = ui.ctx.theme.control_height;
        let style = semibold(ui.ctx.theme.body_size);
        let icon = if self.icon.is_some() { 17.0 } else { 0.0 };
        let gap = if self.icon.is_some() && !self.label.is_empty() { 7.0 } else { 0.0 };
        let arrows = if self.chevron { 18.0 } else { 0.0 };
        let room = room(ui).max(self.min_width) - icon - gap - arrows - 30.0;
        let label = (!self.label.is_empty()).then(|| one_line(ui, &self.label, &style, room));
        let content = label.as_ref().map_or(0.0, |l| l.size.x) + icon + gap;
        let width = if label.is_some() || self.chevron {
            (content + arrows + 30.0).max(self.min_width)
        } else {
            height
        };
        let r = ui.allocate_response(id, vec2(width, height), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let popup_id = id.with("popup");
        let enabled = ui.is_enabled();
        let p = press(ui, &r, if enabled { 1.0 } else { 0.0 });
        let before = presence(ui.ctx, popup_id);
        // Pressing is enough, so that one can slide to an item and let go.
        if ((r.pressed && !ui.ctx.has_finger()) || r.clicked) && before < 0.5 {
            ui.ctx.set_open(popup_id, true);
        }
        // The bubble takes the place of the button.
        let fade = 1.0 - before;
        let corners = ui.ctx.theme.corners_of(Part::Button, Corners::Capsule, p.rect.size());
        let surface = draw_body(ui, id, &p, corners, fade);
        let from_left = label.is_some() && self.min_width > 0.0;
        let wide = (!from_left).then_some(content + arrows);
        self.draw_label(ui, &p, (surface, fade), label.as_ref(), (icon, gap), wide);
        ui.focus_ring(id, p.rect, corners);
        let open = ui.ctx.is_open(popup_id);
        self.tell(ui, id, r.rect, open);
        let menu_width = if self.narrow { self.menu_width } else { self.menu_width.max(width) };
        let shown = popup(ui, popup_id, p.rect, menu_width, menu);
        (r, shown)
    }
}

/// Draws a button of which the bubble that grows out of it leaves only `presence`.
fn draw_body(ui: &mut Ui, id: Id, p: &Press, corners: Corners, presence: f32) -> Surface {
    if ui.surface.glass {
        let fill = ui.surface.fill().fade(presence * (1.0 + 0.5 * p.hover));
        ui.painter().fill(p.rect, corners, fill);
        return ui.surface;
    }
    let mut g = glass(p.rect, corners, ui.ctx.theme.material_of(Part::Button));
    p.apply(&mut g);
    g.presence = presence;
    ui.glass(id, g, true)
}

/// Shows a choice of options in a menu.
pub(crate) fn combo<S: AsRef<str>>(
    ui: &mut Ui,
    name: &str,
    selected: &mut usize,
    options: &[S],
    width: f32,
) -> Response {
    let now = (*selected).min(options.len().saturating_sub(1));
    let label = options.get(now).map_or("", AsRef::as_ref);
    let width = width.min(room(ui));
    let button = MenuButton::new(label).name(name).chevron().min_width(width).menu_width(width);
    let (mut r, chosen) = button.show_with_button(ui, |ui| {
        let mut chosen = None;
        for (i, o) in options.iter().enumerate() {
            if ui.add(MenuItem::new(o.as_ref()).checked(i == now)).clicked {
                chosen = Some(i);
            }
        }
        chosen
    });
    if let Some(i) = chosen.flatten().filter(|i| i != selected) {
        *selected = i;
        r.changed = true;
    }
    r
}
