//! Cards that appear while the pointer rests on something.

use std::time::Duration;

use alovira_core::{Id, Motion, Order, Part, Rect, Response, Sense, Ui, vec2};

use crate::popup::full_place;
use crate::scroll::fitted;
use crate::util::{appears, glass, mix, on_glass, scale_about};

/// Seconds until it comes.
const WAIT: f64 = 0.35;
/// Seconds that it stays when the pointer is on neither of the two.
const STAY: f64 = 0.25;

#[derive(Clone, Copy, Default)]
struct State {
    /// Since when the pointer or the focus is on the widget, and since when it is not.
    since: Option<f64>,
    left: Option<f64>,
    open: bool,
    /// The user closed it, so it does not come back before the pointer does.
    closed: bool,
    /// Something in it has the focus.
    inside: bool,
    height: f32,
    frame: u64,
}

impl State {
    fn load(ui: &mut Ui, id: Id) -> Self {
        /// Until that of the content is known.
        const HEIGHT: f32 = 90.0;
        let frame = ui.ctx.frame();
        let kept = ui.ctx.try_get::<Self>(id).filter(|s| s.frame + 1 >= frame);
        Self { frame, ..kept.unwrap_or(Self { height: HEIGHT, ..Self::default() }) }
    }

    /// Opens and closes. `place` is that of the card.
    fn follow(&mut self, ui: &mut Ui, target: &Response, place: Rect) {
        let now = ui.ctx.time();
        if target.pressed {
            (self.open, self.closed) = (false, true);
        }
        let wanted = target.hovered || ui.ctx.shows_focus(target.id);
        if wanted {
            self.since.get_or_insert(now);
        } else {
            (self.since, self.closed) = (None, false);
        }
        let on_card = target.pointer.is_some_and(|p| {
            // The way there goes over the gap between the two.
            let from = vec2(target.rect.min.x, target.rect.min.y.min(place.min.y));
            let to = vec2(target.rect.max.x, target.rect.max.y.max(place.max.y));
            place.contains(p) || Rect::from_min_max(from, to).contains(p)
        });
        let until = match self.since {
            _ if self.open && (wanted || on_card || self.inside) => {
                self.left = None;
                return;
            }
            _ if self.open => *self.left.get_or_insert(now) + STAY,
            Some(since) if !self.closed => since + WAIT,
            _ => return,
        };
        if until > now {
            ui.ctx.request_repaint_after(Duration::from_secs_f64(until - now));
        } else {
            (self.open, self.left) = (!self.open, None);
        }
    }
}

/// Shows a card next to a widget while the pointer or the focus of the keyboard rests on it.
pub(crate) fn hover_card<R>(
    ui: &mut Ui,
    target: &Response,
    width: f32,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    const PADDING: f32 = 16.0;
    if ui.ctx.is_hidden() {
        return None;
    }
    let id = target.id.with("hover card");
    let mut s = State::load(ui, id);
    let place = full_place(ui.ctx.safe_area(), target.rect, vec2(width, s.height), true);
    s.follow(ui, target, place);
    ui.ctx.set(id, s);
    let motions = [Motion::new(0.30, 0.86), Motion::new(0.20, 1.0)];
    let t = appears(ui, id.with("seen"), s.open, motions)?;
    let k = t.clamp(0.0, 1.0);
    let surface = on_glass(&ui.ctx.theme);
    let placed = ui.layer(Order::Popup, id, place, surface, |ui| {
        let shape = scale_about(place, target.rect.center(), mix(0.94, 1.0, t));
        ui.interact(id.with("body"), shape, Sense::Hover);
        let corners = ui.ctx.theme.corners_of(Part::Menu, 20.0, shape.size());
        let mut g = glass(shape, corners, ui.ctx.theme.material_of(Part::Menu));
        g.presence = k;
        ui.surface = ui.glass(id.with("glass"), g, false);
        let area = (place.shrink(PADDING), PADDING);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), place, area, content);
        let content = |ui: &mut Ui| ui.clipped(shape, |ui| ui.reachable(s.open, content));
        let (inner, height) = ui.faded(k, content);
        if (height - s.height).abs() > 0.5 {
            s.height = height;
            ui.ctx.request_relayout();
        }
        s.inside = s.open && ui.ctx.has_focus_here();
        if s.open && ui.ctx.take_escape() {
            (s.open, s.closed) = (false, true);
            ui.ctx.request_repaint();
        }
        inner
    });
    ui.ctx.set(id, s);
    Some(placed.inner)
}
