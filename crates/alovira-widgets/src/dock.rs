//! Panes with tabs that the user arranges by dragging.

mod tree;

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::SpringRect;
use alovira_core::{
    Corners, Cursor, Icon, Id, Motion, Order, Rect, Sense, TextStyle, Ui, Vec2, rect, vec2,
};

pub use self::tree::Dock;
use self::tree::Spot;
use crate::numbers::Asked;
use crate::split::KEY_STEP;
use crate::util::{Text, entered, fade, glass, line_steps, medium, on_glass};

/// Shows a [`Dock`]: panes with tabs that the user drags to other places, and lines between them
/// that change their size.
///
/// A tab that is dropped near an edge of a pane gets a pane of its own there. What is in a tab
/// keeps its state when it moves, because a tab is known by its hash.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Dock, DockArea, Widgets};
///
/// #[derive(Hash)]
/// enum Tool {
///     Files,
///     Editor,
/// }
///
/// fn start() -> Dock<Tool> {
///     Dock::beside(0.3, Dock::tabs([Tool::Files]), Dock::tabs([Tool::Editor]))
/// }
///
/// fn tools(ui: &mut Ui, dock: &mut Dock<Tool>) {
///     let name = |t: &Tool| match t {
///         Tool::Files => "Files".into(),
///         Tool::Editor => "Editor".into(),
///     };
///     DockArea::new("tools").show(ui, dock, name, |ui, tool| match tool {
///         Tool::Files => _ = ui.label("main.rs"),
///         Tool::Editor => _ = ui.label("fn main() {}"),
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct DockArea {
    name: Id,
    closable: bool,
}

/// The tab that is dragged.
struct Carried {
    area: Id,
    /// The program may move it meanwhile, so its place is not enough.
    tab: Id,
    title: String,
}

/// A pane that was shown, for finding out where a tab is dropped.
struct Shown {
    path: u64,
    place: Rect,
    /// Middle of every tab.
    middles: Vec<f32>,
}

/// Goes through all panes. `'t` is how long the titles live.
struct Walk<'f, 't, T> {
    id: Id,
    closable: bool,
    title: &'f dyn Fn(&T) -> Text<'t>,
    content: &'f mut dyn FnMut(&mut Ui, &mut T),
    shown: Vec<Shown>,
    closed: Option<(u64, usize)>,
}

/// A tab in the head of its pane.
struct Tab<'a> {
    id: Id,
    /// What it is known by, wherever it is.
    key: Id,
    name: &'a str,
    place: Rect,
    active: bool,
    hover: f32,
}

impl DockArea {
    const HEAD: f32 = 36.0;
    const GAP: f32 = 8.0;
    /// Smallest size of a pane.
    const LEAST: f32 = 120.0;

    /// An area with a name that no other one in the region has.
    pub fn new(name: impl Hash) -> Self {
        Self { name: Id::new(name), closable: false }
    }

    /// Puts a cross on every tab.
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    /// Shows the panes in all the space that is left. `title` names a tab, and `content` shows
    /// what is in the visible ones. Returns a tab that was closed.
    pub fn show<'t, T: Hash>(
        self,
        ui: &mut Ui,
        dock: &mut Dock<T>,
        title: impl Fn(&T) -> Text<'t>,
        mut content: impl FnMut(&mut Ui, &mut T),
    ) -> Option<T> {
        let id = ui.name(("dock", self.name));
        let area = ui.allocate(ui.available().size());
        let (title, content) = (&title, &mut content);
        let (closable, shown) = (self.closable, Vec::new());
        let mut walk = Walk { id, closable, title, content, shown, closed: None };
        walk.show_node(ui, dock, 1, area);

        let Walk { shown, closed, .. } = walk;
        self.carry(ui, id, dock, area, &shown);
        let (path, index) = closed?;
        let closed = dock.take(path, index);
        dock.tidy();
        ui.ctx.request_repaint();
        closed
    }

    /// Shows where the dragged tab would go, and puts it there once it is let go.
    fn carry<T: Hash>(&self, ui: &mut Ui, id: Id, dock: &mut Dock<T>, area: Rect, shown: &[Shown]) {
        let mark = id.with("mark");
        let own = ui.ctx.dragged::<Carried>().filter(|c| c.area == id);
        let Some((from, title)) = own.map(|c| (c.tab, c.title.clone())) else {
            ui.ctx.take::<SpringRect>(mark);
            return;
        };
        let from = dock.find(1, &|t| Id::new(t) == from);
        let Some(from) = from.filter(|_| !ui.ctx.input.take_key(Key::Escape)) else {
            ui.ctx.cancel_drag();
            return;
        };
        let pointer = ui.ctx.input.pointer.unwrap_or(Vec2::ZERO);
        let target = shown.iter().find(|s| s.place.contains(pointer)).and_then(|s| {
            let (spot, place) = Self::spot(s, pointer);
            // A pane with one tab cannot be parted from itself.
            let alone = s.path == from.0 && s.middles.len() == 1;
            (!alone).then_some((s.path, spot, place))
        });
        if ui.ctx.take_drop::<Carried>(area).is_some() {
            if let Some((to, spot, _)) = target {
                dock.move_tab(from, (to, spot));
            }
            ui.ctx.request_repaint();
            return;
        }
        ui.ctx.set_cursor(if target.is_some() { Cursor::Grab } else { Cursor::Forbidden });
        if let Some((_, _, place)) = target {
            draw_target(ui, mark, place);
        } else {
            ui.ctx.take::<SpringRect>(mark);
        }

        draw_carried(ui, id, &title, pointer);
    }

    /// Where a tab goes that is dropped at a point in a pane, and the space it gets.
    fn spot(s: &Shown, p: Vec2) -> (Spot, Rect) {
        let r = s.place;
        if p.y < r.min.y + Self::HEAD {
            return (Spot::Among(s.middles.iter().filter(|x| p.x > **x).count()), r);
        }
        let at = vec2((p.x - r.min.x) / r.width(), (p.y - r.min.y) / r.height());
        // Distance to each edge, as a share of the pane.
        let edges = [
            (at.x, Spot::Beside { stacked: false, first: true }),
            (1.0 - at.x, Spot::Beside { stacked: false, first: false }),
            (at.y, Spot::Beside { stacked: true, first: true }),
            (1.0 - at.y, Spot::Beside { stacked: true, first: false }),
        ];
        let nearest = edges.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest.filter(|e| e.0 < 0.25) {
            Some((_, spot @ Spot::Beside { stacked, first })) => {
                let [a, b] = halves(r, stacked, 0.5, 0.0);
                (spot, if first { a } else { b })
            }
            _ => (Spot::Among(s.middles.len()), r),
        }
    }
}

impl<T: Hash> Walk<'_, '_, T> {
    fn show_node(&mut self, ui: &mut Ui, dock: &mut Dock<T>, path: u64, area: Rect) {
        match dock {
            Dock::Tabs { tabs, active } => self.show_pane(ui, (tabs, active), path, area),
            Dock::Split { stacked, part, panes } => {
                let line = self.id.with(("line", path));
                let [first, second] = divide(ui, line, area, *stacked, part);
                let [a, b] = &mut **panes;
                self.show_node(ui, a, 2 * path, first);
                self.show_node(ui, b, 2 * path + 1, second);
            }
        }
    }

    fn show_pane(
        &mut self,
        ui: &mut Ui,
        (tabs, active): (&mut [T], &mut usize),
        path: u64,
        place: Rect,
    ) {
        *active = (*active).min(tabs.len().saturating_sub(1));
        let (s, corners) = (ui.surface, ui.ctx.theme.corners(Corners::Smooth(14.0), place.size()));
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill().fade(0.5));
        painter.stroke(place, corners, 1.0, s.separator());

        let head = rect(place.min.x + 4.0, place.min.y, place.width() - 8.0, DockArea::HEAD);
        let middles = self.show_head(ui, (tabs, active), path, head);
        self.shown.push(Shown { path, place, middles });

        let Some(tab) = tabs.get_mut(*active) else { return };
        let inner = Rect::from_min_max(vec2(place.min.x, head.max.y), place.max).shrink(1.0);
        let area = inner.expand2(vec2(-9.0, -5.0));
        let id = self.id.with(("content", Id::new(&*tab)));
        ui.clipped(inner, |ui| ui.at(id, area, |ui| (self.content)(ui, tab)));
    }

    /// Shows the tabs of a pane. Returns the middle of each.
    fn show_head(
        &mut self,
        ui: &mut Ui,
        (tabs, active): (&[T], &mut usize),
        path: u64,
        head: Rect,
    ) -> Vec<f32> {
        let most = head.width() / tabs.len().max(1) as f32;
        let (mut x, mut middles) = (head.min.x, Vec::new());
        for (i, tab) in tabs.iter().enumerate() {
            let (key, name) = (Id::new(tab), (self.title)(tab));
            let wide = ui.layout_text(&name, &tab_style(), None).size.x + 24.0 + self.cross();
            let space = rect(x, head.min.y, wide.min(most), head.height());
            x = space.max.x;
            middles.push(space.center().x);
            let id = self.id.with(("tab", key));
            let place = space.expand2(vec2(-1.0, -4.0));
            let mut tab = Tab { id, key, name: &name, place, active: i == *active, hover: 0.0 };
            if self.use_tab(ui, &mut tab) {
                *active = i;
                ui.ctx.request_repaint();
            }
            self.draw_tab(ui, &tab);
            if self.closable && close_button(ui, &tab) {
                self.closed = Some((path, i));
            }
        }
        middles
    }

    /// Width of the cross on a tab.
    fn cross(&self) -> f32 {
        if self.closable { 20.0 } else { 0.0 }
    }

    /// Lets the user choose and drag a tab. Returns whether it was chosen.
    fn use_tab(&self, ui: &mut Ui, tab: &mut Tab) -> bool {
        let r = ui.interact(tab.id, tab.place, Sense::Drag);
        ui.focusable(&r);
        let chosen = (r.pressed && !ui.ctx.has_finger()) || r.clicked || entered(ui, &r);
        let far = ui.ctx.input.press_origin.distance(r.pointer.unwrap_or(Vec2::ZERO)) > 6.0;
        if r.held && far && ui.ctx.drag_source().is_none() {
            let carried = Carried { area: self.id, tab: tab.key, title: tab.name.to_owned() };
            ui.ctx.start_drag(tab.id, carried);
        }
        tab.active |= chosen;
        tab.hover = fade(ui.ctx, tab.id.with("hover"), r.hovered && !tab.active);
        chosen
    }

    fn draw_tab(&self, ui: &mut Ui, tab: &Tab) {
        let (s, place) = (ui.surface, tab.place);
        let (ink, fill) = match tab.active {
            true => (s.text(), s.strong_fill()),
            false => (s.secondary(), s.fill().fade(tab.hover)),
        };
        let room = (place.width() - 22.0 - self.cross()).max(6.0);
        let text = ui.layout_text(tab.name, &tab_style(), Some(room));
        let corners = |ui: &Ui, radius| ui.ctx.theme.corners(radius, place.size());
        let (outer, inner) = (corners(ui, 10.0), corners(ui, 6.5));
        let mut painter = ui.painter();
        painter.fill(place, outer, fill);
        let at = vec2(place.min.x + 11.0, place.center().y - text.size.y * 0.5);
        painter.text(at, &text, ink);
        ui.focus_ring(tab.id, place.shrink(3.5), inner);
        ui.describe(|| AccessNode::new(tab.id, Role::Tab, place, tab.name).selected(tab.active));
    }
}

fn tab_style() -> TextStyle {
    medium(13.0).max_lines(1)
}

/// Shows the cross on a tab. Returns whether it was clicked.
fn close_button(ui: &mut Ui, tab: &Tab) -> bool {
    let center = vec2(tab.place.max.x - 14.0, tab.place.center().y);
    let place = Rect::from_center_size(center, Vec2::splat(20.0));
    let r = ui.interact(tab.id.with("close"), place, Sense::Click);
    ui.focusable(&r);
    ui.focus_ring(r.id, place, Corners::Capsule);
    let hover = fade(ui.ctx, r.id, r.hovered);
    let s = ui.surface;
    let mut painter = ui.painter();
    painter.fill(place, Corners::Capsule, s.fill().fade(hover));
    painter.icon(center, 11.0, Icon::Close, s.secondary());
    let close = ui.ctx.theme.words.close;
    ui.describe(|| AccessNode::new(r.id, Role::Button, place, format!("{close} {}", tab.name)));
    r.clicked
}

/// Both parts of a rectangle, with a gap between them.
fn halves(r: Rect, stacked: bool, part: f32, gap: f32) -> [Rect; 2] {
    if stacked {
        let y = r.min.y + (r.height() - gap) * part;
        [
            Rect::from_min_max(r.min, vec2(r.max.x, y)),
            Rect::from_min_max(vec2(r.min.x, y + gap), r.max),
        ]
    } else {
        let x = r.min.x + (r.width() - gap) * part;
        [
            Rect::from_min_max(r.min, vec2(x, r.max.y)),
            Rect::from_min_max(vec2(x + gap, r.min.y), r.max),
        ]
    }
}

/// Marks the space that a dragged tab would get, and glides there from another one.
fn draw_target(ui: &mut Ui, id: Id, place: Rect) {
    let mut r: SpringRect = ui.ctx.try_get(id).unwrap_or(SpringRect::new(place.scale(0.9)));
    let motion = ui.ctx.motion(Motion::new(0.24, 0.9));
    if r.step(place, motion, motion, ui.ctx.dt()) {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, r);
    let (accent, r) = (ui.ctx.theme.accent, r.value().shrink(3.0));
    let corners = ui.ctx.theme.corners(12.0, r.size());
    let mut painter = ui.painter();
    painter.fill(r, corners, accent.alpha(0.18));
    painter.stroke(r, corners, 2.0, accent.alpha(0.7));
}

/// Draws the title of a dragged tab beside the pointer.
fn draw_carried(ui: &mut Ui, id: Id, title: &str, pointer: Vec2) {
    let text = ui.layout_text(title, &medium(13.0), None);
    let pill = Rect::from_min_size(pointer + vec2(10.0, 8.0), text.size + vec2(24.0, 14.0));
    let surface = on_glass(&ui.ctx.theme);
    ui.layer(Order::Tooltip, id.with("carried"), pill, surface, |ui| {
        let corners = ui.ctx.theme.corners(Corners::Capsule, pill.size());
        let g = glass(pill, corners, ui.ctx.theme.regular);
        let s = ui.glass(id.with("plate"), g, true);
        ui.painter().text_centered(pill, &text, s.text(), 1.0);
    });
}

/// Shows that a line between panes can be dragged, while the pointer is `near` or it has the focus.
fn draw_grip(ui: &mut Ui, id: Id, line: Rect, stacked: bool, near: bool) {
    if near {
        ui.ctx.set_cursor(if stacked { Cursor::ResizeVertical } else { Cursor::ResizeHorizontal });
    }
    let seen = fade(ui.ctx, id, near || ui.ctx.shows_focus(id));
    let (across, accent) = (line.size(), ui.ctx.theme.accent);
    let size = if stacked { vec2(across.x.min(48.0), 3.0) } else { vec2(3.0, across.y.min(48.0)) };
    let grip = Rect::from_center_size(line.center(), size);
    ui.painter().fill(grip, Corners::Capsule, accent.fade(seen));
}

/// Divides an area in two and lets the user drag the line between them.
fn divide(ui: &mut Ui, id: Id, area: Rect, stacked: bool, part: &mut f32) -> [Rect; 2] {
    let along = |v: Vec2| if stacked { v.y } else { v.x };
    let total = (along(area.size()) - DockArea::GAP).max(1.0);
    // Both halves shrink alike when there is no room for their smallest size.
    let least = (DockArea::LEAST / total).min(0.5);
    let kept = if part.is_finite() { *part } else { 0.5 };
    let fit = |v: f32| v.clamp(least, 1.0 - least);

    let [a, b] = halves(area, stacked, fit(kept), DockArea::GAP);
    let line = if stacked {
        Rect::from_min_max(vec2(area.min.x, a.max.y), vec2(area.max.x, b.min.y))
    } else {
        Rect::from_min_max(vec2(a.max.x, area.min.y), vec2(b.min.x, area.max.y))
    };
    let r = ui.interact(id, line, Sense::Drag);
    ui.focusable(&r);
    let grab = id.with("grab");
    let mut now = fit(kept);
    if let Some(p) = r.pointer.filter(|_| r.held) {
        let at = (along(p) - along(area.min)) / total;
        if r.pressed {
            ui.ctx.set(grab, now - at);
        } else if along(r.delta) != 0.0 {
            now = fit(at + ui.ctx.get::<f32>(grab));
        }
    }
    let step = KEY_STEP / total;
    if r.focused {
        now = fit(now + line_steps(ui, stacked) * step);
    }
    now = fit(Asked::take(ui, id).apply(now.into(), step.into()) as f32);
    // A small window does not change the share that the user chose.
    if now != fit(kept) {
        *part = now;
        ui.ctx.request_repaint();
    }
    draw_grip(ui, id, line, stacked, r.hovered || r.held);
    let name = ui.ctx.theme.words.divider;
    ui.describe(|| {
        let node = AccessNode::new(id, Role::Slider, line, name);
        node.number(now.into(), least.into(), (1.0 - least).into(), step.into())
    });
    halves(area, stacked, now, DockArea::GAP)
}
