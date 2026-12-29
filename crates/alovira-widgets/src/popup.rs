//! Bubbles that grow out of a control, and the menus made of them.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::{Spring, SpringRect};
use alovira_core::{
    Context, Corners, Icon, Id, Motion, Order, Rect, Response, Sense, Ui, Vec2, Widget, vec2,
};

use crate::press::press;
use crate::scroll::{fitted, start_at};
use crate::util::{
    Text, fade, glass, keep_inside, medium, mix, offer_hand, on_glass, one_line, room, semibold,
    smoothstep,
};

#[derive(Clone, Copy)]
struct State {
    shape: SpringRect,
    t: Spring,
    height: f32,
    anchor: Rect,
    opened: u64,
    /// It is open, and not on its way out.
    open: bool,
    /// Letting go of the press on an item chooses it. That press opened the menu or began on
    /// another item, and did not select text or move a scroll bar in here.
    slides: bool,
    /// What had the focus when it opened, and what has it in here.
    opener: Option<Id>,
    inside: Option<Id>,
}

/// The popup whose content is being shown, so that a menu item can close it.
#[derive(Clone, Copy)]
struct Shown {
    id: Id,
    /// It has just been opened.
    new: bool,
    ready: bool,
    slides: bool,
}

fn shown_key() -> Id {
    Id::new("popup being shown")
}

/// Closes the popup whose content is being shown.
pub(crate) fn close_shown(ui: &mut Ui) {
    if let Some(s) = ui.ctx.try_get::<Shown>(shown_key()) {
        ui.ctx.set_open(s.id, false);
    }
}

/// How far the glass of a popup has formed, 0 to 1. The control below it fades by this.
pub(crate) fn presence(ctx: &mut Context, id: Id) -> f32 {
    ctx.try_get::<State>(id).map_or(0.0, |s| smoothstep(0.0, 0.4, s.t.value))
}

/// Shows a bubble that grows out of `anchor` while [`Context::is_open`] is true for `id`. It
/// closes when the user clicks elsewhere or presses Escape.
pub fn popup<R>(
    ui: &mut Ui,
    id: Id,
    anchor: Rect,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    popup_at(ui, id, anchor, width, false, content)
}

/// Like [`popup`], for a bubble that stays clear of the anchor, below or above it.
pub(crate) fn popup_beside<R>(
    ui: &mut Ui,
    id: Id,
    anchor: Rect,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    popup_at(ui, id, anchor, width, true, content)
}

/// Opens a bubble next to a widget when that is clicked, and closes it with the next click.
pub(crate) fn popover<R>(
    ui: &mut Ui,
    target: &Response,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = target.id.with("popover");
    if target.clicked {
        let open = ui.ctx.is_open(id);
        ui.ctx.set_open(id, !open);
    }
    popup_at(ui, id, target.rect, width, true, |ui| {
        ui.padded(8.0, |ui| {
            ui.spacing = ui.ctx.theme.spacing;
            content(ui)
        })
        .inner
    })
}

/// Distance of a bubble from its control, from the edge of the window, and of its content.
const GAP: f32 = 8.0;

/// Like [`popup`]. With `beside`, the bubble stays clear of the anchor, below or above it.
fn popup_at<R>(
    ui: &mut Ui,
    id: Id,
    anchor: Rect,
    width: f32,
    beside: bool,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    // What it grows out of. Beside a control it starts behind it.
    let source = if beside { anchor.scale(0.8) } else { anchor };
    let open = ui.ctx.is_open(id);
    let frame = ui.ctx.frame();
    let (kept, focus) = (ui.ctx.try_get::<State>(id), ui.ctx.focus());
    let mut s = kept.or_else(|| open.then(|| State::new(source, anchor, frame, focus)))?;
    if ui.ctx.is_hidden() {
        return None;
    }
    s.follow(anchor);
    if open && !s.open {
        // It opens again before it was gone.
        (s.opened, s.opener, s.slides) = (frame, focus, true);
    }
    s.open = open;
    if ui.ctx.input.pressed && frame != s.opened {
        s.slides = false;
    }
    if !open && s.inside.take().is_some_and(|i| focus == Some(i)) {
        ui.ctx.set_focus(s.opener);
    }

    let full = full_place(ui.ctx.screen(), anchor, vec2(width, s.height), beside);
    let moving = s.step(ui.ctx, open, if open { full } else { source });
    let t = s.t.value.clamp(0.0, 1.0);
    if !open && (!moving || t < 0.01) {
        ui.ctx.take::<State>(id);
        ui.ctx.request_repaint();
        return None;
    }
    if moving {
        ui.ctx.request_repaint();
    }

    let shape = s.shape.value();
    let presence = smoothstep(0.0, 0.4, t);
    let seen = smoothstep(0.30, 0.85, t);
    let corners = mix(anchor.height() * 0.5, 22.0, t).min(shape.height() * 0.5);
    let corners = ui.ctx.theme.corners(corners, shape.size());
    let (regular, thick) = (ui.ctx.theme.regular, ui.ctx.theme.thick);
    let surface = on_glass(&ui.ctx.theme);
    let (mut covered, mut escaped) = (false, false);
    let result = ui.layer(Order::Popup, id, full, surface, |ui| {
        covered = ui.ctx.is_covered();
        ui.interact(id.with("body"), shape, Sense::Hover);
        let mut g = glass(shape, corners, regular.lerp(thick, t));
        g.presence = presence;
        ui.surface = ui.glass(id.with("glass"), g, false);
        if !open && seen <= 0.01 {
            return None;
        }
        let place = full.translate((shape.center() - full.center()) * 0.6);
        let clip = shape.shrink(1.0);
        let content = |ui: &mut Ui| {
            ui.spacing = 2.0;
            content(ui)
        };
        let area = (place.shrink(GAP), GAP);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), place, area, content);
        let content = |ui: &mut Ui| ui.clipped(clip, |ui| ui.reachable(open, content));
        let (new, ready) = (frame == s.opened, seen > 0.6);
        let shown = Shown { id, new, ready, slides: s.slides };
        let ((inner, height), shown) = noted(ui, shown, |ui| ui.faded(seen, content));
        s.slides = shown.slides;
        let soft = 10.0 * (1.0 - smoothstep(0.30, 0.95, t));
        ui.painter().blur(clip, corners, soft, presence);
        if (height - s.height).abs() > 0.5 {
            s.height = height;
            ui.ctx.request_relayout();
        }
        if open {
            s.walk(ui);
            escaped = ui.ctx.take_escape();
        }
        Some(inner)
    });

    if open {
        let outside = (ui.ctx.input.pressed || ui.ctx.input.secondary_clicked)
            && frame > s.opened + 1
            && !covered
            && ui.ctx.input.pointer.is_none_or(|p| !shape.union(anchor).contains(p));
        if outside || escaped {
            ui.ctx.set_open(id, false);
        }
    }
    ui.ctx.set(id, s);
    result.inner
}

/// Place of a bubble that is open: where there is room for it, and inside of the window.
fn full_place(screen: Rect, anchor: Rect, size: Vec2, beside: bool) -> Rect {
    let size = size.min(screen.shrink(GAP).size()).max(Vec2::splat(4.0 * GAP));
    let place = if beside {
        let below = screen.max.y - GAP - (anchor.max.y + GAP);
        let above = anchor.min.y - GAP - (screen.min.y + GAP);
        let under = size.y <= below || below >= above;
        let y = if under { anchor.max.y + GAP } else { anchor.min.y - GAP - size.y };
        vec2(anchor.center().x - 0.5 * size.x, y)
    } else {
        let fits_below = anchor.max.y + 6.0 + size.y <= screen.max.y - GAP;
        let fits_above = anchor.max.y - size.y >= screen.min.y + GAP;
        let y = if fits_below || !fits_above { anchor.min.y } else { anchor.max.y - size.y };
        let left = anchor.center().x < screen.center().x;
        let x = if left { anchor.min.x } else { anchor.max.x - size.x };
        vec2(x, y)
    };
    keep_inside(Rect::from_min_size(place, size), screen.shrink(GAP))
}

impl State {
    fn new(source: Rect, anchor: Rect, opened: u64, opener: Option<Id>) -> Self {
        let (shape, t) = (SpringRect::new(source), Spring::new(0.0));
        // The height is a guess, until that of the content is known.
        let (open, slides, inside) = (true, true, None);
        Self { shape, t, height: 60.0, anchor, opened, open, slides, opener, inside }
    }

    /// Moves the focus through the content with the arrow keys that nothing in it took, unless
    /// something elsewhere on the page has the focus.
    fn walk(&mut self, ui: &mut Ui) {
        let inside = ui.ctx.has_focus_here();
        let focus = ui.ctx.focus();
        if inside || focus.is_none() || focus == self.opener {
            for (key, by) in [(Key::Down, 1), (Key::Up, -1)] {
                while ui.ctx.input.take_key(key) {
                    ui.ctx.move_focus(by);
                }
            }
        }
        self.inside = ui.ctx.focus().filter(|_| ui.ctx.has_focus_here());
    }

    /// Scrolling or dragging the control carries its bubble along.
    fn follow(&mut self, anchor: Rect) {
        let moved = anchor.center() - self.anchor.center();
        self.shape.center.x.value += moved.x;
        self.shape.center.y.value += moved.y;
        self.anchor = anchor;
    }

    /// Moves toward `target`, open or closed. Returns whether it is still on its way.
    fn step(&mut self, ctx: &mut Context, open: bool, target: Rect) -> bool {
        let (center, size, fade, goal) = if open {
            (Motion::new(0.36, 0.80), Motion::new(0.40, 0.72), Motion::new(0.30, 1.0), 1.0)
        } else {
            (Motion::new(0.30, 0.95), Motion::new(0.30, 0.95), Motion::new(0.24, 1.0), 0.0)
        };
        let dt = ctx.dt();
        let moving = self.shape.step(target, ctx.motion(center), ctx.motion(size), dt);
        self.t.step(goal, ctx.motion(fade), dt) | moving
    }
}

/// Runs `f` while `shown` is known as the popup whose content is being shown. Returns what became
/// of that as well.
fn noted<R>(ui: &mut Ui, shown: Shown, f: impl FnOnce(&mut Ui) -> R) -> (R, Shown) {
    let before = ui.ctx.try_get::<Shown>(shown_key());
    ui.ctx.set(shown_key(), shown);
    let result = f(ui);
    let after = ui.ctx.take(shown_key()).unwrap_or(shown);
    if let Some(b) = before {
        ui.ctx.set(shown_key(), b);
    }
    (result, after)
}

/// One line of a menu. Clicking it closes the menu.
#[must_use = "a menu item only appears with `ui.add`"]
pub struct MenuItem<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    shortcut: Text<'a>,
    checked: bool,
    destructive: bool,
    keeps_open: bool,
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

impl Widget for MenuItem<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("item", &*self.label));
        let mut r = ui.allocate_response(id, vec2(ui.available_width(), 36.0), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let menu = ui.ctx.try_get::<Shown>(shown_key());
        if r.pressed
            && let Some(m) = menu
        {
            ui.ctx.set(shown_key(), Shown { slides: true, ..m });
        }
        // Press on the menu button, slide to an item and let go there.
        if ui.is_enabled()
            && ui.ctx.input.released
            && !ui.ctx.input.canceled
            && !r.clicked
            && ui.ctx.may_lift()
            && menu.is_some_and(|m| m.ready && m.slides)
            && let Some(p) = ui.ctx.input.pointer
            && r.rect.intersect(ui.clip()).contains(p)
        {
            let start = ui.ctx.input.press_origin;
            r.clicked = !r.rect.contains(start) && start.distance(p) > 12.0;
        }
        if r.clicked
            && !self.keeps_open
            && let Some(m) = menu
        {
            ui.ctx.set_open(m.id, false);
        }
        if self.checked && menu.is_some_and(|m| m.new) {
            start_at(ui, r.rect);
        }

        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let s = ui.surface;
        let ink = if self.destructive { ui.ctx.theme.danger } else { s.text() };
        let (style, small) = (medium(ui.ctx.theme.body_size), ui.ctx.theme.caption());
        let keys = ui.layout_text(&self.shortcut, &small, None);
        let taken = 24.0
            + if self.icon.is_some() { 30.0 } else { 0.0 }
            + if self.checked { 24.0 } else { 0.0 }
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
        if self.checked {
            painter.icon(vec2(end - 8.0, y), 16.0, Icon::Check, ink);
            end -= 24.0;
        }
        painter.text(vec2(end - keys.size.x, y - keys.size.y * 0.5), &keys, s.secondary());
        let corners = ui.ctx.theme.corners(10.5, r.rect.size());
        ui.focus_ring(id, r.rect.shrink(3.5), corners);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::MenuItem, r.rect, self.label);
            if self.checked { node.selected(true) } else { node }
        });
        r
    }
}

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

    /// Shows the button and, while it is open, the menu. Returns what the menu returned.
    pub fn show<R>(self, ui: &mut Ui, menu: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.show_with_button(ui, menu).1
    }

    /// The same, with the response of the button.
    pub(crate) fn show_with_button<R>(
        self,
        ui: &mut Ui,
        menu: impl FnOnce(&mut Ui) -> R,
    ) -> (Response, Option<R>) {
        let key = self.name.as_deref().unwrap_or(&self.label);
        let id = ui.name(("menu", key, self.icon));
        let height = ui.ctx.theme.control_height;
        let style = semibold(ui.ctx.theme.body_size);
        let icon = if self.icon.is_some() { 17.0 } else { 0.0 };
        let gap = if self.icon.is_some() && !self.label.is_empty() { 7.0 } else { 0.0 };
        let arrows = if self.chevron { 18.0 } else { 0.0 };
        let room = room(ui).max(self.min_width) - icon - gap - arrows - 30.0;
        let label = (!self.label.is_empty()).then(|| one_line(ui, &self.label, &style, room));
        let content = label.as_ref().map_or(0.0, |l| l.size.x) + icon + gap;
        let from_left = label.is_some() && self.min_width > 0.0;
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
        let corners = ui.ctx.theme.corners(Corners::Capsule, p.rect.size());
        let surface = if ui.surface.glass {
            let fill = ui.surface.fill().fade(fade * (1.0 + 0.5 * p.hover));
            ui.painter().fill(p.rect, corners, fill);
            ui.surface
        } else {
            let mut g = glass(p.rect, corners, ui.ctx.theme.regular);
            p.apply(&mut g);
            g.presence = fade;
            ui.glass(id, g, true)
        };
        let (ink, k) = (surface.text(), p.scale);
        let center = p.rect.center();
        let start = if from_left {
            p.rect.min.x + 15.0 * k
        } else {
            center.x - (content + arrows) * k * 0.5
        };
        let mut painter = ui.painter().faded(fade);
        if let Some(i) = self.icon {
            painter.icon(vec2(start + icon * k * 0.5, center.y), icon * k, i, ink);
        }
        if let Some(l) = &label {
            let at = vec2(start + (icon + gap) * k, center.y - l.size.y * k * 0.5);
            painter.text_scaled(at, l, ink, k);
        }
        if self.chevron {
            let at = vec2(p.rect.max.x - 18.0 * k, center.y);
            painter.icon(at, 15.0 * k, Icon::ChevronUpDown, surface.secondary());
        }
        ui.focus_ring(id, p.rect, corners);
        let (open, menu_word) = (ui.ctx.is_open(popup_id), ui.ctx.theme.words.menu);
        ui.describe(|| {
            let role = if self.chevron { Role::ComboBox } else { Role::Button };
            let name = match (&self.name, self.icon) {
                (Some(n), _) => n.to_string(),
                (None, Some(i)) if self.label.is_empty() => i.label().into(),
                (None, None) if self.label.is_empty() => menu_word.into(),
                _ => self.label.to_string(),
            };
            let node = AccessNode::new(id, role, r.rect, name).expanded(open);
            if self.chevron { node.value(self.label.to_string()) } else { node }
        });
        let menu_width = if self.narrow { self.menu_width } else { self.menu_width.max(width) };
        let shown = popup(ui, popup_id, p.rect, menu_width, menu);
        (r, shown)
    }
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

/// Shows a menu where a widget was clicked with the secondary button.
pub(crate) fn context_menu<R>(
    ui: &mut Ui,
    target: &Response,
    width: f32,
    menu: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = target.id.with("context menu");
    let place = id.with("place");
    if target.secondary_clicked {
        let at = target.pointer.unwrap_or(target.rect.center());
        ui.ctx.take::<State>(id);
        ui.ctx.set(place, at);
        ui.ctx.set_open(id, true);
    }
    let at: Vec2 = ui.ctx.try_get(place)?;
    popup(ui, id, Rect::from_center_size(at, Vec2::splat(18.0)), width, menu)
}
