//! Shows a new user around.

use alovira_core::access::Role;
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Id, Motion, Order, Outline, Rect, Response, Sense, Ui, Vec2, vec2,
};

use crate::button::Button;
use crate::popup::full_place;
use crate::scroll::fitted;
use crate::util::{Text, appears, changed, glass, on_glass, semibold};
use crate::widgets::Widgets;

/// Leads through a page, one place after the other. Everything but the place is darkened, and a card
/// beside it says what it is for.
///
/// Show it after the page, with the places of the widgets, which are in their responses. Something
/// that is out of sight has to be scrolled there first.
///
/// ```
/// use alovira_core::{Rect, Ui};
/// use alovira_widgets::{Tour, Widgets};
///
/// fn page(ui: &mut Ui, text: &mut String, stop: &mut Option<usize>) {
///     let search = ui.search_field("Search", text);
///     let new = ui.button("New");
///     Tour::new(stop)
///         .stop(Rect::ZERO, "Welcome", "This takes half a minute.")
///         .stop(search.rect, "Search", "Finds letters by any word in them.")
///         .stop(new.rect, "New", "Begins a letter.")
///         .show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Tour<'a> {
    at: &'a mut Option<usize>,
    stops: Vec<Stop<'a>>,
}

#[derive(Clone, Debug)]
struct Stop<'a> {
    place: Rect,
    title: Text<'a>,
    text: Text<'a>,
}

/// What is known about a tour that can be seen.
#[derive(Clone, Copy)]
struct Shown {
    /// The stop it was at, which it still shows on its way out.
    at: usize,
    /// The frame in which it began. Its motions belong to that, so the next one starts anew.
    began: u64,
}

impl<'a> Tour<'a> {
    /// A tour that is at this stop. It is over while that is `None`, and begins with `Some(0)`.
    pub fn new(at: &'a mut Option<usize>) -> Self {
        Self { at, stops: Vec::new() }
    }

    /// Adds a stop at a place of the window. An empty one, such as `Rect::ZERO`, belongs to the
    /// whole page, and its card is in the middle.
    pub fn stop(
        mut self,
        place: Rect,
        title: impl Into<Text<'a>>,
        text: impl Into<Text<'a>>,
    ) -> Self {
        self.stops.push(Stop { place, title: title.into(), text: text.into() });
        self
    }

    /// Shows the stop on a layer above everything. The arrow keys go to the others, Enter goes on,
    /// and Escape ends it. The response tells whether the user went to another stop or ended it.
    pub fn show(self, ui: &mut Ui) -> Response {
        let id = Id::new("tour");
        let screen = ui.ctx.screen();
        let r = Response::idle(id, screen);
        if ui.ctx.is_hidden() {
            return r;
        }
        let before = *self.at;
        let open = before.filter(|i| *i < self.stops.len());
        let motions = [Motion::new(0.34, 1.0), Motion::new(0.24, 1.0)];
        let Some(seen) = appears(ui, id, open.is_some(), motions) else {
            ui.ctx.take::<Shown>(id.with("shown"));
            *self.at = open;
            return r;
        };
        let last = ui.ctx.try_get::<Shown>(id.with("shown"));
        let kept = last.map(|s| s.at).filter(|i| *i < self.stops.len());
        let Some(now) = open.or(kept) else { return r };
        let began = last.map_or(ui.ctx.frame(), |s| s.began);
        ui.ctx.set(id.with("shown"), Shown { at: now, began });
        let id = id.with(began);
        let surface = on_glass(&ui.ctx.theme);
        let goal = ui.layer(Order::Dialog, id, screen, surface, |ui| {
            let k = seen.clamp(0.0, 1.0);
            let hole = self.draw_around(ui, id, now, k);
            if open.is_some() {
                ui.ctx.hold_focus();
            }
            ui.reachable(open.is_some(), |ui| self.show_card(ui, id, now, hole, k))
        });
        let Some(now) = open else {
            *self.at = None;
            return r;
        };
        let goal = goal.inner;
        *self.at = goal;
        if goal != Some(now) {
            ui.ctx.request_repaint();
        }
        changed(r, goal != before)
    }

    /// Darkens everything but the place of a stop. Returns that place, or nothing for the page.
    fn draw_around(&self, ui: &mut Ui, id: Id, now: usize, k: f32) -> Option<Rect> {
        /// How far around the widget it stays light.
        const AROUND: f32 = 6.0;
        /// The window may be drawn a little larger than it is, such as while it is resized.
        const BEYOND: f32 = 64.0;
        let screen = ui.ctx.screen();
        ui.interact(id.with("beside"), screen, Sense::Click);
        let place = self.stops[now].place;
        let there = (!place.is_empty()).then(|| place.expand(AROUND));
        // It grows out of the middle, and moves from one stop to the next.
        let goal = there.unwrap_or(Rect::from_center_size(ui.ctx.safe_area().center(), Vec2::ZERO));
        let hole = ui.ctx.animate_rect(id.with("hole"), goal, Motion::new(0.42, 0.9));
        let corners = ui.ctx.theme.corners(14.0, hole.size());
        let dark = Color::BLACK.alpha(0.46 * k);
        let mut painter = ui.painter();
        if hole.width() > 1.0 && hole.height() > 1.0 {
            painter = painter.outside(Outline::new(hole, corners));
        }
        painter.fill(screen.expand(BEYOND), Corners::Sharp, dark);
        there
    }

    /// Shows what is said about a stop. Returns the stop to be at, or nothing at the end.
    fn show_card(
        &self,
        ui: &mut Ui,
        id: Id,
        now: usize,
        hole: Option<Rect>,
        k: f32,
    ) -> Option<usize> {
        const WIDTH: f32 = 300.0;
        const PADDING: f32 = 18.0;
        let (screen, card) = (ui.ctx.safe_area(), id.with("card"));
        let height: f32 = ui.ctx.try_get(card).unwrap_or(140.0);
        let size = vec2(WIDTH, height);
        let place = match hole {
            Some(hole) => full_place(screen, hole, size, true),
            None => Rect::from_center_size(screen.center(), size.min(screen.shrink(8.0).size())),
        };
        let center = ui.ctx.animate_vec2(id.with("center"), place.center(), Motion::new(0.42, 0.9));
        let place = Rect::from_center_size(center, place.size()).snap(ui.ctx.pixels_per_point());
        ui.interact(id.with("body"), place, Sense::Hover);
        let corners = ui.ctx.theme.corners(22.0, place.size());
        let mut g = glass(place, corners, ui.ctx.theme.thick);
        g.presence = k;
        ui.surface = ui.glass(id.with("glass"), g, false);
        let area = (place.shrink(PADDING), PADDING);
        let content = |ui: &mut Ui| self.fill_card(ui, now);
        let content = |ui: &mut Ui| fitted(ui, id.with("content"), place, area, content);
        let (goal, new) = ui.faded(k, content);
        if (new - height).abs() > 0.5 {
            ui.ctx.set(card, new);
            ui.ctx.request_relayout();
        }
        goal
    }

    fn fill_card(&self, ui: &mut Ui, now: usize) -> Option<usize> {
        let (words, count) = (ui.ctx.theme.words, self.stops.len());
        let stop = &self.stops[now];
        let next = (now + 1 < count).then_some(now + 1);
        let mut goal = Some(now);
        ui.spacing = 6.0;
        let ink = ui.surface.text();
        ui.text_as(&stop.title, &semibold(16.0), ink, Role::Heading);
        if !stop.text.is_empty() {
            ui.secondary(&*stop.text);
        }
        ui.space(6.0);
        ui.row(|ui| {
            ui.caption(format!("{} / {count}", now + 1));
            ui.row_right(|ui| {
                ui.spacing = 8.0;
                if now > 0 && ui.add(Button::new(words.back).small()).clicked {
                    goal = Some(now - 1);
                }
                let on = if next.is_some() { words.next } else { words.finish };
                if ui.add(Button::new(on).small().prominent()).clicked {
                    goal = next;
                }
            });
        });
        if !ui.is_enabled() {
            return goal;
        }
        let input = &mut ui.ctx.input;
        if input.take_key(Key::Left) {
            goal = Some(now.saturating_sub(1));
        }
        // The last stop only ends when that is said.
        if input.take_key(Key::Right) {
            goal = next.or(Some(now));
        }
        // A button with the focus took it already.
        if input.take_key(Key::Enter) {
            goal = next;
        }
        if ui.ctx.take_escape() {
            goal = None;
        }
        goal
    }
}
