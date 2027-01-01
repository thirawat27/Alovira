//! Bubbles that grow out of a control, and the menus made of them.

mod button;
mod item;
mod submenu;

use alovira_core::input::Key;
use alovira_core::spring::{Spring, SpringRect};
use alovira_core::{
    Context, Corners, Id, Motion, Order, Part, Rect, Response, Sense, Ui, Vec2, vec2,
};

pub use self::button::MenuButton;
pub(crate) use self::button::combo;
pub use self::item::MenuItem;
use crate::scroll::fitted;
use crate::util::{glass, keep_inside, mix, on_glass, smoothstep};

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

/// Closes the popup whose content is being shown, with the menus that it opened from.
pub(crate) fn close_shown(ui: &mut Ui) {
    let mut next = ui.ctx.try_get::<Shown>(shown_key()).map(|s| s.id);
    while let Some(id) = next {
        ui.ctx.set_open(id, false);
        next = ui.ctx.try_get::<Outer>(id.with("outer")).map(|o| o.0);
    }
}

/// The menu that a menu opened from.
#[derive(Clone, Copy)]
struct Outer(Id);

/// Where a bubble goes.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// Over its control, which it takes the place of.
    Over,
    /// Below or above its control.
    Beside,
    /// To the right or the left of the item of a menu.
    Next,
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
    popup_at(ui, id, anchor, width, Side::Over, content)
}

/// Like [`popup`], for a bubble that stays clear of the anchor, below or above it.
pub(crate) fn popup_beside<R>(
    ui: &mut Ui,
    id: Id,
    anchor: Rect,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    popup_at(ui, id, anchor, width, Side::Beside, content)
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
    popup_at(ui, id, target.rect, width, Side::Beside, |ui| {
        ui.padded(8.0, |ui| {
            ui.spacing = ui.ctx.theme.spacing;
            content(ui)
        })
        .inner
    })
}

/// Distance of a bubble from its control, from the edge of the window, and of its content.
const GAP: f32 = 8.0;

/// Like [`popup`], on this side of the anchor.
fn popup_at<R>(
    ui: &mut Ui,
    id: Id,
    anchor: Rect,
    width: f32,
    side: Side,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    // What it grows out of. Beside a control it starts behind it.
    let source = match side {
        Side::Over => anchor,
        Side::Beside => anchor.scale(0.8),
        Side::Next => submenu::source(ui.ctx.safe_area(), anchor, width),
    };
    let mut s = State::load(ui.ctx, id, source, anchor)?;
    let open = s.open;

    let (screen, size) = (ui.ctx.safe_area(), vec2(width, s.height));
    let full = match side {
        Side::Next => submenu::place(screen, anchor, size),
        _ => full_place(screen, anchor, size, side == Side::Beside),
    };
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
    let corners = mix(anchor.height() * 0.5, 22.0, t).min(shape.height() * 0.5);
    let corners = ui.ctx.theme.corners_of(Part::Menu, corners, shape.size());
    let thick = ui.ctx.theme.material_of(Part::Menu);
    let regular = ui.ctx.theme.material_of(Part::Button);
    let surface = on_glass(&ui.ctx.theme);
    let (mut covered, mut escaped) = (false, false);
    let result = ui.layer(Order::Popup, id, full, surface, |ui| {
        covered = ui.ctx.is_covered();
        ui.interact(id.with("body"), shape, Sense::Hover);
        let mut g = glass(shape, corners, regular.lerp(thick, t));
        g.presence = presence;
        ui.surface = ui.glass(id.with("glass"), g, false);
        if !open && seen(t) <= 0.01 {
            return None;
        }
        let inner = s.show_content(ui, id, full, (corners, presence), content);
        if open {
            s.walk(ui, side == Side::Next);
            escaped = ui.ctx.take_escape();
        }
        Some(inner)
    });

    if open && (escaped || (!covered && s.is_left(ui.ctx, shape.union(anchor)))) {
        ui.ctx.set_open(id, false);
    }
    ui.ctx.set(id, s);
    result.inner
}

/// How far the content can be seen once a bubble formed by `t`.
fn seen(t: f32) -> f32 {
    smoothstep(0.30, 0.85, t)
}

/// Place of a bubble that is open: where there is room for it, and inside of the window.
pub(crate) fn full_place(screen: Rect, anchor: Rect, size: Vec2, beside: bool) -> Rect {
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
    /// The state in this frame, unless the bubble is gone or cannot be seen.
    fn load(ctx: &mut Context, id: Id, source: Rect, anchor: Rect) -> Option<Self> {
        let (open, frame, focus) = (ctx.is_open(id), ctx.frame(), ctx.focus());
        let kept = ctx.try_get::<Self>(id);
        let mut s = kept.or_else(|| open.then(|| Self::new(source, anchor, frame, focus)))?;
        if ctx.is_hidden() {
            return None;
        }
        s.follow(anchor);
        if open && !s.open {
            // It opens again before it was gone.
            (s.opened, s.opener, s.slides) = (frame, focus, true);
        }
        s.open = open;
        if ctx.input.pressed && frame != s.opened {
            s.slides = false;
        }
        if !open && s.inside.take().is_some_and(|i| focus == Some(i)) {
            ctx.set_focus(s.opener);
        }
        Some(s)
    }

    /// Shows the content in the glass, as far as both have formed. `full` is the place of the
    /// bubble once it is open.
    fn show_content<R>(
        &mut self,
        ui: &mut Ui,
        id: Id,
        full: Rect,
        (corners, presence): (Corners, f32),
        content: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let (shape, t) = (self.shape.value(), self.t.value.clamp(0.0, 1.0));
        let (open, seen) = (self.open, seen(t));
        let place = full.translate((shape.center() - full.center()) * 0.6);
        let clip = shape.shrink(1.0);
        let content = |ui: &mut Ui| {
            ui.spacing = 2.0;
            content(ui)
        };
        let area = (place.shrink(GAP), GAP);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), place, area, content);
        let content = |ui: &mut Ui| ui.clipped(clip, |ui| ui.reachable(open, content));
        let (new, ready) = (ui.ctx.frame() == self.opened, seen > 0.6);
        let shown = Shown { id, new, ready, slides: self.slides };
        let ((inner, height), shown) = noted(ui, shown, |ui| ui.faded(seen, content));
        self.slides = shown.slides;
        let soft = 10.0 * (1.0 - smoothstep(0.30, 0.95, t));
        ui.painter().blur(clip, corners, soft, presence);
        if (height - self.height).abs() > 0.5 {
            self.height = height;
            ui.ctx.request_relayout();
        }
        inner
    }

    /// Whether the user clicked outside of `reach`, the bubble and its control.
    fn is_left(&self, ctx: &Context, reach: Rect) -> bool {
        let clicked = ctx.input.pressed || ctx.input.secondary_clicked;
        let outside = ctx.input.pointer.is_none_or(|p| !reach.contains(p));
        clicked && outside && ctx.frame() > self.opened + 1
    }

    fn new(source: Rect, anchor: Rect, opened: u64, opener: Option<Id>) -> Self {
        let (shape, t) = (SpringRect::new(source), Spring::new(0.0));
        // The height is a guess, until that of the content is known.
        let (open, slides, inside) = (true, true, None);
        Self { shape, t, height: 60.0, anchor, opened, open, slides, opener, inside }
    }

    /// Moves the focus through the content with the arrow keys that nothing in it took, unless
    /// something elsewhere on the page has the focus. In a menu that another one opened, the keys only belong to
    /// it once the focus is there.
    fn walk(&mut self, ui: &mut Ui, second: bool) {
        let inside = ui.ctx.has_focus_here();
        let focus = ui.ctx.focus();
        if inside || (!second && (focus.is_none() || focus == self.opener)) {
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
