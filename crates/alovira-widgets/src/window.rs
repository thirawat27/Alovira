//! Floating windows and fixed panels of glass.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::spring::{Spring, SpringVec2};
use alovira_core::{
    Corners, Cursor, Icon, Id, Insets, Material, Motion, Order, Placed, Rect, Response, Sense, Ui,
    Vec2, rect, vec2,
};

use crate::press::press;
use crate::scroll::fitted;
use crate::util::{
    Text, follow, glass, keep_inside, mix, offer_hand, one_line, scale_about, semibold, smoothstep,
};

/// A window inside of the window. It can be dragged by its title and folded, and when asked for
/// also resized and snapped to others.
#[must_use = "a window only appears with `show`"]
pub struct Window<'a> {
    title: Text<'a>,
    id: Option<Id>,
    position: Vec2,
    width: f32,
    height: Option<f32>,
    least: Option<Vec2>,
    snaps: bool,
    material: Option<Material>,
    place: Option<&'a mut Rect>,
    open: Option<&'a mut bool>,
}

#[derive(Clone, Copy)]
struct State {
    min: Vec2,
    /// Where the pointer took hold, measured from the corner or the edges that it pulls.
    grab: Vec2,
    width: f32,
    /// Height of the content with its frame, or what the user made of it.
    height: f32,
    /// The user or the program chose the height, so the content has to fit.
    fixed: bool,
    folded: bool,
    /// How far it was moved to snap to something.
    pull: Vec2,
    /// The way that is left to the place it snapped to.
    slide: SpringVec2,
}

/// Places of the windows in the last frame, for others to snap to.
#[derive(Clone, Default)]
struct Neighbors(Vec<(Id, Rect, u64)>);

impl<'a> Window<'a> {
    const TITLE: f32 = 46.0;
    const CORNERS: f32 = 26.0;
    const PADDING: f32 = 18.0;

    /// A window. Its title is also its identity, as long as it gets no [`Window::id`].
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self {
            title: title.into(),
            id: None,
            position: vec2(80.0, 80.0),
            width: 280.0,
            height: None,
            least: None,
            snaps: false,
            material: None,
            place: None,
            open: None,
        }
    }

    /// Tells it apart from others by something else than its title, for one that changes or that
    /// two windows share.
    pub fn id(mut self, id: impl Hash) -> Self {
        self.id = Some(Id::new(("window", Id::new(id))));
        self
    }

    /// Where it appears the first time.
    pub fn position(mut self, position: impl Into<Vec2>) -> Self {
        self.position = position.into();
        self
    }

    /// Width in points. The height follows the content.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Height in points, for content that fills what it gets, such as a scroll area.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Lets the user pull its edges, down to a smallest size. Width and height only count for
    /// the first time then.
    pub fn resizable(mut self, smallest: impl Into<Vec2>) -> Self {
        self.least = Some(smallest.into());
        self
    }

    /// Lets it snap to the edges of the screen and to other windows while it is dragged.
    pub fn snaps(mut self) -> Self {
        self.snaps = true;
        self
    }

    /// Changes the material. The thick one of the theme is used otherwise.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Keeps place and size in a variable, so that a program can store and change them. An empty
    /// rectangle means that the window has no place yet.
    pub fn place(mut self, place: &'a mut Rect) -> Self {
        self.place = Some(place);
        self
    }

    /// Adds a close button, and shows the window only while this is true.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Shows the window. Returns what the content returned while it is visible.
    pub fn show<R>(mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if ui.ctx.is_hidden() {
            return None;
        }
        let id = self.id.unwrap_or_else(|| Id::new(("window", &*self.title)));
        let closes = self.open.take();
        let kept = self.place.take();
        let open = closes.as_ref().is_none_or(|o| **o);
        let (goal, motion) =
            if open { (1.0, Motion::new(0.44, 0.70)) } else { (0.0, Motion::new(0.26, 1.0)) };
        let motion = ui.ctx.motion(motion);
        let k = follow(ui.ctx, id, 0.0, goal, motion, Spring::PRECISION);
        if !open && k < 0.005 {
            return None;
        }
        // It may come from a file, and be no place at all.
        let is_place = |r: &&Rect| !r.is_empty() && r.min.is_finite() && r.max.is_finite();
        let mut s = self.load(ui, id, kept.as_deref().filter(is_place));
        let goal = if s.folded { 1.0 } else { 0.0 };
        let fold = ui.ctx.animate(id.with("fold"), goal, Motion::new(0.40, 0.80));
        let (screen, ppp) = (ui.ctx.screen(), ui.ctx.pixels_per_point());
        let material = self.material.unwrap_or(ui.ctx.theme.thick);
        let surface = ui.ctx.theme.surface_of(&material.finish);
        let result = ui.layer(Order::Window, id, screen, surface, |ui| {
            let before = Rect::from_min_size(s.min, vec2(s.width, s.visible_height(fold, screen)));
            ui.interact(id.with("body"), before, Sense::Hover);
            let mut pulled = false;
            if let Some(least) = self.least.filter(|_| open && !s.folded && fold < 0.01) {
                let least = least.max(vec2(120.0, Self::TITLE + 2.0 * Self::PADDING));
                pulled = resize(ui, id, &mut s, least, screen);
            }
            let bar_size = vec2(s.width, Self::TITLE);
            let bar =
                ui.interact(id.with("bar"), Rect::from_min_size(s.min, bar_size), Sense::Drag);
            if let Some(p) = bar.pointer.filter(|_| bar.held) {
                self.drag(ui, id, &mut s, (p, bar.pressed), before.height());
            }
            s.folded ^= bar.double_clicked;
            s.min = keep_inside(Rect::from_min_size(s.min, bar_size), screen).snap(ppp).min;
            let motion = ui.ctx.motion(Motion::new(0.16, 1.0));
            if s.slide.step(Vec2::ZERO, motion, ui.ctx.dt()) {
                ui.ctx.request_repaint();
            }
            let at = s.min + s.slide.value();
            let strip = Rect::from_min_size(at, bar_size).snap(ppp);
            let strip = Rect::from_min_size(strip.min, bar_size);

            // Everything is placed after the move, so nothing lags behind the window.
            let full =
                Rect::from_min_size(strip.min, vec2(s.width, s.visible_height(fold, screen)));
            let scale = mix(0.82, 1.0, k);
            let scale = if (k - 1.0).abs() < 0.001 { 1.0 } else { scale };
            let body = scale_about(full, full.center(), scale);
            self.draw_body(ui, id, body, k, bar.held);

            let inner = ui.faded(smoothstep(0.3, 0.9, k), |ui| {
                self.title_bar(ui, id, &mut s, strip, closes);
                if fold > 0.995 {
                    return None;
                }
                let content = |ui: &mut Ui| ui.enabled(open, content);
                Some(
                    ui.faded(1.0 - fold, |ui| show_content(ui, id, &mut s, (strip, body), content)),
                )
            });
            if s.folded != (fold > 0.5) || bar.held || pulled {
                ui.ctx.request_repaint();
            }
            note_place(ui, id, open.then(|| Rect::from_min_size(s.min, full.size())));
            inner
        });
        if let Some(r) = kept {
            *r = Rect::from_min_size(s.min, vec2(s.width, s.height));
        }
        ui.ctx.set(id, s);
        result.inner
    }

    /// Draws the glass. A window that is held comes a little closer.
    fn draw_body(&self, ui: &mut Ui, id: Id, body: Rect, presence: f32, held: bool) {
        let held = ui.ctx.animate(id.with("held"), if held { 1.0 } else { 0.0 }, Motion::SMOOTH);
        let held = held.max(0.0);
        let mut material = self.material.unwrap_or(ui.ctx.theme.thick);
        material.shadow *= 1.0 + 0.35 * held;
        material.shadow_offset *= 1.0 + 0.3 * held;
        let mut g = glass(body, ui.ctx.theme.corners(Self::CORNERS, body.size()), material);
        g.presence = presence.clamp(0.0, 1.0);
        ui.surface = ui.glass(id, g, false);
    }

    /// The state of the last frame, with what the program has changed since.
    fn load(&self, ui: &mut Ui, id: Id, kept: Option<&Rect>) -> State {
        let mut s = ui.ctx.try_get(id).unwrap_or(State {
            min: self.position,
            grab: Vec2::ZERO,
            width: self.width,
            height: self.height.unwrap_or(Self::TITLE + 60.0),
            fixed: self.height.is_some(),
            folded: false,
            pull: Vec2::ZERO,
            slide: SpringVec2::default(),
        });
        if self.least.is_none() {
            s.width = self.width;
            s.fixed = self.height.is_some();
            s.height = self.height.unwrap_or(s.height);
        } else if let Some(r) = kept {
            s.fixed |= (r.height() - s.height).abs() > 0.5 && !s.folded;
            s.width = r.width();
            s.height = if s.folded { s.height } else { r.height() };
        }
        if let Some(r) = kept {
            s.min = r.min;
        }
        s
    }

    /// Moves the window with the pointer, and lets it stick to what is near.
    fn drag(&self, ui: &mut Ui, id: Id, s: &mut State, (p, pressed): (Vec2, bool), height: f32) {
        if pressed {
            (s.grab, s.pull) = (p - s.min, Vec2::ZERO);
        }
        s.min = p - s.grab;
        if self.snaps {
            let free = Rect::from_min_size(s.min, vec2(s.width, height));
            let pull = snap(free, &targets(ui, id, ui.ctx.screen()));
            // What the window jumps is taken back, and then made up for smoothly.
            s.slide.x.value -= pull.x - s.pull.x;
            s.slide.y.value -= pull.y - s.pull.y;
            s.pull = pull;
            s.min += pull;
        }
    }

    /// The title and the buttons at its sides.
    fn title_bar(
        &self,
        ui: &mut Ui,
        id: Id,
        s: &mut State,
        strip: Rect,
        closes: Option<&mut bool>,
    ) {
        // Distance of the buttons from the sides, and what they take there with some space.
        const SIDE: f32 = 24.0;
        const BUTTON: f32 = 42.0;
        let ink = ui.surface.text();
        let title = one_line(ui, &self.title, &semibold(14.0), strip.width() - 2.0 * BUTTON);
        ui.painter().text_centered(strip, &title, ink, 1.0);
        let y = strip.center().y;
        let icon = if s.folded { Icon::ChevronDown } else { Icon::ChevronUp };
        let words = ui.ctx.theme.words;
        let name = if s.folded { words.unfold } else { words.fold };
        let at = vec2(strip.max.x - SIDE, y);
        s.folded ^= corner_button(ui, id.with("folder"), at, icon, name).clicked;
        if let Some(open) = closes {
            let at = vec2(strip.min.x + SIDE, y);
            if corner_button(ui, id.with("closer"), at, Icon::Close, words.close).clicked {
                *open = false;
                ui.ctx.request_repaint();
            }
        }
    }
}

impl State {
    /// Height when nothing is folded away. What does not fit into the screen scrolls.
    fn open_height(&self, screen: Rect) -> f32 {
        self.height.min(screen.height().max(Window::TITLE + 3.0 * Window::PADDING))
    }

    /// Height with what is folded away left out.
    fn visible_height(&self, fold: f32, screen: Rect) -> f32 {
        mix(self.open_height(screen), Window::TITLE, fold).max(1.0)
    }

    /// Place below the title bar, as high as it can get.
    fn content_area(&self, strip: Rect, screen: Rect) -> Rect {
        let room = if self.fixed {
            self.open_height(screen) - Window::TITLE - Window::PADDING
        } else {
            screen.max.y - strip.max.y
        };
        let left = strip.min.x + Window::PADDING;
        rect(left, strip.max.y, self.width - 2.0 * Window::PADDING, room.max(0.0))
    }
}

/// Tells other windows where this one is, or that it is gone.
fn note_place(ui: &mut Ui, id: Id, place: Option<Rect>) {
    let (key, frame) = (neighbors(), ui.ctx.frame());
    let mut all = ui.ctx.try_get::<Neighbors>(key).unwrap_or_default();
    all.0.retain(|(i, _, seen)| *i != id && seen + 1 >= frame);
    all.0.extend(place.map(|r| (id, r, frame)));
    ui.ctx.set(key, all);
}

fn neighbors() -> Id {
    Id::new("windows to snap to")
}

/// Lines that the edges of a dragged window stick to: for its left, right, top and bottom edge.
struct Targets([Vec<f32>; 4]);

const GAP: f32 = 12.0;

fn targets(ui: &mut Ui, id: Id, screen: Rect) -> Vec<(Rect, Targets)> {
    let inside = screen.shrink(GAP);
    let sides =
        Targets([vec![inside.min.x], vec![inside.max.x], vec![inside.min.y], vec![inside.max.y]]);
    let mut all = vec![(Rect::EVERYTHING, sides)];
    let others = ui.ctx.try_get::<Neighbors>(neighbors()).unwrap_or_default();
    all.extend(others.0.iter().filter(|o| o.0 != id).map(|(_, r, _)| {
        let lines = Targets([
            vec![r.min.x, r.max.x + GAP],
            vec![r.max.x, r.min.x - GAP],
            vec![r.min.y, r.max.y + GAP],
            vec![r.max.y, r.min.y - GAP],
        ]);
        // Windows that are far away do not matter.
        (r.expand(2.0 * GAP), lines)
    }));
    all
}

/// How far a window has to move to the closest lines within reach.
fn snap(r: Rect, targets: &[(Rect, Targets)]) -> Vec2 {
    const REACH: f32 = 10.0;
    let closest = |edges: [f32; 2], first: usize| {
        targets
            .iter()
            .filter(|(near, _)| near.intersects(r))
            .flat_map(|(_, t)| {
                let of = move |i: usize| t.0[first + i].iter().map(move |line| line - edges[i]);
                of(0).chain(of(1))
            })
            .filter(|d| d.abs() <= REACH)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    };
    vec2(closest([r.min.x, r.max.x], 0), closest([r.min.y, r.max.y], 2))
}

/// Lets the user pull the sides and corners. Returns whether one of them is held.
fn resize(ui: &mut Ui, id: Id, s: &mut State, least: Vec2, screen: Rect) -> bool {
    const REACH: f32 = 5.0;
    const CORNER: f32 = 16.0;
    let r = Rect::from_min_size(s.min, vec2(s.width, s.open_height(screen)));
    let (a, b) = (r.min, r.max);
    let side = |x0, y0, x1, y1| Rect::from_min_max(vec2(x0, y0), vec2(x1, y1));
    // Which edges move: -1 is the left or upper one, 1 the right or lower one.
    let grips = [
        (vec2(-1.0, 0.0), side(a.x - REACH, a.y, a.x + REACH, b.y), Cursor::ResizeHorizontal),
        (vec2(1.0, 0.0), side(b.x - REACH, a.y, b.x + REACH, b.y), Cursor::ResizeHorizontal),
        (vec2(0.0, 1.0), side(a.x, b.y - REACH, b.x, b.y + REACH), Cursor::ResizeVertical),
        (
            vec2(-1.0, 1.0),
            Rect::from_center_size(vec2(a.x + 5.0, b.y - 5.0), Vec2::splat(CORNER)),
            Cursor::ResizeAntiDiagonal,
        ),
        (
            vec2(1.0, 1.0),
            Rect::from_center_size(vec2(b.x - 5.0, b.y - 5.0), Vec2::splat(CORNER)),
            Cursor::ResizeDiagonal,
        ),
    ];
    let mut pulled = false;
    for (i, (way, place, cursor)) in grips.into_iter().enumerate() {
        let grip = ui.interact(id.with(("grip", i)), place, Sense::Drag);
        if grip.hovered || grip.held {
            ui.ctx.set_cursor(cursor);
        }
        let Some(p) = grip.pointer.filter(|_| grip.held) else { continue };
        pulled = true;
        let edge = vec2(if way.x < 0.0 { a.x } else { b.x }, b.y);
        if grip.pressed {
            s.grab = p - edge;
        }
        let to = (p - s.grab).max(screen.min).min(screen.max);
        if way.x > 0.0 {
            s.width = (to.x - a.x).max(least.x);
        } else if way.x < 0.0 {
            s.width = (b.x - to.x).max(least.x);
            s.min.x = b.x - s.width;
        }
        if way.y > 0.0 {
            s.height = (to.y - a.y).max(least.y);
            s.fixed = true;
        }
    }
    pulled
}

pub(crate) fn corner_button(ui: &mut Ui, id: Id, center: Vec2, icon: Icon, name: &str) -> Response {
    let place = Rect::from_center_size(center, Vec2::splat(24.0));
    let r = ui.interact(id, place, Sense::Click);
    ui.focusable(&r);
    offer_hand(ui, &r);
    let p = press(ui, &r, 1.0);
    let s = ui.surface;
    let mut painter = ui.painter();
    painter.fill(p.rect, Corners::Capsule, s.fill().fade(1.0 + p.hover));
    painter.icon(p.rect.center(), 13.0 * p.scale, icon, s.text());
    ui.focus_ring(id, place, Corners::Capsule);
    ui.describe(|| AccessNode::new(id, Role::Button, place, name));
    r
}

/// A piece of glass at a fixed place, such as a side bar or a tool bar.
#[derive(Clone, Debug)]
#[must_use = "a panel only appears with `show`"]
pub struct Panel {
    id: Id,
    rect: Rect,
    corners: Corners,
    material: Option<Material>,
    padding: Insets,
    adaptive: bool,
    order: Order,
}

impl Panel {
    /// A panel with a name that no other panel has.
    pub fn new(name: impl Hash, rect: Rect) -> Self {
        Self {
            id: Id::new("panel").with(name),
            rect,
            corners: Corners::Smooth(28.0),
            material: None,
            padding: Insets::all(14.0),
            adaptive: false,
            order: Order::Bar,
        }
    }

    /// Changes the corners.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Changes the material. The thick one of the theme is used otherwise.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Space between the edge and the content.
    pub fn padding(mut self, padding: impl Into<Insets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Lets it turn light or dark with what lies behind it. Good for small panels.
    pub fn adaptive(mut self) -> Self {
        self.adaptive = true;
        self
    }

    /// Which layers it covers.
    pub fn order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    /// Shows the panel.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Placed<R> {
        let r = self.rect.snap(ui.ctx.pixels_per_point());
        let material = self.material.unwrap_or(ui.ctx.theme.thick);
        let surface = ui.ctx.theme.surface_of(&material.finish);
        ui.layer(self.order, self.id, r.inset(self.padding), surface, |ui| {
            ui.interact(self.id, r, Sense::Hover);
            ui.surface = ui.glass(self.id, glass(r, self.corners, material), self.adaptive);
            content(ui)
        })
    }
}

/// Shows what is in a window below its title, and takes its height.
fn show_content<R>(
    ui: &mut Ui,
    id: Id,
    s: &mut State,
    (title, body): (Rect, Rect),
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let screen = ui.ctx.screen();
    let place = s.content_area(title, screen);
    let below = s.open_height(screen) - title.height();
    let panel = rect(title.min.x, title.max.y, s.width, below);
    // What is too wide ends at the padding, and not at the very edge.
    let sides = place.expand2(vec2(12.0, 0.0));
    let clip = Rect::from_min_max(vec2(sides.min.x, body.min.y), vec2(sides.max.x, body.max.y));
    let clip = if s.fixed { body.intersect(clip) } else { body };
    let area = (place, Window::PADDING);
    let content = |ui: &mut Ui| fitted(ui, id.with("content"), panel, area, content);
    let (inner, needed) = ui.clipped(clip, content);
    let new = title.height() + needed;
    if !s.fixed && (new - s.height).abs() > 0.5 {
        s.height = new;
        ui.ctx.request_relayout();
    }
    inner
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
        places: [Rect; 2],
    }

    impl Bench {
        fn new() -> Self {
            let ctx = Context::new(TextEngine::new());
            let places = [rect(40.0, 40.0, 200.0, 160.0), rect(400.0, 100.0, 200.0, 200.0)];
            let mut b = Self { ctx, time: 0.0, places };
            b.run(&[], 60);
            b
        }

        fn run(&mut self, events: &[Event], frames: usize) {
            let view = Viewport { size: vec2(800.0, 600.0), pixels_per_point: 1.0 };
            for i in 0..frames {
                self.time += 1.0 / 60.0;
                let events = if i == 0 { events } else { &[] };
                let places = &mut self.places;
                self.ctx.run(view, self.time, events.iter().cloned(), |ctx| {
                    Ui::root(ctx, |ui| {
                        for (name, place) in ["a", "b"].into_iter().zip(places.iter_mut()) {
                            let window = Window::new(name).resizable((150.0, 120.0)).snaps();
                            window.place(place).show(ui, |_| ());
                        }
                    });
                });
            }
        }

        fn drag(&mut self, from: Vec2, to: Vec2) {
            self.run(&[Event::PointerMoved(from)], 2);
            self.run(&[Event::PointerDown], 2);
            self.run(&[Event::PointerMoved(from.lerp(to, 0.5))], 2);
            self.run(&[Event::PointerMoved(to)], 30);
            self.run(&[Event::PointerUp], 3);
        }
    }

    #[test]
    fn a_stored_place_is_used_and_kept() {
        let b = Bench::new();
        assert_eq!(b.places[0], rect(40.0, 40.0, 200.0, 160.0));
        assert_eq!(b.places[1], rect(400.0, 100.0, 200.0, 200.0));
    }

    #[test]
    fn windows_snap_to_the_screen_and_to_each_other() {
        let mut b = Bench::new();
        b.drag(vec2(140.0, 60.0), vec2(140.0 - 25.0, 60.0 + 200.0));
        assert_eq!(b.places[0].min, vec2(GAP, 240.0), "the left edge of the screen");
        // Its right edge comes close to the left edge of the other window.
        b.drag(vec2(112.0, 260.0), vec2(112.0 + 172.0, 260.0 - 137.0));
        assert_eq!(b.places[0].min, vec2(400.0 - GAP - 200.0, 100.0));
        b.drag(vec2(288.0, 120.0), vec2(288.0, 120.0 + 60.0));
        assert_eq!(b.places[0].min, vec2(188.0, 160.0), "nothing holds it farther away");
    }

    #[test]
    fn edges_can_be_pulled_down_to_the_smallest_size() {
        let mut b = Bench::new();
        b.drag(vec2(237.0, 197.0), vec2(337.0, 247.0));
        assert_eq!(b.places[0], rect(40.0, 40.0, 300.0, 210.0));
        b.drag(vec2(40.0, 120.0), vec2(60.0, 120.0));
        assert_eq!(b.places[0], rect(60.0, 40.0, 280.0, 210.0), "the right edge stays");
        b.drag(vec2(340.0, 120.0), vec2(0.0, 120.0));
        assert_eq!(b.places[0].width(), 150.0);
        b.drag(vec2(130.0, 250.0), vec2(130.0, 5000.0));
        assert_eq!(b.places[0].max.y, 600.0, "not past the screen");
    }

    #[test]
    fn only_close_lines_attract() {
        let line = |x: f32| (Rect::EVERYTHING, Targets([vec![x], vec![], vec![], vec![]]));
        let r = rect(100.0, 0.0, 50.0, 50.0);
        assert_eq!(snap(r, &[line(93.0), line(104.0)]), vec2(4.0, 0.0));
        assert_eq!(snap(r, &[line(80.0)]), Vec2::ZERO);
    }
}
