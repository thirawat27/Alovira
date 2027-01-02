//! Nodes on a canvas, with links between them.

use std::collections::HashMap;
use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::{Input, Key};
use alovira_core::{
    Color, Corners, Id, Outline, Part, Rect, Response, Sense, Ui, Vec2, rect, vec2,
};

use super::{Canvas, CanvasView, Sheet};
use crate::field::left_its_place;
use crate::numbers::steps;
use crate::util::{
    Text, entered, fade, glass, is_unseen, medium, note_size, offer_hand, one_line, semibold,
};

const TITLE: f32 = 34.0;
/// Height of the row of a port.
const PORT: f32 = 24.0;
/// How near a port has to be for a link to snap to it, in points of the window.
const REACH: f32 = 20.0;

/// A link from an output of one node to an input of another one. The numbers count the ports of each
/// from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub struct Link<K> {
    pub from: (K, usize),
    pub to: (K, usize),
}

impl<K> Link<K> {
    /// From an output to an input.
    pub const fn new(from: (K, usize), to: (K, usize)) -> Self {
        Self { from, to }
    }
}

/// What the user wants to change in a [`NodeEditor`]. The program does it, or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NodeEvent<K> {
    /// Adds a link.
    Connect(Link<K>),
    /// Takes a link away.
    Disconnect(Link<K>),
    /// Takes a node away, whose links should go as well.
    Remove(K),
}

/// A box with inputs on its left and outputs on its right.
#[derive(Clone, Debug)]
#[must_use = "it only appears in `Nodes::node`"]
pub struct Node<'a, K> {
    key: K,
    title: Text<'a>,
    inputs: Vec<Text<'a>>,
    outputs: Vec<Text<'a>>,
    width: f32,
    tint: Option<Color>,
}

impl<'a, K> Node<'a, K> {
    /// A node without ports yet. The key tells it from the others.
    pub fn new(key: K, title: impl Into<Text<'a>>) -> Self {
        let (inputs, outputs) = (Vec::new(), Vec::new());
        Self { key, title: title.into(), inputs, outputs, width: 180.0, tint: None }
    }

    /// Adds an input.
    pub fn input(mut self, name: impl Into<Text<'a>>) -> Self {
        self.inputs.push(name.into());
        self
    }

    /// Adds an output.
    pub fn output(mut self, name: impl Into<Text<'a>>) -> Self {
        self.outputs.push(name.into());
        self
    }

    /// Width in points of the canvas.
    pub fn width(mut self, width: f32) -> Self {
        self.width = if width.is_finite() { width.clamp(80.0, 2000.0) } else { 180.0 };
        self
    }

    /// Color of its title and its outputs.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

/// Nodes that the user moves and links, for example to put together an effect or a flow of work.
///
/// The program keeps the nodes, their places and the links. What the user wants to change comes back
/// as events:
///
/// ```
/// use alovira_core::{Ui, Vec2};
/// use alovira_widgets::{CanvasView, Link, Node, NodeEditor, NodeEvent, Widgets};
///
/// struct Mix {
///     view: CanvasView,
///     places: [Vec2; 2],
///     links: Vec<Link<usize>>,
///     blur: f32,
/// }
///
/// fn mix(ui: &mut Ui, mix: &mut Mix) {
///     let editor = NodeEditor::new("Mix", &mut mix.view).links(&mix.links).height(360.0);
///     let events = editor.show(ui, |nodes| {
///         let photo = Node::new(0, "Photo").output("Picture");
///         nodes.node(photo, &mut mix.places[0], |_| {});
///         let blur = Node::new(1, "Blur").input("Picture").output("Picture");
///         nodes.node(blur, &mut mix.places[1], |ui| {
///             ui.slider("Radius", &mut mix.blur, 0.0..=40.0);
///         });
///     });
///     for event in events {
///         match event {
///             NodeEvent::Connect(link) => mix.links.push(link),
///             NodeEvent::Disconnect(link) => mix.links.retain(|l| *l != link),
///             _ => {}
///         }
///     }
/// }
/// ```
///
/// A link is pulled from one port to another, or made by clicking both, also with the Enter key. It is
/// taken away by pulling it off its input. An input takes one link, so that a new one replaces it.
#[must_use = "it only appears with `show`"]
pub struct NodeEditor<'a, K> {
    canvas: Canvas<'a>,
    links: &'a [Link<K>],
    selected: Option<&'a mut Option<K>>,
}

/// A port: its node, whether it is an output, and its number.
type Port<K> = (K, bool, usize);

/// A link on its way.
#[derive(Clone, Copy, Debug)]
struct Pulled<K> {
    from: Port<K>,
    /// The link that it was before.
    was: Option<Link<K>>,
    /// It was started with a click, and goes on without the button.
    clicked: bool,
}

#[derive(Clone, Debug)]
struct State<K> {
    ports: HashMap<Port<K>, Vec2>,
    pulled: Option<Pulled<K>>,
}

impl<'a, K: Copy + Eq + Hash + 'static> NodeEditor<'a, K> {
    /// An editor that fills the room it has. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, view: &'a mut CanvasView) -> Self {
        Self { canvas: Canvas::new(name, view), links: &[], selected: None }
    }

    /// The links that there are.
    pub fn links(mut self, links: &'a [Link<K>]) -> Self {
        self.links = links;
        self
    }

    /// Lets the user choose a node, and take it away with the Delete key.
    pub fn selected(mut self, selected: &'a mut Option<K>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.canvas = self.canvas.height(height);
        self
    }

    /// Shows buttons in a corner that zoom, and one that shows all of a part of the canvas.
    pub fn buttons(mut self, all: Rect) -> Self {
        self.canvas = self.canvas.buttons(all);
        self
    }

    /// Shows the nodes that `content` adds, and returns what the user wants to change.
    pub fn show(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut Nodes<'_, '_, '_, K>),
    ) -> Vec<NodeEvent<K>> {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui, content));
        }
        let Self { canvas, links, selected } = self;
        canvas.show(ui, |sheet| {
            let id = sheet.ui.id().with("nodes");
            let state = sheet.ui.ctx.try_get::<State<K>>(id);
            let before = state.unwrap_or(State { ports: HashMap::new(), pulled: None });
            let chosen = selected.as_deref().copied().flatten();
            for link in links {
                let own = [link.from.0, link.to.0].iter().any(|k| Some(*k) == chosen);
                let pulled = before.pulled.is_some_and(|p| p.was == Some(*link));
                if !pulled {
                    draw_link(sheet, &before.ports, link, own);
                }
            }
            let (ports, pulled) = (HashMap::with_capacity(before.ports.len()), before.pulled);
            let mut ends = HashMap::with_capacity(2 * links.len());
            for link in links {
                ends.entry((link.from.0, true, link.from.1)).or_insert(*link);
                ends.entry((link.to.0, false, link.to.1)).or_insert(*link);
            }
            let mut nodes =
                Nodes { sheet, id, ends, selected: chosen, ports, pulled, events: Vec::new() };
            content(&mut nodes);
            nodes.finish_pull();
            let Nodes { sheet, ports, pulled, events, selected: now, .. } = nodes;
            let off = &sheet.background;
            let input = &sheet.ui.ctx.input;
            // How far in points of the window, where the hand is.
            let way = input.pointer.map_or(0.0, |p| p.distance(input.press_origin)) * sheet.zoom;
            let moved = way > Input::DOUBLE_CLICK_DISTANCE;
            let now = if off.clicked && !moved { None } else { now };
            if let Some(selected) = selected
                && *selected != now
            {
                *selected = now;
                sheet.ui.ctx.request_repaint();
            }
            // The links were drawn first, where the ports were.
            if ports != before.ports {
                sheet.ui.ctx.request_relayout();
            }
            sheet.ui.ctx.set(id, State { ports, pulled });
            events
        })
    }
}

/// Takes the nodes of a [`NodeEditor`].
#[non_exhaustive]
pub struct Nodes<'n, 's, 'c, K> {
    /// The canvas, for what else belongs on it.
    pub sheet: &'n mut Sheet<'s, 'c>,
    id: Id,
    /// The link at each port, the first one if there are more.
    ends: HashMap<Port<K>, Link<K>>,
    selected: Option<K>,
    ports: HashMap<Port<K>, Vec2>,
    pulled: Option<Pulled<K>>,
    events: Vec<NodeEvent<K>>,
}

impl<K: Copy + Eq + Hash + 'static> Nodes<'_, '_, '_, K> {
    /// Shows a node with its upper left corner at a point of the canvas, which changes when it is
    /// moved. `content` stands below its ports. Later nodes cover earlier ones.
    pub fn node<R>(
        &mut self,
        node: Node<'_, K>,
        at: &mut Vec2,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        const PADDING: f32 = 12.0;
        if !at.is_finite() {
            *at = Vec2::ZERO;
        }
        let id = self.id.with(node.key);
        let rows = node.inputs.len().max(node.outputs.len());
        let head = TITLE + if rows > 0 { PORT * rows as f32 + 10.0 } else { 0.0 };
        let kept: Vec2 = self.sheet.ui.ctx.get(id);
        let size = vec2(node.width, head + kept.y + if kept.y > 0.0 { PADDING } else { 6.0 });
        let r = self.move_node(id, Rect::from_min_size(self.sheet.place(*at), size), at, node.key);
        let place = Rect::from_min_size(self.sheet.place(*at), size);
        let title = node.title.to_string();
        self.draw_body(&r, place, &node);
        for (output, names) in [(false, &node.inputs), (true, &node.outputs)] {
            for (i, name) in names.iter().enumerate() {
                let y = TITLE + 5.0 + PORT * (i as f32 + 0.5);
                let point = *at + vec2(if output { node.width } else { 0.0 }, y);
                let port = (node.key, output, i);
                self.ports.insert(port, point);
                self.show_port(id, port, point, (&title, name), &node);
            }
        }
        let ui = &mut *self.sheet.ui;
        let inner = Rect::from_min_max(
            place.min + vec2(PADDING, head),
            vec2(place.max.x - PADDING, place.min.y + head + kept.y),
        );
        let placed = ui.at(id.with("content"), inner, content);
        note_size(ui, id, kept, vec2(0.0, placed.rect.height()));
        placed.inner
    }

    /// Lets the pointer and the arrow keys move a node, and choose it.
    fn move_node(&mut self, id: Id, place: Rect, at: &mut Vec2, key: K) -> Response {
        const STEP: f32 = 10.0;
        let ui = &mut *self.sheet.ui;
        let r = ui.interact(id, place, Sense::Drag);
        ui.focusable(&r);
        let before = *at;
        if r.held {
            *at += r.delta;
        }
        if r.pressed {
            // Its keys work from now on, without the ring.
            ui.ctx.set_focus(Some(id));
            self.selected = Some(key);
        }
        if r.focused {
            let x = steps(ui, [Key::Right, Key::Left]) as f32;
            let y = steps(ui, [Key::Down, Key::Up]) as f32;
            *at += vec2(x, y) * STEP;
            if [Key::Delete, Key::Backspace].iter().any(|k| ui.ctx.input.take_key(*k)) {
                self.events.push(NodeEvent::Remove(key));
            }
            if entered(ui, &r) {
                self.selected = Some(key);
            }
        }
        if *at != before {
            ui.ctx.request_repaint();
        }
        r
    }

    fn draw_body(&mut self, r: &Response, place: Rect, node: &Node<'_, K>) {
        let chosen = self.selected == Some(node.key);
        let ui = &mut *self.sheet.ui;
        ui.describe(|| AccessNode::new(r.id, Role::Button, place, &*node.title).selected(chosen));
        if is_unseen(ui, r) {
            return;
        }
        let theme = &ui.ctx.theme;
        let corners = theme.corners_of(Part::Card, 12.0, place.size());
        let material = theme.material_of(Part::Card);
        let accent = theme.accent;
        let on = fade(ui.ctx, r.id.with("chosen"), chosen);
        let (s, dark) = (ui.surface, ui.surface.darkness > 0.5);
        if material.finish.is_glass() {
            let paper = if dark { Color::gray(0.17) } else { Color::WHITE };
            let mut painter = ui.painter();
            let shade = Color::BLACK.alpha(if dark { 0.4 } else { 0.16 });
            painter.shadow(place.translate(vec2(0.0, 3.0)), corners, 10.0, shade);
            painter.fill(place, corners, paper);
            painter.stroke(place, corners, 1.0, s.separator());
        } else {
            let mut g = glass(place, corners, material);
            g.darkness = s.darkness;
            ui.painter().glass(g);
        }
        let tint = node.tint.unwrap_or(s.secondary().alpha(1.0));
        let head = rect(place.min.x, place.min.y, place.width(), TITLE - 2.0);
        let mut painter = ui.painter().inside(Outline::new(place, corners));
        painter.fill(head, 0.0, tint.alpha(0.16));
        let title = one_line(ui, &node.title, &semibold(13.0), place.width() - 24.0);
        let origin = vec2(place.min.x + 12.0, head.center().y - 0.5 * title.size.y);
        ui.painter().text(origin, &title, s.text());
        ui.painter().stroke(place.expand(1.5), corners, 2.0, accent.fade(on));
        ui.focus_ring(r.id, place, corners);
    }

    fn show_port(
        &mut self,
        id: Id,
        port: Port<K>,
        point: Vec2,
        (title, name): (&str, &str),
        node: &Node<'_, K>,
    ) {
        let output = port.1;
        let center = self.sheet.place(point);
        let id = id.with((output, port.2));
        let linked = self.link_at(port).is_some();
        let ui = &mut *self.sheet.ui;
        let reach = Rect::from_center_size(center, Vec2::splat(PORT));
        let r = ui.interact(id, reach, Sense::Drag);
        ui.focusable(&r);
        ui.describe(|| AccessNode::new(id, Role::Button, reach, format!("{title}, {name}")));
        if is_unseen(ui, &r) {
            self.pull(&r, port);
            return;
        }
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered || r.held);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let tint = if output { node.tint.unwrap_or(accent) } else { accent };
        let dot = Rect::from_center_size(center, Vec2::splat(11.0 + 3.0 * hover));
        let paper = if s.darkness > 0.5 { Color::gray(0.17) } else { Color::WHITE };
        let mut painter = ui.painter();
        painter.fill(dot, Corners::Capsule, if linked || output { tint } else { paper });
        painter.stroke(dot, Corners::Capsule, 2.0, if linked || output { paper } else { tint });
        // A name without another one across from it may use the whole width.
        let across = if output { &node.inputs } else { &node.outputs };
        let taken = across.get(port.2).map_or(0.0, |other| {
            let other = ui.layout_text(other, &medium(12.0), None).size.x;
            other.min(0.5 * node.width - 16.0)
        });
        let label = one_line(ui, name, &medium(12.0), node.width - 32.0 - taken);
        let x = if output { center.x - 12.0 - label.size.x } else { center.x + 12.0 };
        ui.painter().text(vec2(x, center.y - 0.5 * label.size.y), &label, s.secondary());
        ui.focus_ring(id, dot.expand(2.0), Corners::Capsule);
        self.pull(&r, port);
    }

    /// The link that ends at an input, or the first one that starts at an output.
    fn link_at(&self, port: Port<K>) -> Option<Link<K>> {
        self.ends.get(&port).copied()
    }

    /// Starts and ends links at a port.
    fn pull(&mut self, r: &Response, port: Port<K>) {
        let was = self.link_at(port).filter(|_| !port.1);
        let ui = &mut *self.sheet.ui;
        let left = r.pointer.is_some_and(|p| left_its_place(&ui.ctx.input, p));
        let clicked = entered(ui, r) || r.clicked && !left;
        if let Some(pulled) = self.pulled.filter(|p| p.clicked && clicked) {
            self.pulled = None;
            self.connect(pulled, port);
            return;
        }
        // A link that is pulled off its input goes on from where it starts.
        let start = |was: Option<Link<K>>, clicked| Pulled {
            from: was.map_or(port, |l| (l.from.0, true, l.from.1)),
            was,
            clicked,
        };
        if r.held && left && self.pulled.is_none() {
            self.pulled = Some(start(was, false));
        } else if clicked && self.pulled.is_none() {
            self.pulled = Some(start(None, true));
        }
    }

    /// Draws the link on its way, and ends it where the user lets go.
    fn finish_pull(&mut self) {
        let Some(pulled) = self.pulled else { return };
        let ui = &mut *self.sheet.ui;
        let input = &ui.ctx.input;
        let (released, pressed, canceled) = (input.released, input.pressed, input.canceled);
        let pointer = input.pointer;
        let Some(from) = self.ports.get(&pulled.from).copied() else {
            self.pulled = None;
            return;
        };
        if ui.ctx.take_escape() || canceled {
            self.pulled = None;
            return;
        }
        let end = pointer.map(|p| self.sheet.point(p));
        let near = end.and_then(|p| self.port_near(p, pulled.from));
        let shown = near.and_then(|port| self.ports.get(&port).copied()).or(end);
        if let Some(to) = shown {
            let accent = self.sheet.ui.ctx.theme.accent;
            let (a, b) = if pulled.from.1 { (from, to) } else { (to, from) };
            draw_curve(self.sheet, a, b, accent);
        }
        if !pulled.clicked && released {
            self.pulled = None;
            match near {
                Some(port) => self.connect(pulled, port),
                None => self.events.extend(pulled.was.map(NodeEvent::Disconnect)),
            }
            self.sheet.ui.ctx.request_repaint();
        } else if pulled.clicked && pressed && near.is_none() {
            // The click on a port comes when the button goes up.
            self.pulled = None;
        }
    }

    /// The port that a link from another one could end at.
    fn port_near(&self, p: Vec2, from: Port<K>) -> Option<Port<K>> {
        let fits = |port: &Port<K>| port.1 != from.1 && port.0 != from.0;
        let all = self.ports.iter().filter(|(port, _)| fits(port));
        let near = all.map(|(port, at)| (*port, at.distance(p) * self.sheet.zoom));
        let best = near.filter(|n| n.1 < REACH).min_by(|a, b| a.1.total_cmp(&b.1));
        best.map(|n| n.0)
    }

    fn connect(&mut self, pulled: Pulled<K>, to: Port<K>) {
        let from = pulled.from;
        if from.1 == to.1 || from.0 == to.0 {
            return;
        }
        let (output, input) = if from.1 { (from, to) } else { (to, from) };
        let link = Link::new((output.0, output.2), (input.0, input.2));
        if pulled.was == Some(link) || self.link_at(input) == Some(link) {
            return;
        }
        let there = self.link_at(input);
        let gone = pulled.was.filter(|l| Some(*l) != there);
        self.events.extend(gone.into_iter().chain(there).map(NodeEvent::Disconnect));
        self.events.push(NodeEvent::Connect(link));
        self.sheet.ui.ctx.request_repaint();
    }
}

fn draw_link<K: Copy + Eq + Hash>(
    sheet: &mut Sheet<'_, '_>,
    ports: &HashMap<Port<K>, Vec2>,
    link: &Link<K>,
    strong: bool,
) {
    let from = ports.get(&(link.from.0, true, link.from.1));
    let to = ports.get(&(link.to.0, false, link.to.1));
    let (Some(from), Some(to)) = (from, to) else { return };
    let (s, theme) = (sheet.ui.surface, &sheet.ui.ctx.theme);
    // Pieces of a clear line would be seen where they meet.
    let quiet = theme.page_color().lerp(s.text().alpha(1.0), 0.5);
    let color = if strong { theme.accent } else { quiet };
    draw_curve(sheet, *from, *to, color);
}

/// A curve that leaves to the right and comes in from the left.
fn draw_curve(sheet: &mut Sheet<'_, '_>, from: Vec2, to: Vec2, color: Color) {
    let bend = (0.5 * (to.x - from.x).abs()).clamp(28.0, 160.0);
    let bend = if to.x < from.x { bend + 30.0 } else { bend };
    let (a, b) = (from + vec2(bend, 0.0), to - vec2(bend, 0.0));
    let around = Rect::from_min_max(
        from.min(to).min(a).min(b),
        from.max(to).max(a).max(b) + Vec2::splat(1.0),
    );
    if !sheet.seen().intersects(around.expand(4.0)) {
        return;
    }
    let pieces = (from.distance(to) * sheet.zoom() / 14.0).clamp(12.0, 60.0) as usize;
    let at = |i: usize| {
        let t = i as f32 / pieces as f32;
        let u = 1.0 - t;
        from * (u * u * u) + a * (3.0 * u * u * t) + b * (3.0 * u * t * t) + to * (t * t * t)
    };
    let points: Vec<Vec2> = (0..=pieces).map(|i| sheet.place(at(i))).collect();
    let mut painter = sheet.ui.painter();
    for ends in points.windows(2) {
        painter.line(ends[0], ends[1], 2.5, color);
    }
}
