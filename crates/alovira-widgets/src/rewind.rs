//! Going back through what a program was.

use std::collections::VecDeque;
use std::fmt;

use alovira_core::input::Key;
use alovira_core::{Icon, Id, Order, Rect, Sense, Ui, vec2};

use crate::button::Button;
use crate::numbers::Slider;
use crate::scroll::fitted;
use crate::util::{glass, on_glass};
use crate::widgets::Widgets;

/// Keeps every state of a program, so that a developer can go back through them one by one and see
/// what the window showed.
///
/// It takes a copy of the state after each frame that changed it. While [`Rewind::is_open`], the page
/// is drawn from one of the copies and takes no input, and a bar at the lower edge goes from one to the
/// other, also with the arrow keys. The program goes on from the state that is shown, or from the one
/// it had.
///
/// Only the state is taken back, not what the program did outside of it, such as writing a file. The
/// state is compared in every frame, so leave this out of the program that you give to others.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_core::input::Key;
/// use alovira_widgets::{Rewind, Widgets};
///
/// #[derive(Clone, PartialEq)]
/// struct Counter {
///     clicks: u32,
/// }
///
/// fn window(ui: &mut Ui, past: &mut Rewind<Counter>, counter: &mut Counter) {
///     if ui.ctx.input.take_shortcut('r') {
///         past.set_open(!past.is_open());
///     }
///     past.show(ui, counter, |ui, counter| {
///         if ui.button("More").clicked {
///             counter.clicks += 1;
///         }
///     });
/// }
/// ```
pub struct Rewind<S> {
    past: VecDeque<Moment<S>>,
    limit: usize,
    /// The one that is shown instead of the present.
    at: Option<usize>,
}

struct Moment<S> {
    state: S,
    time: f64,
}

// The states may be large, and need not be readable.
impl<S> fmt::Debug for Rewind<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut all = f.debug_struct("Rewind");
        all.field("len", &self.len()).field("limit", &self.limit).field("at", &self.at).finish()
    }
}

impl<S> Default for Rewind<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> Rewind<S> {
    /// Keeps the last 1,000 states.
    pub const fn new() -> Self {
        Self { past: VecDeque::new(), limit: 1000, at: None }
    }

    /// Keeps so many states, at least one. The oldest are forgotten first.
    pub fn limit(mut self, states: usize) -> Self {
        self.limit = states.max(1);
        self
    }

    /// How many states are kept.
    pub fn len(&self) -> usize {
        self.past.len()
    }

    /// Whether nothing was kept so far.
    pub fn is_empty(&self) -> bool {
        self.past.is_empty()
    }

    /// Whether the past is shown.
    pub fn is_open(&self) -> bool {
        self.at.is_some()
    }

    /// Shows the past, beginning with the latest state, or goes back to the present. There is nothing
    /// to show before the first frame.
    pub fn set_open(&mut self, open: bool) {
        self.at = if open { self.at.or(self.len().checked_sub(1)) } else { None };
    }

    /// Forgets all states and goes back to the present.
    pub fn forget(&mut self) {
        self.past.clear();
        self.at = None;
    }
}

impl<S: Clone + PartialEq> Rewind<S> {
    /// Describes the page with the present state, or with the one of the past that is looked at. Changes
    /// to a state of the past are lost.
    pub fn show<R>(
        &mut self,
        ui: &mut Ui,
        state: &mut S,
        page: impl FnOnce(&mut Ui, &mut S) -> R,
    ) -> R {
        if ui.ctx.is_hidden() {
            return page(ui, state);
        }
        if let Some(moment) = self.at.and_then(|at| self.past.get(at)) {
            let mut seen = moment.state.clone();
            let result = ui.reachable(false, |ui| page(ui, &mut seen));
            self.show_bar(ui, state);
            return result;
        }
        self.at = None;
        let time = ui.ctx.time();
        self.keep(state, time);
        let result = page(ui, state);
        self.keep(state, time);
        result
    }

    fn keep(&mut self, state: &S, time: f64) {
        if self.past.back().is_some_and(|m| m.state == *state) {
            return;
        }
        while self.past.len() >= self.limit {
            self.past.pop_front();
        }
        self.past.push_back(Moment { state: state.clone(), time });
    }

    fn show_bar(&mut self, ui: &mut Ui, state: &mut S) {
        const PADDING: f32 = 14.0;
        let (id, screen) = (Id::new("rewind"), ui.ctx.safe_area());
        let height: f32 = ui.ctx.try_get(id).unwrap_or(96.0);
        let width = 520.0_f32.min(screen.width() - 24.0);
        let center = vec2(screen.center().x, screen.max.y - 16.0 - height * 0.5);
        let place = Rect::from_center_size(center, vec2(width, height));
        let place = place.snap(ui.ctx.pixels_per_point());
        let surface = on_glass(&ui.ctx.theme);
        // It lies above the dialogs of the past.
        ui.layer(Order::Toast, id, screen, surface, |ui| {
            ui.ctx.hold_focus();
            ui.interact(id.with("body"), place, Sense::Hover);
            let corners = ui.ctx.theme.corners(20.0, place.size());
            let g = glass(place, corners, ui.ctx.theme.thick);
            ui.surface = ui.glass(id.with("glass"), g, false);
            // Time goes to the right here, like in a player.
            let content = |ui: &mut Ui| ui.left_to_right(|ui| self.fill_bar(ui, state));
            let area = (place.shrink(PADDING), PADDING);
            let ((), new) = fitted(ui, id.with("content"), place, area, content);
            if f32::abs(new - height) > 0.5 {
                ui.ctx.set(id, new);
                ui.ctx.request_relayout();
            }
        });
    }

    fn fill_bar(&mut self, ui: &mut Ui, state: &mut S) {
        let Some(before) = self.at else { return };
        let (mut at, last) = (before, self.len() - 1);
        let words = ui.ctx.theme.words;
        // The slider would take these keys only with the focus.
        if ui.ctx.input.take_key(Key::Left) {
            at = at.saturating_sub(1);
        }
        if ui.ctx.input.take_key(Key::Right) {
            at = (at + 1).min(last);
        }
        ui.spacing = 10.0;
        ui.row(|ui| {
            let back = Button::icon_only(Icon::ChevronLeft).name(words.previous).small();
            if ui.enabled(at > 0, |ui| ui.add(back)).clicked {
                at -= 1;
            }
            let room = ui.available_width() - ui.row_height() - ui.spacing;
            ui.add(Slider::new("State", &mut at, 0..=last.max(1)).width(room.max(40.0)));
            at = at.min(last);
            let on = Button::icon_only(Icon::ChevronRight).name(words.next).small();
            if ui.enabled(at < last, |ui| ui.add(on)).clicked {
                at += 1;
            }
        });
        let ago = self.past[last].time - self.past[at].time;
        let mut go_on = false;
        let mut leave = ui.ctx.take_escape();
        ui.row(|ui| {
            ui.caption(format!("{} / {}, \u{2212}{ago:.2} s", at + 1, last + 1));
            ui.row_right(|ui| {
                ui.spacing = 8.0;
                leave |= ui.add(Button::new("Leave").small()).clicked;
                go_on = ui.add(Button::new("Go on here").small().prominent()).clicked;
            });
        });
        if go_on {
            state.clone_from(&self.past[at].state);
            self.past.truncate(at + 1);
        }
        self.at = (!go_on && !leave).then_some(at);
        if self.at != Some(before) {
            ui.ctx.request_repaint();
        }
    }
}
