//! Things that float: a round button that can be put anywhere, and a title bar for windows
//! without the frame of the system.

use alovira_core::access::{AccessNode, Role};
use alovira_core::context::Command;
use alovira_core::spring::SpringVec2;
use alovira_core::{
    Color, Corners, Icon, Id, Material, Motion, Order, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use crate::popup::{popup, presence};
use crate::press::press;
use crate::util::{Text, by_hand, entered, glass, offer_hand, one_line, semibold, with};
use crate::window::corner_button;

/// A round button above everything else. The user can drag it anywhere, and it goes to the
/// closest side when it is let go. A click opens a bubble with more.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::{Bubble, Widgets};
///
/// fn help(ui: &mut Ui, unread: u32) {
///     Bubble::new("Help", Icon::Chat).badge(unread).show(ui, |ui| {
///         ui.label("How can we help?");
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a bubble only appears with `show`"]
pub struct Bubble<'a> {
    name: Text<'a>,
    icon: Icon,
    badge: u32,
    size: f32,
    width: f32,
    start: Vec2,
    color: Option<Color>,
    material: Option<Material>,
}

#[derive(Clone, Copy)]
struct State {
    center: SpringVec2,
    grab: Vec2,
    /// Where it rests: the side, and the height as a part of the window.
    right: bool,
    height: f32,
    dragged: bool,
}

/// The place at a side, with the height as a part of `room`.
fn resting(room: Rect, right: bool, height: f32) -> Vec2 {
    let x = if right { room.max.x } else { room.min.x };
    vec2(x, room.min.y + height * room.height().max(0.0))
}

impl State {
    /// Moves the button with the pointer, or to the side where it belongs.
    fn follow(&mut self, ui: &mut Ui, r: &Response, room: Rect) {
        if r.pressed {
            self.grab = r.pointer.unwrap_or_default() - r.rect.center();
            self.dragged = false;
        }
        let far = r.pointer.is_some_and(|p| p.distance(ui.ctx.input.press_origin) > 5.0);
        self.dragged |= r.held && far;
        let dt = ui.ctx.dt();
        if let Some(p) = r.pointer.filter(|_| r.held && self.dragged) {
            // It stays close to the pointer, and its speed decides where it goes after.
            let motion = by_hand(&ui.ctx.theme, Motion::new(0.10, 0.9));
            self.center.step(room.clamp(p - self.grab), motion, dt);
            ui.ctx.request_repaint();
            return;
        }
        if r.released && self.dragged {
            let aim = self.center.value() + self.center.velocity() * 0.12;
            self.right = aim.x > room.center().x;
            self.height = ((aim.y - room.min.y) / room.height().max(1.0)).clamp(0.0, 1.0);
        }
        let motion = ui.ctx.motion(Motion::new(0.42, 0.68));
        if self.center.step_within(resting(room, self.right, self.height), motion, dt, 0.05) {
            ui.ctx.request_repaint();
        }
    }
}

impl<'a> Bubble<'a> {
    const MARGIN: f32 = 16.0;

    /// A button with a name that no other one has.
    pub fn new(name: impl Into<Text<'a>>, icon: Icon) -> Self {
        Self {
            name: name.into(),
            icon,
            badge: 0,
            size: 54.0,
            width: 280.0,
            start: vec2(1.0, 0.8),
            color: None,
            material: None,
        }
    }

    /// A number in a red dot, for things that wait. 0 shows none.
    pub fn badge(mut self, count: u32) -> Self {
        self.badge = count;
        self
    }

    /// Diameter in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Width of what it opens.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Where it starts, as a part of the window: (0, 0) is the top left, (1, 1) the bottom right.
    pub fn start(mut self, start: impl Into<Vec2>) -> Self {
        self.start = start.into();
        self
    }

    /// Gives it a color.
    pub fn tint(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The old name of `tint`.
    #[deprecated(since = "0.10.0", note = "it has the name `tint` now")]
    pub fn tinted(self, color: Color) -> Self {
        self.tint(color)
    }

    /// Changes the material. The regular one of the theme is used otherwise.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Shows the button. Returns what the content returned while the bubble is open.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if ui.ctx.is_hidden() {
            return None;
        }
        let id = Id::new(("bubble", &*self.name));
        let popup_id = id.with("popup");
        let screen = ui.ctx.screen();
        let room = screen.shrink(Self::MARGIN + 0.5 * self.size);
        let mut s = ui.ctx.try_get(id).unwrap_or_else(|| {
            let (right, height) = (self.start.x >= 0.5, self.start.y.clamp(0.0, 1.0));
            State {
                center: SpringVec2::new(resting(room, right, height)),
                grab: Vec2::ZERO,
                right,
                height,
                dragged: false,
            }
        });
        let inner = ui.layer(Order::Window, id, screen, ui.surface, |ui| {
            let size = Vec2::splat(self.size);
            let place = Rect::from_center_size(s.center.value(), size);
            let r = ui.interact(id, place, Sense::Drag);
            ui.focusable(&r);
            offer_hand(ui, &r);
            s.follow(ui, &r, room);
            if (r.clicked && !s.dragged) || entered(ui, &r) {
                ui.ctx.set_open(popup_id, true);
            }
            // A screen reader may click it later.
            s.dragged &= r.held;
            let center = s.center.value();
            let now = with(r, |r| r.rect = Rect::from_center_size(center, size));
            let now = with(now, |r| r.rect = now.rect.snap(ui.ctx.pixels_per_point()));
            // It swells while it is held. Following the pointer is enough of a pull.
            let held = now.held && !s.dragged;
            let p = press(ui, &with(now, |r| r.held = held), 1.0);

            let fade = 1.0 - presence(ui.ctx, popup_id);
            let mut m = self.material.unwrap_or(ui.ctx.theme.regular);
            if let Some(c) = self.color {
                m = crate::tinted_glass(m, c);
            }
            let mut g = glass(p.rect, Corners::Capsule, m);
            p.apply(&mut g);
            g.presence = fade;
            let surface = ui.glass(id, g, true);
            let ink = self.color.map_or(surface.text(), Color::contrasting);
            let mut painter = ui.painter().faded(fade);
            painter.icon(p.rect.center(), 0.46 * self.size * p.scale, self.icon, ink);
            ui.focus_ring(id, p.rect, Corners::Capsule);
            if self.badge > 0 {
                self.draw_badge(ui, p.rect, fade);
            }
            let open = ui.ctx.is_open(popup_id);
            ui.describe(|| {
                let name = match self.badge {
                    0 => self.name.to_string(),
                    n => format!("{}, {n}", self.name),
                };
                AccessNode::new(id, Role::Button, now.rect, name).expanded(open)
            });
            now.rect
        });
        ui.ctx.set(id, s);
        popup(ui, popup_id, inner.inner, self.width, |ui| ui.padded(8.0, content).inner)
    }
}

impl Bubble<'_> {
    fn draw_badge(&self, ui: &mut Ui, body: Rect, opacity: f32) {
        let text = if self.badge > 99 { "99+".into() } else { self.badge.to_string() };
        let label = ui.layout_text(&text, &semibold(11.0), None);
        let size = vec2((label.size.x + 10.0).max(19.0), 19.0);
        let place = Rect::from_center_size(vec2(body.max.x - 7.0, body.min.y + 7.0), size);
        // A little darker, so that the small number stands out.
        let danger = ui.ctx.theme.danger.lerp(Color::BLACK, 0.14);
        let mut painter = ui.painter().faded(opacity);
        painter.fill(place, Corners::Capsule, danger);
        painter.text_centered(place, &label, danger.contrasting(), 1.0);
    }
}

/// Title bar for a window without the frame of the system. It moves the window, and a double
/// click lets it fill the screen.
#[derive(Clone, Debug)]
#[must_use = "a title bar only appears with `show`"]
pub struct TitleBar<'a> {
    title: Text<'a>,
    height: f32,
    maximize: bool,
}

impl<'a> TitleBar<'a> {
    /// A bar with a title and buttons to minimize, maximize and close.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), height: 44.0, maximize: true }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Leaves out what makes the window fill the screen, for windows of a fixed size.
    pub fn fixed_size(mut self) -> Self {
        self.maximize = false;
        self
    }

    /// Shows the bar over the whole width of the region. The content goes to its left end.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let width = ui.available_width();
        let bar = ui.allocate(vec2(width, self.height));
        let id = ui.name("title bar");
        let r = window_handle(ui, id, bar);
        if r.double_clicked && self.maximize {
            ui.ctx.command(Command::ToggleMaximized);
        }
        let words = ui.ctx.theme.words;
        let all = [
            (Icon::Close, words.close, Command::Close),
            (Icon::Maximize, words.maximize, Command::ToggleMaximized),
            (Icon::Minus, words.minimize, Command::Minimize),
        ];
        let mut x = bar.max.x - 0.5 * self.height;
        for (icon, name, command) in all {
            if icon == Icon::Maximize && !self.maximize {
                continue;
            }
            let at = vec2(x, bar.center().y);
            if corner_button(ui, id.with(icon.label()), at, icon, name).clicked {
                ui.ctx.command(command);
            }
            x -= 32.0;
        }
        // In the middle of the bar, or beside the buttons where that is too close to them.
        let (from, to) = (bar.min.x + 12.0, x + 12.0);
        let title = one_line(ui, &self.title, &semibold(13.0), to - from);
        let least = from + 0.5 * title.size.x;
        let middle = bar.center().x.min(to - 0.5 * title.size.x).max(least);
        let ink = ui.surface.text();
        let place = Rect::from_center_size(vec2(middle, bar.center().y), title.size);
        ui.painter().text_centered(place, &title, ink, 1.0);
        let left = rect(bar.min.x + 12.0, bar.min.y, (x - bar.min.x).max(0.0), self.height);
        ui.at(id.with("content"), left, content).inner
    }
}

/// Lets the user move the window of the system by an area of it.
pub(crate) fn window_handle(ui: &mut Ui, id: Id, area: Rect) -> Response {
    let r = ui.interact(id, area, Sense::Press);
    if r.pressed && !r.double_clicked {
        ui.ctx.command(Command::DragWindow);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::context::Viewport;
    use alovira_core::input::Event;
    use alovira_core::{Context, TextEngine};

    struct Bench {
        ctx: Context,
        time: f64,
        place: Rect,
        opened: bool,
    }

    impl Bench {
        fn run(&mut self, events: &[Event], frames: usize) -> Vec<Command> {
            let view = Viewport::new(vec2(400.0, 300.0), 1.0);
            let mut commands = Vec::new();
            for i in 0..frames {
                self.time += 1.0 / 60.0;
                let events = if i == 0 { events } else { &[] };
                let (mut opened, id) = (false, Id::new(("bubble", "b")));
                let out = self.ctx.run(view, self.time, events.iter().cloned(), |ctx| {
                    Ui::root(ctx, |ui| {
                        TitleBar::new("t").show(ui, |_| ());
                        opened = Bubble::new("b", Icon::Chat).show(ui, |_| ()).is_some();
                    });
                });
                let center = self.ctx.try_get::<State>(id).expect("a state").center.value();
                self.place = Rect::from_center_size(center, Vec2::splat(54.0));
                self.opened = opened;
                commands.extend(out.commands);
            }
            commands
        }

        fn new() -> Self {
            let ctx = Context::new(TextEngine::new());
            let mut b = Self { ctx, time: 0.0, place: Rect::ZERO, opened: false };
            b.run(&[], 3);
            b
        }
    }

    #[test]
    fn a_bubble_goes_to_the_closest_side_and_only_a_click_opens_it() {
        let mut b = Bench::new();
        assert_eq!(b.place.center().x, 400.0 - 16.0 - 27.0);
        let from = b.place.center();
        b.run(&[Event::PointerMoved(from)], 2);
        b.run(&[Event::PointerDown], 2);
        b.run(&[Event::PointerMoved(vec2(90.0, 120.0))], 60);
        assert!(b.place.center().distance(vec2(90.0, 120.0)) < 1.0);
        b.run(&[Event::PointerUp], 120);
        assert!((b.place.center().x - 43.0).abs() < 0.1, "{:?}", b.place);
        assert!((b.place.center().y - 120.0).abs() < 1.0);
        assert!(!b.opened, "dragging does not open it");
        b.run(&[Event::PointerMoved(b.place.center())], 2);
        b.run(&[Event::PointerDown], 2);
        b.run(&[Event::PointerUp], 10);
        assert!(b.opened);
    }

    #[test]
    fn the_title_bar_moves_the_window() {
        let mut b = Bench::new();
        b.run(&[Event::PointerMoved(vec2(60.0, 20.0))], 2);
        assert_eq!(b.run(&[Event::PointerDown], 2), [Command::DragWindow]);
        assert_eq!(b.run(&[Event::PointerUp], 1), []);
        assert_eq!(b.run(&[Event::PointerDown], 2), [Command::ToggleMaximized]);
        b.run(&[Event::PointerUp], 2);
        b.run(&[Event::PointerMoved(vec2(400.0 - 22.0, 22.0))], 2);
        assert_eq!(b.run(&[Event::PointerDown], 2), []);
        assert_eq!(b.run(&[Event::PointerUp], 2), [Command::Close]);
    }
}
