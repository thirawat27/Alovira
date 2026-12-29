//! The head of a page, and ways to go from one to the next.

mod tabs;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Corners, Icon, Id, Motion, Rect, Response, Sense, Spring, Ui, Vec2, rect, vec2,
};

pub use self::tabs::Tabs;
use crate::numbers::steps;
use crate::press::rubber;
use crate::status::paper;
use crate::util::{Text, changed, fade, medium, offer_hand, speed_by_hand};
use crate::window::corner_button;

/// What stands above everything on a page: its title, a few words about it, and what one can do
/// there.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{PageHeader, Widgets};
///
/// fn projects(ui: &mut Ui, projects: &mut Vec<String>) {
///     let head = PageHeader::new("Projects").text("What you work on at the moment.");
///     if head.show(ui, |ui| ui.prominent_button("New project")).clicked() {
///         projects.push("Untitled".into());
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct PageHeader<'a> {
    title: Text<'a>,
    text: Text<'a>,
}

impl<'a> PageHeader<'a> {
    /// Between the title and the text.
    const GAP: f32 = 4.0;

    /// The head of a page with this title.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), text: "".into() }
    }

    /// A few words about the page, below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Shows it. `actions` puts widgets in a row at the end, or below the words in a narrow region.
    /// Returns what it returned.
    pub fn show<R>(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui) -> R) -> R {
        const BESIDE: f32 = 20.0;
        const BELOW: f32 = 12.0;
        /// With less than this for the words, the widgets go below them.
        const NARROW: f32 = 220.0;
        let id = ui.name(("page header", &*self.title));
        let width = ui.available_width();
        // The size of the actions is known from the last time.
        let size: Vec2 = ui.ctx.get(id);
        let beside = width - size.x - BESIDE;
        let stacked = size.x > 0.0 && beside < NARROW;
        let room = Some(if stacked { width } else { beside }.max(40.0));
        let title = ui.layout_text(&self.title, &ui.ctx.theme.title(), room);
        let text = ui.layout_text(&self.text, &ui.ctx.theme.body(), room);
        let has_text = !self.text.is_empty();
        let words = title.size.y + if has_text { Self::GAP + text.size.y } else { 0.0 };

        let height = if stacked { words + BELOW + size.y } else { words.max(size.y) };
        let area = ui.allocate(vec2(width, height));
        // Beside each other, both are in the middle of the height.
        let (top, start) = if stacked {
            (area.min.y, vec2(area.min.x, area.max.y - size.y))
        } else {
            let y = area.center().y;
            (y - 0.5 * words, vec2(area.max.x - size.x, y - 0.5 * size.y))
        };
        let s = ui.surface;
        let place = Rect::from_min_size(vec2(area.min.x, top), title.size);
        ui.painter().text(place.min, &title, s.text());
        ui.describe(|| AccessNode::new(id, Role::Heading, place, &*self.title));
        if has_text {
            let place = Rect::from_min_size(vec2(area.min.x, place.max.y + Self::GAP), text.size);
            ui.painter().text(place.min, &text, s.secondary());
            ui.describe(|| AccessNode::new(id.with("text"), Role::Label, place, &*self.text));
        }

        // They may use the whole width, or those that fit into their room would never grow again.
        let room = Rect::from_min_size(start, vec2(width, area.max.y - start.y));
        let placed = ui.at(id.with("actions"), room, |ui| ui.row(actions)).inner;
        let new = placed.rect.size();
        if new.distance(size) > 0.25 {
            ui.ctx.set(id, new);
            ui.ctx.request_relayout();
        }
        placed.inner
    }
}

/// Pages of the same size, of which one is in sight. The hand pulls them to the side, and there are
/// arrows, dots and the arrow keys.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Carousel, Widgets};
///
/// const TIPS: [&str; 3] = ["Save often.", "Press Ctrl+K to search.", "Take a break."];
///
/// fn tips(ui: &mut Ui, tip: &mut usize) {
///     Carousel::new("Tips", tip, TIPS.len()).height(120.0).show(ui, |ui, i| {
///         ui.card(|ui| ui.label(TIPS[i]));
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Carousel<'a> {
    name: Text<'a>,
    page: &'a mut usize,
    count: usize,
    height: f32,
}

#[derive(Clone, Copy)]
struct Turn {
    /// Which page is in the middle, with what is between two of them.
    at: Spring,
    /// The same when the press began.
    grabbed: f32,
    pulled: bool,
}

impl<'a> Carousel<'a> {
    /// Between two pages.
    const GAP: f32 = 16.0;
    /// Height of what is below the pages.
    const BELOW: f32 = 26.0;

    /// Shows one of `count` pages, the first of which is 0. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, page: &'a mut usize, count: usize) -> Self {
        Self { name: name.into(), page, count, height: 200.0 }
    }

    /// Height of a page in points. The dots come below it.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }

    /// Shows it. `content` runs with the index of the page in sight, and while they move also with
    /// that of its neighbor. The response tells whether the user went to another page.
    pub fn show(self, ui: &mut Ui, mut content: impl FnMut(&mut Ui, usize)) -> Response {
        let id = ui.name(("carousel", &*self.name));
        let below = if self.count > 1 { Self::BELOW } else { 0.0 };
        let area = ui.allocate(vec2(ui.available_width(), self.height + below));
        let r = Response::idle(id, area);
        let Some(last) = self.count.checked_sub(1) else { return r };
        let frame = rect(area.min.x, area.min.y, area.width(), self.height);
        let dots = Rect::from_min_max(vec2(area.min.x, frame.max.y), area.max);
        let before = (*self.page).min(last);
        let mut turn = ui.ctx.try_get(id).unwrap_or(Turn {
            at: Spring::new(before as f32),
            grabbed: 0.0,
            pulled: false,
        });
        // Between here and a page that is gone there is nothing to see.
        if turn.at.value > last as f32 + 1.0 {
            turn.at = Spring::new(before as f32);
        }
        let mut now = turn.follow(ui, id, frame, (before, last)).min(last);
        self.show_pages(ui, id, frame, (turn.at.value, now), &mut content);
        ui.focus_ring(id, frame, 14.0);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Group, frame, &*self.name);
            node.value(format!("{} / {}", now + 1, self.count))
        });
        if last > 0 {
            now = arrows(ui, id, frame, (now, last));
            now = self.show_dots(ui, id, dots, now);
        }
        ui.ctx.set(id, turn);
        *self.page = now;
        if now != before {
            ui.ctx.request_repaint();
        }
        changed(r, now != before)
    }

    fn show_pages(
        &self,
        ui: &mut Ui,
        id: Id,
        frame: Rect,
        (at, now): (f32, usize),
        content: &mut impl FnMut(&mut Ui, usize),
    ) {
        // Only what moves is cut off. At rest, widgets may cast shadows beyond the page.
        let clip = if at == now as f32 { Rect::EVERYTHING } else { frame };
        let first = at.floor().max(0.0) as usize;
        let last = (at.ceil().max(0.0) as usize).min(self.count - 1);
        for i in first..=last {
            let x = (i as f32 - at) * (frame.width() + Self::GAP);
            let place = frame.translate(vec2(x, 0.0));
            ui.clipped(clip, |ui| {
                ui.reachable(i == now, |ui| {
                    ui.at(id.with(("page", i)), place, |ui| content(ui, i));
                });
            });
        }
    }

    /// Shows a dot for each page, or numbers for many of them. Returns the page to be on.
    fn show_dots(&self, ui: &mut Ui, id: Id, area: Rect, now: usize) -> usize {
        const PITCH: f32 = 16.0;
        const DOT: f32 = 7.0;
        const WIDEST: f32 = 320.0;
        let (s, whole) = (ui.surface, PITCH * self.count as f32);
        if whole > area.width().min(WIDEST) {
            let text = format!("{} / {}", now + 1, self.count);
            let text = ui.layout_text(&text, &medium(12.0), None);
            ui.painter().text_centered(area, &text, s.secondary(), 1.0);
            return now;
        }
        let mut to = now;
        let first = area.center() - vec2(0.5 * (whole - PITCH), 0.0);
        for i in 0..self.count {
            let center = first + vec2(PITCH * i as f32, 0.0);
            // Neither the Tab key nor a screen reader stops here, because the arrows do the same.
            let place = Rect::from_center_size(center, Vec2::splat(PITCH));
            let r = ui.interact(id.with(("dot", i)), place, Sense::Click);
            offer_hand(ui, &r);
            if r.clicked {
                to = i;
            }
            let on = fade(ui.ctx, r.id, i == now);
            let dot = Rect::from_center_size(center, Vec2::splat(DOT));
            ui.painter().fill(dot, Corners::Capsule, s.strong_fill().lerp(s.text(), on));
        }
        to
    }
}

/// Shows the arrows at both sides of a page. Returns the page to be on.
fn arrows(ui: &mut Ui, id: Id, frame: Rect, (now, last): (usize, usize)) -> usize {
    const INSET: f32 = 22.0;
    let (words, y) = (ui.ctx.theme.words, frame.center().y);
    let back = (frame.min.x + INSET, Icon::ChevronLeft, words.previous_page, now.checked_sub(1));
    let on = (now < last).then_some(now + 1);
    let on = (frame.max.x - INSET, Icon::ChevronRight, words.next_page, on);
    let mut to = now;
    for (i, (x, icon, name, goal)) in [back, on].into_iter().enumerate() {
        let place = Rect::from_center_size(vec2(x, y), Vec2::splat(24.0));
        // What a button is filled with cannot be seen on a picture.
        let paper = paper(ui).alpha(0.72);
        let clicked = ui.enabled(goal.is_some(), |ui| {
            ui.painter().fill(place, Corners::Capsule, paper);
            corner_button(ui, id.with(("arrow", i)), place.center(), icon, name).clicked
        });
        if let Some(goal) = goal.filter(|_| clicked) {
            to = goal;
        }
    }
    to
}

impl Turn {
    /// Moves with the hand and the keys, and on its own to the page to be on, which it returns.
    fn follow(
        &mut self,
        ui: &mut Ui,
        id: Id,
        frame: Rect,
        (before, last): (usize, usize),
    ) -> usize {
        /// How far the hand goes to the side before it pulls.
        const SLACK: f32 = 6.0;
        /// Seconds for which the page goes on after a throw.
        const THROW: f32 = 0.15;
        let pitch = (frame.width() + Carousel::GAP).max(1.0);
        let turns = ui.is_enabled() && last > 0;
        let input = &ui.ctx.input;
        let way = input.pointer.map_or(Vec2::ZERO, |p| p - input.press_origin);
        let sideways = turns && way.x.abs() > way.y.abs().max(SLACK);
        // Widgets on a page are registered later and get their clicks, but no pull to the side.
        if sideways {
            ui.ctx.take_press(id, frame.intersect(ui.clip()));
        }
        let r = ui.interact(id, frame, Sense::Drag);
        let mut goal = before as f32;
        if turns {
            ui.focusable(&r);
            if r.focused {
                goal += steps(ui, [Key::Right, Key::Left]) as f32;
            }
        }
        if ui.ctx.input.pressed {
            (self.grabbed, self.pulled) = (self.at.value, false);
        }
        self.pulled |= r.held && sideways;
        let end = last as f32;
        if self.pulled && r.held {
            let free = self.grabbed - way.x / pitch;
            let inside = free.clamp(0.0, end);
            let to = inside + rubber((free - inside) * pitch, 60.0) / pitch;
            let speed = speed_by_hand(self.at.velocity, to - self.at.value, ui.ctx.dt());
            self.at = Spring { value: to, velocity: speed };
            ui.ctx.request_repaint();
            return before;
        }
        if std::mem::take(&mut self.pulled) && r.released && !ui.ctx.input.canceled {
            // However fast the hand was, it goes no farther than to the next page.
            let thrown = (self.at.value + THROW * self.at.velocity).round();
            goal = thrown.clamp(goal - 1.0, goal + 1.0);
        }
        let goal = goal.clamp(0.0, end);
        let motion = ui.ctx.motion(Motion::new(0.40, 0.92));
        if self.at.step_within(goal, motion, ui.ctx.dt(), 0.0005) {
            ui.ctx.request_repaint();
        }
        goal as usize
    }
}
