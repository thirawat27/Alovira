//! The items of a menu.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Rect, Response, Sense, Ui, Widget, vec2};

use super::{Shown, close_shown, shown_key};
use crate::scroll::start_at;
use crate::util::{Text, fade, medium, offer_hand, one_line};

/// One line of a menu. Clicking it closes the menu.
#[must_use = "a menu item only appears with `ui.add`"]
pub struct MenuItem<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    shortcut: Text<'a>,
    checked: bool,
    destructive: bool,
    keeps_open: bool,
    /// It opens another menu.
    pub(super) leads_on: bool,
}

impl<'a> MenuItem<'a> {
    /// An item with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: "".into(),
            checked: false,
            destructive: false,
            keeps_open: false,
            leads_on: false,
        }
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows a shortcut. The program has to react to the keys itself.
    pub fn shortcut(mut self, keys: impl Into<Text<'a>>) -> Self {
        self.shortcut = keys.into();
        self
    }

    /// Shows a check mark.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = on;
        self
    }

    /// Shows it in red, for actions that destroy something.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Leaves the menu open after a click, for items that are switched on and off.
    pub fn keep_open(mut self) -> Self {
        self.keeps_open = true;
        self
    }
}

/// Whether the user pressed elsewhere, such as on the button of the menu, slid to this place and
/// let go there.
fn slid_to(ui: &Ui, place: Rect) -> bool {
    let input = &ui.ctx.input;
    let (start, lets_go) = (input.press_origin, input.released && !input.canceled);
    let seen = place.intersect(ui.clip());
    let there = input.pointer.is_some_and(|p| seen.contains(p) && start.distance(p) > 12.0);
    ui.is_enabled() && lets_go && ui.ctx.may_lift() && there && !place.contains(start)
}

impl MenuItem<'_> {
    fn draw(&self, ui: &mut Ui, r: &Response, open: bool) {
        let hover = fade(ui.ctx, r.id.with("hover"), r.hovered || open);
        let s = ui.surface;
        let ink = if self.destructive { ui.ctx.theme.danger } else { s.text() };
        let (style, small) = (medium(ui.ctx.theme.body_size), ui.ctx.theme.caption());
        let keys = ui.layout_text(&self.shortcut, &small, None);
        let taken = 24.0
            + if self.icon.is_some() { 30.0 } else { 0.0 }
            + if self.checked { 24.0 } else { 0.0 }
            + if self.leads_on { 20.0 } else { 0.0 }
            + if self.shortcut.is_empty() { 0.0 } else { keys.size.x + 12.0 };
        let label = one_line(ui, &self.label, &style, r.rect.width() - taken);
        let (y, mut x) = (r.rect.center().y, r.rect.min.x + 12.0);
        let corners = ui.ctx.theme.corners(14.0, r.rect.size());
        let mut painter = ui.painter();
        painter.fill(r.rect, corners, s.fill().fade(hover));
        if let Some(icon) = self.icon {
            painter.icon(vec2(x + 9.0, y), 18.0, icon, ink);
            x += 30.0;
        }
        painter.text(vec2(x, y - label.size.y * 0.5), &label, ink);
        let mut end = r.rect.max.x - 12.0;
        if self.leads_on {
            painter.icon(vec2(end - 6.0, y), 14.0, Icon::ChevronRight, s.secondary());
            end -= 20.0;
        }
        if self.checked {
            painter.icon(vec2(end - 8.0, y), 16.0, Icon::Check, ink);
            end -= 24.0;
        }
        painter.text(vec2(end - keys.size.x, y - keys.size.y * 0.5), &keys, s.secondary());
        let corners = ui.ctx.theme.corners(10.5, r.rect.size());
        ui.focus_ring(r.id, r.rect.shrink(3.5), corners);
    }

    /// Lets a press slide to it from another one, and closes the menu around it once it is chosen.
    fn choose(&self, ui: &mut Ui, r: &mut Response) {
        let menu = ui.ctx.try_get::<Shown>(shown_key());
        if r.pressed
            && let Some(m) = menu
        {
            ui.ctx.set(shown_key(), Shown { slides: true, ..m });
        }
        r.clicked |= menu.is_some_and(|m| m.ready && m.slides) && slid_to(ui, r.rect);
        if r.clicked && !self.keeps_open && !self.leads_on {
            close_shown(ui);
        }
        if self.checked && menu.is_some_and(|m| m.new) {
            start_at(ui, r.rect);
        }
    }
}

impl MenuItem<'_> {
    /// Places the item and draws it. `open` tells whether the menu that it leads to is there.
    pub(super) fn place(&self, ui: &mut Ui, open: impl FnOnce(&Ui, &Response) -> bool) -> Response {
        let id = ui.name(("item", &*self.label));
        let size = vec2(ui.available_width(), ui.ctx.theme.dense(36.0));
        let mut r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        self.choose(ui, &mut r);

        let open = open(ui, &r);
        self.draw(ui, &r, open);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::MenuItem, r.rect, &*self.label);
            let node = if self.leads_on { node.expanded(open) } else { node };
            if self.checked { node.selected(true) } else { node }
        });
        r
    }
}

impl Widget for MenuItem<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        self.place(ui, |_, _| false)
    }
}
