//! Things that can be dragged, places to drop them, and lists in any order.

use std::hash::Hash;

use alovira_core::input::Key;
use alovira_core::spring::{Spring, SpringRect};
use alovira_core::{Cursor, Id, Motion, Order, Rect, Response, Surface, Ui, Vec2, vec2};

use crate::util::{fade, follow, glass, smoothstep, speed_by_hand};

#[derive(Clone, Copy, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Pressed,
    Dragging,
    Landing,
    Arrived,
}

#[derive(Clone, Copy, Default)]
struct State {
    phase: Phase,
    lift: Spring,
    copy: SpringRect,
    velocity: Vec2,
    /// From the pointer to the corner of the item.
    grab: Vec2,
    place: Rect,
}

/// Makes content draggable. It carries `payload` to a place that takes values of this type.
///
/// The content runs twice while it is lifted: for its place, and for the copy that follows
/// the pointer. `id` has to stay the same when the item moves to another list.
pub(crate) fn drag_source<T: 'static>(
    ui: &mut Ui,
    id: Id,
    payload: T,
    content: impl FnMut(&mut Ui),
) -> Response {
    draggable(ui, id, payload, 0.28, content)
}

/// `ghost` is how much of it stays visible in its place while it is dragged.
fn draggable<T: 'static>(
    ui: &mut Ui,
    id: Id,
    payload: T,
    ghost: f32,
    mut content: impl FnMut(&mut Ui),
) -> Response {
    let mut s: State = ui.ctx.get(id);
    let slot = ui.faded(s.seen_in_place(ghost), |ui| ui.keyed(id, &mut content)).rect;
    let slot = slot.snap(ui.ctx.pixels_per_point());
    let mut r = ui.interact(id, slot, ui.ctx.drag_sense());
    s.follow_pointer(ui, &r, payload);
    s.animate(ui, &r);
    r.changed = s.phase == Phase::Dragging;
    if r.hovered && s.phase != Phase::Dragging {
        ui.ctx.set_cursor(Cursor::Grab);
    }
    if s.phase != Phase::Idle {
        show_lifted(ui, id, &s, &mut content);
    }
    ui.ctx.set(id, s);
    r
}

impl State {
    /// How much of the content is visible in its own place.
    fn seen_in_place(&self, ghost: f32) -> f32 {
        match self.phase {
            Phase::Idle => 1.0,
            Phase::Dragging if ghost == 0.0 => 0.0,
            Phase::Pressed | Phase::Dragging => {
                1.0 - (1.0 - ghost) * self.lift.value.clamp(0.0, 1.0)
            }
            Phase::Landing | Phase::Arrived => 0.0,
        }
    }

    /// Starts and ends the drag.
    fn follow_pointer<T: 'static>(&mut self, ui: &mut Ui, r: &Response, payload: T) {
        let (id, slot) = (r.id, r.rect);
        let pointer = r.pointer.unwrap_or(slot.center());
        if r.pressed {
            self.phase = Phase::Pressed;
            self.grab = slot.min - pointer;
            self.velocity = Vec2::ZERO;
        }
        if self.phase == Phase::Pressed {
            let far = pointer.distance(ui.ctx.input.press_origin) > 6.0;
            if !r.held {
                self.phase = Phase::Arrived;
            } else if far && ui.ctx.may_lift() && ui.ctx.drag_source().is_none() {
                self.phase = Phase::Dragging;
                ui.ctx.start_drag(id, payload);
            }
        }
        if self.phase == Phase::Dragging {
            if ui.ctx.drag_source() == Some(id) && ui.ctx.input.take_key(Key::Escape) {
                ui.ctx.cancel_drag();
            }
            if !r.held || ui.ctx.drag_source() != Some(id) {
                self.phase = Phase::Landing;
                let speed = self.velocity.length();
                let v = self.velocity * (2600.0 / speed.max(2600.0));
                self.copy = SpringRect::new(self.place);
                (self.copy.center.x.velocity, self.copy.center.y.velocity) = (v.x, v.y);
            }
        }
    }

    /// Moves the copy with the pointer, or back to its slot.
    fn animate(&mut self, ui: &mut Ui, r: &Response) {
        let (slot, dt) = (r.rect, ui.ctx.dt());
        let mut moving = false;
        match self.phase {
            Phase::Pressed | Phase::Dragging => {
                let before = self.place;
                let pointer = r.pointer.unwrap_or(slot.center());
                self.place = Rect::from_min_size(pointer + self.grab, slot.size());
                if !r.pressed {
                    let (v, way) = (self.velocity, self.place.min - before.min);
                    self.velocity =
                        vec2(speed_by_hand(v.x, way.x, dt), speed_by_hand(v.y, way.y, dt));
                }
            }
            Phase::Landing => {
                let (center, size) = (Motion::new(0.36, 0.84), Motion::new(0.3, 0.9));
                let (center, size) = (ui.ctx.motion(center), ui.ctx.motion(size));
                moving |= self.copy.step(slot, center, size, dt);
                self.place = self.copy.value();
                if !moving || self.place.center().distance(slot.center()) < 1.0 {
                    self.phase = Phase::Arrived;
                }
            }
            Phase::Arrived | Phase::Idle => {
                moving |= self.copy.step(slot, Motion::new(0.2, 1.0), Motion::new(0.2, 1.0), dt);
                self.place = if self.lift.value < 0.3 { slot } else { self.copy.value() };
            }
        }
        let up = matches!(self.phase, Phase::Pressed | Phase::Dragging | Phase::Landing);
        let (goal, motion) =
            if up { (1.0, Motion::new(0.22, 0.74)) } else { (0.0, Motion::new(0.24, 0.8)) };
        moving |= self.lift.step(goal, ui.ctx.motion(motion), dt);
        let down = self.lift.value < 0.004 && self.lift.velocity.abs() < 0.1;
        if self.phase == Phase::Arrived && down {
            *self = Self::default();
        }
        if moving && self.phase != Phase::Idle {
            ui.ctx.request_repaint();
        }
    }
}

/// Shows the copy that follows the pointer, on a plate of glass.
fn show_lifted(ui: &mut Ui, id: Id, s: &State, content: &mut impl FnMut(&mut Ui)) {
    let (lift, place, own) = (s.lift.value, s.place, ui.surface);
    ui.layer(Order::Tooltip, Id::new("lifted"), place, Surface::glass(0.0), |ui| {
        let k = lift.clamp(0.0, 1.2);
        let mut m = ui.ctx.theme.regular;
        m.shadow *= 1.0 + 0.6 * k;
        let mut g = glass(place.expand(10.0 * k), 12.0 + 6.0 * k, m);
        g.presence = lift.clamp(0.0, 1.0);
        let plate = ui.glass(id.with("plate"), g, true);
        let landing = matches!(s.phase, Phase::Landing | Phase::Arrived);
        let seen = if landing { 1.0 } else { smoothstep(0.0, 0.5, lift) };
        let surface = if lift > 0.35 { plate } else { own };
        ui.on_surface(surface, |ui| ui.faded(seen, |ui| ui.at(id.with("copy"), place, content)));
    });
}

/// Where the lifted copy of a drag source is.
fn lifted(ui: &mut Ui, id: Id) -> Option<Rect> {
    ui.ctx.try_get::<State>(id).filter(|s| s.phase == Phase::Dragging).map(|s| s.place)
}

/// Shows a region that takes values of type `T`. Returns the value that was dropped on it.
pub(crate) fn drop_zone<T: 'static, R>(
    ui: &mut Ui,
    key: impl Hash,
    min_size: Vec2,
    content: impl FnOnce(&mut Ui) -> R,
) -> (R, Option<T>) {
    let id = ui.name(("drop zone", Id::new(key)));
    let placed = ui.keyed(id, |ui| {
        ui.reserve(min_size);
        content(ui)
    });
    let zone = placed.rect;
    let seen = zone.intersect(ui.clip());
    let over = ui.is_enabled() && ui.ctx.is_dragged_over::<T>(seen);
    let t = fade(ui.ctx, id, over);
    if t > 0.005 {
        let accent = ui.ctx.theme.accent;
        let place = zone.expand(4.0);
        let corners = ui.ctx.theme.corners(14.0, place.size());
        let mut painter = ui.painter();
        painter.fill(place, corners, accent.alpha(0.10 * t));
        painter.stroke(place, corners, 2.0, accent.alpha(0.65 * t));
    }
    let dropped = if ui.is_enabled() { ui.ctx.take_drop::<T>(seen) } else { None };
    (placed.inner, dropped)
}

/// Payload of an item that is dragged within its list.
struct Moved {
    list: Id,
}

/// The gap into which the item that came `from` there belongs, while its `copy` is close enough to
/// the list. Returns also how far that reaches.
fn find_gap(ui: &Ui, rects: &[Rect], from: usize, copy: Rect) -> (Option<usize>, Rect) {
    let all = rects.iter().fold(rects[0], |a, r| a.union(*r));
    let reach = all.expand2(vec2(48.0, 28.0 + rects[from].height() + ui.spacing));
    let near = ui.ctx.input.pointer.is_some_and(|p| reach.contains(p));
    let above = |(i, r): &(usize, &Rect)| *i != from && r.center().y < copy.center().y;
    (near.then(|| rects.iter().enumerate().filter(above).count()), reach)
}

/// Moves an item once it is let go in `reach`. Returns whether its place is another one.
fn drop_item<T>(
    ui: &mut Ui,
    items: &mut Vec<T>,
    places: (Option<usize>, Option<usize>),
    reach: Rect,
) -> bool {
    // The list is drawn with its gaps until the item has moved, then at once without them.
    if let (Some(from), Some(to)) = places
        && ui.ctx.take_drop::<Moved>(reach).is_some()
        && from != to
    {
        let item = items.remove(from);
        items.insert(to.min(items.len()), item);
        ui.ctx.request_relayout();
        return true;
    }
    false
}

/// Shows a list whose items can be dragged into another order. The response tells whether that
/// happened.
pub(crate) fn reorder<T: Hash>(
    ui: &mut Ui,
    key: impl Hash,
    items: &mut Vec<T>,
    mut content: impl FnMut(&mut Ui, &T),
) -> Response {
    let id = ui.name(("reorder", Id::new(key)));
    let spacing = ui.spacing;
    let item_id = |t: &T| id.with(t);
    // It is looked for by what it is, because the program may change the list during a drag.
    let own = ui.ctx.dragged::<Moved>().is_some_and(|m| m.list == id);
    let moved = ui.ctx.drag_source().filter(|_| own);
    let dragged = moved.and_then(|m| items.iter().position(|t| item_id(t) == m));
    let slot_id = |slot: usize| id.with(("gap", slot));

    // Which gap is open, from where everything was in the last frame.
    let rects: Vec<Rect> = ui.ctx.get(id);
    let known = dragged.filter(|_| rects.len() == items.len());
    let copy = known.and_then(|from| Some((from, lifted(ui, item_id(&items[from]))?)));
    let (found, reach) =
        copy.map_or((None, Rect::ZERO), |(from, copy)| find_gap(ui, &rects, from, copy));
    let target = found.or(dragged);
    let (started, ended) = notice(ui, id, dragged);

    let height = dragged.and_then(|i| rects.get(i)).map_or(0.0, |r| r.height() + spacing);
    let mut places = Vec::with_capacity(items.len());
    let start = ui.cursor();
    // Where items would be without gaps, which decides where the dragged one belongs.
    let mut plain = start.y;
    let mut slot = 0;
    for (i, item) in items.iter().enumerate() {
        let own = dragged == Some(i);
        if !own {
            open_gap(ui, slot_id(slot), target == Some(slot), height, started || ended);
            slot += 1;
        }
        let cursor = ui.cursor();
        let payload = Moved { list: id };
        draggable(ui, item_id(item), payload, 0.0, |ui| content(ui, item));
        let size = vec2(ui.available_width(), ui.cursor().y - cursor.y - spacing);
        places.push(Rect::from_min_size(vec2(cursor.x, plain), size));
        plain += size.y + spacing;
        if own {
            // The dragged item takes no space. Its copy is drawn elsewhere.
            ui.advance_to(cursor, cursor - vec2(0.0, spacing));
        }
    }
    if dragged.is_some() {
        open_gap(ui, slot_id(slot), target == Some(slot), height, started);
    }
    ui.ctx.set(id, places);
    let end = vec2(start.x + ui.available_width(), (ui.cursor().y - spacing).max(start.y));
    let mut r = Response::idle(id, Rect::from_min_max(start, end));

    r.changed = drop_item(ui, items, (dragged, target), reach);
    r
}

/// Remembers which item is dragged. Returns whether that has just begun, and whether it ended.
fn notice(ui: &mut Ui, id: Id, dragged: Option<usize>) -> (bool, bool) {
    let before = ui.ctx.take::<usize>(id);
    if let Some(i) = dragged {
        ui.ctx.set(id, i);
    }
    (dragged.is_some() && before != dragged, dragged.is_none() && before.is_some())
}

fn open_gap(ui: &mut Ui, id: Id, open: bool, height: f32, at_once: bool) {
    let goal = if open { height } else { 0.0 };
    if at_once {
        ui.ctx.set(id, Spring::new(goal));
    }
    let gap = follow(ui.ctx, id, goal, goal, Motion::SMOOTH, 0.01);
    if gap > 0.25 {
        ui.space(gap);
    }
}
