//! Rows of a list that can be pulled aside to reach what can be done with them.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::Spring;
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Motion, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use crate::popup::{MenuItem, context_menu};
use crate::press::rubber;
use crate::util::{Text, fade, semibold};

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
        let most = self.actions.len() as f32 * (Self::WIDTH + Self::GAP);
        let (now, dt) = (ui.ctx.time(), ui.ctx.dt());
        let mut chosen = None;

        // It is registered first, so what lies in the row gets its clicks, but not the pull.
        let pull = ui.ctx.input.pointer.map_or(Vec2::ZERO, |p| p - ui.ctx.input.press_origin);
        let sideways = pull.x.abs() > 6.0 && pull.x.abs() > pull.y.abs();
        if sideways && ui.is_enabled() && !self.actions.is_empty() {
            ui.ctx.take_press(id, row.intersect(ui.clip()));
        }
        let r = ui.interact(id, row, Sense::Drag);
        let enabled = ui.is_enabled() && !self.actions.is_empty();
        if enabled {
            ui.focusable(&r);
            let wheel = ui.ctx.wheel(id, row.intersect(ui.clip()), true, false).x;
            let limit = |x: f32| if x < 0.0 { rubber(x, 24.0) } else { x.min(row.width()) };
            let mut let_go = false;
            if ui.ctx.input.pressed {
                (s.grab, s.pulled, s.scrolled) = (s.x.value, false, None);
            }
            if r.held {
                s.pulled |= sideways;
                if s.pulled {
                    let x = limit(s.grab - pull.x);
                    if dt > 0.0 {
                        s.x.velocity += ((x - s.x.value) / dt - s.x.velocity) * 0.35;
                    }
                    s.x.value = x;
                }
            }
            if wheel != 0.0 && !r.held {
                let x = limit(s.x.value - wheel);
                s.scrolled = Some(now);
                s.x = Spring::new(x);
            }
            if let Some(t) = s.scrolled {
                let left = Self::REST - (now - t);
                let_go = left <= 0.0;
                ui.ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.001)));
            }
            if let_go || (r.released && s.pulled) {
                let x = s.x.value + 0.1 * s.x.velocity;
                // Only the hand can pull it all the way, because fingers on a pad slide on.
                if s.x.value > (0.6 * row.width()).max(most + 40.0) && !let_go {
                    chosen = Some(self.actions.len() - 1);
                }
                s.open = chosen.is_none() && x > 0.5 * most;
                s.scrolled = None;
                if s.open {
                    ui.ctx.set(open_row(), Some(id));
                }
            }
            let first = r.focused && ui.ctx.shows_focus(id);
            if first && ui.ctx.input.take_key(Key::Left) {
                s.open = true;
                ui.ctx.set(open_row(), Some(id));
            }
            if first && ui.ctx.input.take_key(Key::Right) {
                s.open = false;
            }
            let pointer = ui.ctx.input.pointer;
            let elsewhere = ui.ctx.input.pressed && pointer.is_none_or(|p| !row.contains(p));
            if s.open && (elsewhere || ui.ctx.get::<Option<Id>>(open_row()) != Some(id)) {
                s.open = false;
            }
        }
        let moved_by_hand = (r.held && s.pulled) || s.scrolled.is_some();
        if moved_by_hand {
            ui.ctx.request_repaint();
        } else {
            let motion = ui.ctx.motion(Motion::new(0.34, 0.86));
            let goal = if s.open { most } else { 0.0 };
            if s.x.step_within(goal, motion, dt, 0.05) {
                ui.ctx.request_repaint();
            }
        }

        let ppp = ui.ctx.pixels_per_point();
        let x = (s.x.value * ppp).round() / ppp;
        if x > 0.5 {
            self.draw_actions(ui, id, row, x);
        }
        let place = Rect::from_min_max(cursor - vec2(x, 0.0), ui.available().max - vec2(x, 0.0));
        // At rest nothing is cut off, so that widgets may swell and cast shadows.
        let clip = if x == 0.0 {
            Rect::EVERYTHING
        } else {
            Rect::from_min_max(vec2(row.min.x, f32::MIN), vec2(row.max.x - x, f32::MAX))
        };
        let placed = ui.clipped(clip, |ui| ui.at(id.with("content"), place, content));
        let height = placed.rect.height();
        if (height - s.height).abs() > 0.5 {
            s.height = height;
            ui.ctx.request_relayout();
        }
        ui.allocate(vec2(row.width(), height));
        ui.focus_ring(id, row, 10.0);
        if x > 0.5 && enabled {
            chosen = self.buttons(ui, id, row, x).or(chosen);
        }
        if enabled {
            let items = |ui: &mut Ui| {
                let mut picked = None;
                for (i, (icon, name, color)) in self.actions.iter().enumerate() {
                    let item = MenuItem::new(&**name).icon(*icon);
                    let item = if *color == Color::RED { item.destructive() } else { item };
                    if ui.add(item).clicked {
                        picked = Some(i);
                    }
                }
                picked
            };
            chosen = context_menu(ui, &r, 190.0, items).flatten().or(chosen);
        }
        if chosen.is_some() {
            s.open = false;
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        chosen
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
            let ink = if color.luma() > 0.8 { Color::BLACK } else { Color::WHITE };
            let mut painter = ui.painter().faded(seen).clipped(r);
            let radius = 12.0f32.min(0.5 * r.width());
            painter.fill(r, Corners::Smooth(radius), color.lerp(Color::WHITE, 0.14 * light));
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
            if r.hovered {
                ui.ctx.set_cursor(Cursor::Hand);
            }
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
