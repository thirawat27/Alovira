//! Things that can be dragged, places to drop them, and lists in any order.

use std::hash::Hash;

use alovira_core::input::Key;
use alovira_core::spring::{Spring, SpringRect};
use alovira_core::{Cursor, Id, Motion, Order, Rect, Response, Sense, Surface, Ui, Vec2, vec2};

use crate::util::{fade, follow, glass, smoothstep};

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
    let lift = s.lift.value;
    let seen = match s.phase {
        Phase::Idle => 1.0,
        Phase::Dragging if ghost == 0.0 => 0.0,
        Phase::Pressed | Phase::Dragging => 1.0 - (1.0 - ghost) * lift.clamp(0.0, 1.0),
        Phase::Landing | Phase::Arrived => 0.0,
    };
    let slot = ui.faded(seen, |ui| ui.keyed(id, &mut content)).rect;
    let slot = slot.snap(ui.ctx.pixels_per_point());
    let mut r = ui.interact(id, slot, Sense::Drag);
    let pointer = r.pointer.unwrap_or(slot.center());
    let before = s.place;

    if r.pressed {
        s = State { phase: Phase::Pressed, lift: s.lift, grab: slot.min - pointer, ..s };
        s.velocity = Vec2::ZERO;
    }
    if s.phase == Phase::Pressed {
        if !r.held {
            s.phase = Phase::Arrived;
        } else if pointer.distance(ui.ctx.input.press_origin) > 6.0
            && ui.ctx.drag_source().is_none()
        {
            s.phase = Phase::Dragging;
            ui.ctx.start_drag(id, payload);
        }
    }
    let mine = ui.ctx.drag_source() == Some(id);
    if s.phase == Phase::Dragging {
        if mine && ui.ctx.input.take_key(Key::Escape) {
            ui.ctx.cancel_drag();
        }
        if !r.held || ui.ctx.drag_source() != Some(id) {
            s.phase = Phase::Landing;
            let speed = s.velocity.length();
            let v = s.velocity * (2600.0 / speed.max(2600.0));
            s.copy = SpringRect::new(s.place);
            (s.copy.center.x.velocity, s.copy.center.y.velocity) = (v.x, v.y);
        }
    }

    let dt = ui.ctx.dt();
    let mut moving = false;
    match s.phase {
        Phase::Pressed | Phase::Dragging => {
            s.place = Rect::from_min_size(pointer + s.grab, slot.size());
            if dt > 0.0 && !r.pressed {
                let v = (s.place.min - before.min) / dt;
                s.velocity = s.velocity.lerp(v, 0.35);
            }
        }
        Phase::Landing => {
            let (center, size) = (Motion::new(0.36, 0.84), Motion::new(0.3, 0.9));
            let (center, size) = (ui.ctx.motion(center), ui.ctx.motion(size));
            moving |= s.copy.step(slot, center, size, dt);
            s.place = s.copy.value();
            if !moving || s.place.center().distance(slot.center()) < 1.0 {
                s.phase = Phase::Arrived;
            }
        }
        Phase::Arrived | Phase::Idle => {
            moving |= s.copy.step(slot, Motion::new(0.2, 1.0), Motion::new(0.2, 1.0), dt);
            s.place = if lift < 0.3 { slot } else { s.copy.value() };
        }
    }
    let up = matches!(s.phase, Phase::Pressed | Phase::Dragging | Phase::Landing);
    let (goal, motion) =
        if up { (1.0, Motion::new(0.22, 0.74)) } else { (0.0, Motion::new(0.24, 0.8)) };
    let motion = ui.ctx.motion(motion);
    moving |= s.lift.step(goal, motion, dt);
    if s.phase == Phase::Arrived && s.lift.value < 0.004 && s.lift.velocity.abs() < 0.1 {
        s = State::default();
        moving = true;
    }
    if moving && s.phase != Phase::Idle {
        ui.ctx.request_repaint();
    }
    r.changed = s.phase == Phase::Dragging;
    if r.hovered && s.phase != Phase::Dragging {
        ui.ctx.set_cursor(Cursor::Grab);
    }

    if s.phase != Phase::Idle {
        let lift = s.lift.value;
        let (place, own) = (s.place, ui.surface);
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
            ui.on_surface(surface, |ui| {
                ui.faded(seen, |ui| ui.at(id.with("copy"), place, &mut content))
            });
        });
    }
    ui.ctx.set(id, s);
    r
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
        let mut painter = ui.painter();
        painter.fill(zone.expand(4.0), 14.0, accent.alpha(0.10 * t));
        painter.stroke(zone.expand(4.0), 14.0, 2.0, accent.alpha(0.65 * t));
    }
    let dropped = if ui.is_enabled() { ui.ctx.take_drop::<T>(seen) } else { None };
    (placed.inner, dropped)
}

/// Payload of an item that is dragged within its list.
struct Moved {
    list: Id,
    from: usize,
}

/// Shows a list whose items can be dragged into another order. Returns whether the order
/// changed.
pub(crate) fn reorder<T: Hash>(
    ui: &mut Ui,
    key: impl Hash,
    items: &mut Vec<T>,
    mut content: impl FnMut(&mut Ui, &T),
) -> bool {
    let id = ui.name(("reorder", Id::new(key)));
    let spacing = ui.spacing;
    let dragged = ui.ctx.dragged::<Moved>().filter(|m| m.list == id).map(|m| m.from);
    let dragged = dragged.filter(|i| *i < items.len());
    let item_id = |t: &T| id.with(t);
    let slot_id = |slot: usize| id.with(("gap", slot));

    // Which gap is open, from where everything was in the last frame.
    let rects: Vec<Rect> = ui.ctx.get(id);
    let mut target = dragged;
    let mut reach = Rect::ZERO;
    if let Some(from) = dragged
        && rects.len() == items.len()
        && let Some(copy) = lifted(ui, item_id(&items[from]))
    {
        let all = rects.iter().fold(rects[0], |a, r| a.union(*r));
        reach = all.expand2(vec2(48.0, 28.0 + rects[from].height() + spacing));
        if ui.ctx.input.pointer.is_some_and(|p| reach.contains(p)) {
            let above = |(i, r): &(usize, &Rect)| *i != from && r.center().y < copy.center().y;
            target = Some(rects.iter().enumerate().filter(above).count());
        }
    }
    let started = dragged.is_some() && ui.ctx.try_get::<usize>(id) != dragged;
    let ended = dragged.is_none() && ui.ctx.try_get::<usize>(id).is_some();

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
        let payload = Moved { list: id, from: i };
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
    if ended {
        ui.ctx.take::<usize>(id);
    }
    if let Some(i) = dragged {
        ui.ctx.set(id, i);
    }
    ui.ctx.set(id, places);

    // The list is drawn with its gaps until the item has moved, then at once without them.
    if let (Some(from), Some(to)) = (dragged, target)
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
