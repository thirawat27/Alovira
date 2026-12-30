//! Pictures side by side, and one of them large.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Icon, Id, ImageId, Motion, Order, Rect, Response, Sense, Surface, Ui, Vec2, rect, vec2,
};

use crate::dialog::cover;
use crate::util::{Text, appears, changed, fade, medium, offer_hand, one_line, scale_about};
use crate::window::corner_button;

/// Pictures as squares that fill the width. A click shows one as large as the window allows, where the arrow
/// keys go to the others.
///
/// ```
/// use alovira_core::{ImageId, Ui, Vec2, vec2};
/// use alovira_widgets::Gallery;
///
/// fn trip(ui: &mut Ui, boat: ImageId, pier: ImageId) {
///     let size = vec2(1600.0, 900.0);
///     let pictures = [(boat, size, "The boat"), (pier, size, "The pier at dusk")];
///     Gallery::new("Trip", &pictures).tile(140.0).show(ui);
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Gallery<'a, S> {
    name: Text<'a>,
    pictures: &'a [(ImageId, Vec2, S)],
    least: f32,
}

/// The part of a picture that fills a square, in fractions.
fn middle(size: Vec2) -> Rect {
    let side = size.x.min(size.y).max(1.0);
    let part = vec2(side / size.x.max(1.0), side / size.y.max(1.0));
    rect(0.5 * (1.0 - part.x), 0.5 * (1.0 - part.y), part.x, part.y)
}

/// The largest place in an area for a picture that keeps its proportions.
fn fitting(size: Vec2, area: Rect) -> Rect {
    let size = size.max(Vec2::splat(1.0));
    let k = (area.width() / size.x).min(area.height() / size.y).max(0.0);
    Rect::from_center_size(area.center(), size * k)
}

impl<'a, S: AsRef<str>> Gallery<'a, S> {
    /// Pictures with their sizes in pixels and their names.
    pub fn new(name: impl Into<Text<'a>>, pictures: &'a [(ImageId, Vec2, S)]) -> Self {
        Self { name: name.into(), pictures, least: 120.0 }
    }

    /// The least width of a square in points.
    pub fn tile(mut self, least: f32) -> Self {
        self.least = least.max(24.0);
        self
    }

    /// Shows the pictures. The response tells whether another one is shown large.
    pub fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("gallery", &*self.name));
        let before: Option<usize> = ui.ctx.get(id);
        let mut large = before.filter(|i| *i < self.pictures.len());
        let spacing = std::mem::replace(&mut ui.spacing, 8.0);
        let place = ui.tiles(self.least, self.pictures.len(), |ui, i| {
            let (image, size, name) = &self.pictures[i];
            let side = ui.available_width();
            let own = id.with(i);
            let r = ui.allocate_response(own, Vec2::splat(side), Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            let hover = fade(ui.ctx, own.with("hover"), r.hovered);
            let corners = ui.ctx.theme.corners(12.0, r.rect.size());
            // It comes a little closer inside of its frame.
            let part = scale_about(middle(*size), vec2(0.5, 0.5), 1.0 - 0.06 * hover);
            ui.painter().image_part(r.rect, corners, *image, part, Color::WHITE);
            ui.focus_ring(own, r.rect, corners);
            ui.describe(|| AccessNode::new(own, Role::Button, r.rect, name.as_ref()));
            if r.clicked {
                large = Some(i);
            }
        });
        ui.spacing = spacing;
        ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.name));
        self.show_large(ui, id, &mut large);
        ui.ctx.set(id, large);
        let new = large != before;
        if new {
            ui.ctx.request_repaint();
        }
        changed(Response::idle(id, place), new)
    }

    /// Shows one picture over the window while `large` is one, and until it has gone.
    fn show_large(&self, ui: &mut Ui, id: Id, large: &mut Option<usize>) {
        const MARGIN: f32 = 56.0;
        let motion = [Motion::new(0.3, 0.9), Motion::new(0.2, 1.0)];
        let Some(t) = appears(ui, id.with("seen"), large.is_some(), motion) else { return };
        // What is on its way out is still the last one.
        let last = id.with("last");
        let Some(i) = large.or_else(|| ui.ctx.try_get(last)).filter(|i| *i < self.pictures.len())
        else {
            return;
        };
        ui.ctx.set(last, i);
        let (screen, usable, seen) = (ui.ctx.safe_area(), large.is_some(), t.clamp(0.0, 1.0));
        let count = self.pictures.len();
        let id = id.with("large");
        ui.layer(Order::Dialog, id, screen, Surface::glass(1.0), |ui| {
            let beside = cover(ui, id.with("dim"), usable, 0.82 * seen);
            let (image, size, name) = &self.pictures[i];
            let area = screen.expand2(vec2(-MARGIN.min(0.12 * screen.width()), -MARGIN));
            let place = fitting(*size, area);
            let shown = scale_about(place, place.center(), 0.94 + 0.06 * t);
            ui.interact(id, place, Sense::Hover);
            let corners = ui.ctx.theme.corners(14.0, shown.size());
            let whole = rect(0.0, 0.0, 1.0, 1.0);
            ui.painter().faded(seen).image_part(shown, corners, *image, whole, Color::WHITE);
            ui.describe(|| AccessNode::new(id, Role::Image, place, name.as_ref()));
            let text = format!("{}  {}/{count}", name.as_ref(), i + 1);
            let text = one_line(ui, &text, &medium(13.5), screen.width() - 40.0);
            let at = vec2(screen.center().x, screen.max.y - 0.5 * MARGIN) - text.size * 0.5;
            ui.painter().faded(seen).text(at, &text, Color::WHITE.alpha(0.85));
            if !usable {
                return;
            }
            let words = ui.ctx.theme.words;
            let y = screen.center().y;
            let close = vec2(screen.max.x - 28.0, screen.min.y + 28.0);
            let closes = corner_button(ui, id.with("close"), close, Icon::Close, words.close);
            let ends = [(20.0, Icon::ChevronLeft, words.previous, Key::Left, count - 1)];
            let ends = ends.into_iter().chain([(
                screen.width() - 20.0,
                Icon::ChevronRight,
                words.next,
                Key::Right,
                1,
            )]);
            for (x, icon, name, key, step) in ends.filter(|_| count > 1) {
                let r = corner_button(ui, id.with(name), vec2(screen.min.x + x, y), icon, name);
                if r.clicked || ui.ctx.input.take_key(key) {
                    *large = Some((i + step) % count);
                }
            }
            if closes.clicked || beside.clicked || ui.ctx.take_escape() {
                *large = None;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_keep_their_proportions() {
        assert_eq!(middle(vec2(200.0, 100.0)), rect(0.25, 0.0, 0.5, 1.0));
        assert_eq!(middle(vec2(100.0, 200.0)), rect(0.0, 0.25, 1.0, 0.5));
        let area = rect(0.0, 0.0, 300.0, 300.0);
        assert_eq!(fitting(vec2(600.0, 200.0), area), rect(0.0, 100.0, 300.0, 100.0));
        assert!(area.contains_rect(fitting(Vec2::ZERO, area)));
    }
}
