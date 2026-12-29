//! Rows of a list that can be pulled aside to reach what can be done with them.

use std::hash::Hash;
use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{Color, Corners, Icon, Id, Motion, Rect, Response, Sense, Ui, Vec2, rect, vec2};

use crate::popup::{MenuItem, context_menu};
use crate::press::rubber;
use crate::util::{Text, fade, offer_hand, semibold, speed_by_hand};

/// A row that shows actions when it is pulled to the left, with the pointer or two fingers on a
/// touch pad. Pulling it all the way does the last one. The same actions are in a menu for the
/// secondary button, and the arrow keys open and close the row.
///
/// ```
/// use alovira_core::{Color, Icon, Ui};
/// use alovira_widgets::{Swipe, Widgets};
///
/// fn letters(ui: &mut Ui, letters: &mut Vec<String>) {
///     let mut gone = None;
///     for (i, letter) in letters.iter().enumerate() {
///         let row = Swipe::new(letter)
///             .action(Icon::Star, "Mark", Color::ORANGE)
///             .action(Icon::Trash, "Delete", Color::RED);
///         if row.show(ui, |ui| _ = ui.label(letter)) == Some(1) {
///             gone = Some(i);
///         }
///     }
///     if let Some(i) = gone {
///         letters.remove(i);
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a row only appears with `show`"]
pub struct Swipe<'a> {
    key: Id,
    actions: Vec<(Icon, Text<'a>, Color)>,
}

#[derive(Clone, Copy, Default)]
struct State {
    /// How far the row is pulled to the left.
    x: Spring,
    open: bool,
    /// The pull when the press began.
    grab: f32,
    pulled: bool,
    height: f32,
    /// When fingers last moved it, if they did not let go yet.
    scrolled: Option<f64>,
}

/// How far the hand went to the side since it was put down, and whether it went mostly there.
fn pulled(ui: &Ui) -> (f32, bool) {
    let pull = ui.ctx.input.pointer.map_or(Vec2::ZERO, |p| p - ui.ctx.input.press_origin);
    let sideways = pull.x.abs() > 6.0 && pull.x.abs() > pull.y.abs();
    (pull.x, sideways)
}

impl State {
    /// Shows what is in the row, pulled to the left by `x`. Returns its height.
    fn show_content(
        &mut self,
        ui: &mut Ui,
        id: Id,
        row: Rect,
        x: f32,
        content: impl FnOnce(&mut Ui),
    ) -> f32 {
        let pull = vec2(x, 0.0);
        let place = Rect::from_min_max(row.min - pull, ui.available().max - pull);
        // At rest nothing is cut off, so that widgets may swell and cast shadows.
        let clip = if x == 0.0 {
            Rect::EVERYTHING
        } else {
            Rect::from_min_max(vec2(row.min.x, f32::MIN), vec2(row.max.x - x, f32::MAX))
        };
        let placed = ui.clipped(clip, |ui| ui.at(id.with("content"), place, content));
        let height = placed.rect.height();
        if (height - self.height).abs() > 0.5 {
            self.height = height;
            ui.ctx.request_relayout();
        }
        height
    }

    /// The arrow keys open and close the row. A click elsewhere or another open row closes it.
    fn use_keys(&mut self, ui: &mut Ui, r: &Response) {
        let first = r.focused && ui.ctx.shows_focus(r.id);
        if first && ui.ctx.input.take_key(Key::Left) {
            self.open = true;
            ui.ctx.set(open_row(), Some(r.id));
        }
        if first && ui.ctx.input.take_key(Key::Right) {
            self.open = false;
        }
        let pointer = ui.ctx.input.pointer;
        let elsewhere = ui.ctx.input.pressed && pointer.is_none_or(|p| !r.rect.contains(p));
        if self.open && (elsewhere || ui.ctx.get::<Option<Id>>(open_row()) != Some(r.id)) {
            self.open = false;
        }
    }
}

/// Name of the place that keeps which row is open. There is only one at a time.
fn open_row() -> Id {
    Id::new("open swipe row")
}

impl<'a> Swipe<'a> {
    const WIDTH: f32 = 76.0;
    const GAP: f32 = 6.0;
    /// How long fingers have to rest until the row goes where it belongs.
    const REST: f64 = 0.12;

    /// A row with a key that tells it apart from the others of its list.
    pub fn new(key: impl Hash) -> Self {
        Self { key: Id::new(key), actions: Vec::new() }
    }

    /// Adds an action. They go from left to right.
    pub fn action(mut self, icon: Icon, name: impl Into<Text<'a>>, color: Color) -> Self {
        self.actions.push((icon, name.into(), color));
        self
    }

    /// Shows the row. Returns the index of the action that was chosen.
    pub fn show(self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) -> Option<usize> {
        let id = ui.name(("swipe", self.key));
        let mut s: State = ui.ctx.get(id);
        let cursor = ui.cursor();
        let row = rect(cursor.x, cursor.y, ui.available_width(), s.height);
        let mut chosen = None;

        // It is registered first, so what lies in the row gets its clicks, but not the pull.
        let (pull, sideways) = pulled(ui);
        let enabled = ui.is_enabled() && !self.actions.is_empty();
        if sideways && enabled {
            ui.ctx.take_press(id, row.intersect(ui.clip()));
        }
        let r = ui.interact(id, row, Sense::Drag);
        if enabled {
            ui.focusable(&r);
            // Its actions are in a menu, which a screen reader has to find.
            ui.describe(|| AccessNode::new(id, Role::ListItem, row, ""));
            if self.pull(ui, &mut s, &r, sideways, pull) {
                chosen = Some(self.actions.len() - 1);
            }
            s.use_keys(ui, &r);
        } else {
            s.scrolled = None;
        }
        self.settle(ui, &mut s, &r);

        let ppp = ui.ctx.pixels_per_point();
        let x = (s.x.value * ppp).round() / ppp;
        if x > 0.5 {
            self.draw_actions(ui, id, row, x);
        }
        let height = s.show_content(ui, id, row, x, content);
        ui.allocate(vec2(row.width(), height));
        ui.focus_ring(id, row, 10.0);
        if x > 0.5 && enabled {
            chosen = self.buttons(ui, id, row, x).or(chosen);
        }
        if enabled {
            chosen = context_menu(ui, &r, 190.0, |ui| self.menu(ui)).flatten().or(chosen);
        }
        if chosen.is_some() {
            s.open = false;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        chosen
    }

    /// How far the row is pulled when all actions have their width.
    fn width(&self) -> f32 {
        self.actions.len() as f32 * (Self::WIDTH + Self::GAP)
    }

    /// Follows the pointer or the fingers on a touch pad, and decides where the row belongs when
    /// they let go. `by` is how far the pointer is from where it was pressed. Returns whether the
    /// row was pulled all the way.
    fn pull(&self, ui: &mut Ui, s: &mut State, r: &Response, sideways: bool, by: f32) -> bool {
        let (row, now, dt) = (r.rect, ui.ctx.time(), ui.ctx.dt());
        let wheel = ui.ctx.wheel(r.id, row.intersect(ui.clip()), true, false).x;
        let limit = |x: f32| if x < 0.0 { rubber(x, 24.0) } else { x.min(row.width()) };
        if ui.ctx.input.pressed {
            (s.grab, s.pulled, s.scrolled) = (s.x.value, false, None);
        }
        if r.held {
            s.pulled |= sideways;
            if s.pulled {
                let x = limit(s.grab - by);
                let speed = speed_by_hand(s.x.velocity, x - s.x.value, dt);
                (s.x.value, s.x.velocity) = (x, speed);
            }
        }
        if wheel != 0.0 && !r.held {
            s.scrolled = Some(now);
            s.x = Spring::new(limit(s.x.value - wheel));
        }
        let mut let_go = false;
        if let Some(t) = s.scrolled {
            let left = Self::REST - (now - t);
            let_go = left <= 0.0;
            ui.ctx.request_repaint_after(Duration::from_secs_f64(left.max(0.001)));
        }
        if !let_go && !(r.released && s.pulled) {
            return false;
        }
        let most = self.width();
        // Only the hand can pull it all the way, because fingers on a pad slide on.
        let by_hand = !let_go && !ui.ctx.input.canceled;
        let all_the_way = s.x.value > (0.6 * row.width()).max(most + 40.0) && by_hand;
        s.open = !all_the_way && s.x.value + 0.1 * s.x.velocity > 0.5 * most;
        s.scrolled = None;
        if s.open {
            ui.ctx.set(open_row(), Some(r.id));
        }
        all_the_way
    }

    /// Glides to where the row belongs while nothing holds it.
    fn settle(&self, ui: &mut Ui, s: &mut State, r: &Response) {
        let moved_by_hand = (r.held && s.pulled) || s.scrolled.is_some();
        let motion = ui.ctx.motion(Motion::new(0.34, 0.86));
        let goal = if s.open { self.width() } else { 0.0 };
        if moved_by_hand || s.x.step_within(goal, motion, ui.ctx.dt(), 0.05) {
            ui.ctx.request_repaint();
        }
    }

    /// The same actions in a menu. Returns the one that was picked.
    fn menu(&self, ui: &mut Ui) -> Option<usize> {
        let mut picked = None;
        for (i, (icon, name, color)) in self.actions.iter().enumerate() {
            let item = MenuItem::new(&**name).icon(*icon);
            let item = if [Color::RED, ui.ctx.theme.danger].contains(color) {
                item.destructive()
            } else {
                item
            };
            if ui.add(item).clicked {
                picked = Some(i);
            }
        }
        picked
    }

    /// Where an action is while the row is pulled by `x`.
    fn place(&self, row: Rect, x: f32, i: usize) -> Rect {
        let n = self.actions.len() as f32;
        let width = x / n;
        let left = row.max.x - x + width * i as f32 + Self::GAP;
        rect(left, row.min.y, (width - Self::GAP).max(0.0), row.height())
    }

    fn draw_actions(&self, ui: &mut Ui, id: Id, row: Rect, x: f32) {
        let seen = (x / (0.6 * Self::WIDTH)).clamp(0.0, 1.0);
        for (i, (icon, name, color)) in self.actions.iter().enumerate() {
            let r = self.place(row, x, i);
            let hovered = ui.ctx.get::<bool>(id.with((i, "over")));
            let light = fade(ui.ctx, id.with((i, "hover")), hovered);
            let text = ui.layout_text(name, &semibold(11.0).max_lines(1), Some(Self::WIDTH));
            // A name goes below the icon where there is room for both.
            let named = r.height() >= 46.0 && text.size.x < Self::WIDTH - Self::GAP - 4.0;
            let up = if named { 8.0 } else { 0.0 };
            let ink = color.contrasting();
            let radius = 12.0f32.min(0.5 * r.width());
            let corners = ui.ctx.theme.corners(Corners::Smooth(radius), r.size());
            let mut painter = ui.painter().faded(seen).clipped(r);
            painter.fill(r, corners, color.lerp(Color::WHITE, 0.14 * light));
            painter.icon(r.center() - vec2(0.0, up), 19.0, *icon, ink);
            if named {
                let at = Rect::from_center_size(r.center() + vec2(0.0, 13.0), Vec2::ZERO);
                painter.text_centered(at, &text, ink, 1.0);
            }
        }
    }

    fn buttons(&self, ui: &mut Ui, id: Id, row: Rect, x: f32) -> Option<usize> {
        let mut chosen = None;
        for (i, (_, name, _)) in self.actions.iter().enumerate() {
            let button = id.with(i);
            let r: Response = ui.interact(button, self.place(row, x, i), Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            if r.clicked {
                chosen = Some(i);
            }
            ui.ctx.set(id.with((i, "over")), r.hovered);
            ui.focus_ring(button, r.rect.shrink(3.5), 8.5);
            ui.describe(|| AccessNode::new(button, Role::Button, r.rect, &**name));
        }
        chosen
    }
}
