//! Canvases and nodes, used by a person.

mod common;
mod person;

use alovira_core::access::AccessRequest;
use alovira_core::input::{Event, Key, Modifiers, Pinch};
use alovira_core::{Id, Rect, Ui, Vec2, rect, vec2};
use alovira_widgets::{Canvas, CanvasView, Link, Node, NodeEditor, NodeEvent, Widgets};
use common::Sim;

const AREA: Rect = rect(100.0, 50.0, 600.0, 500.0);
const MIDDLE: Vec2 = vec2(400.0, 300.0);

#[derive(Default)]
struct Sheet {
    view: CanvasView,
    clicks: u32,
}

fn sheet(view: CanvasView) -> Sim<Sheet> {
    Sim::new(Sheet { view, clicks: 0 }, |ui, s| {
        ui.at(Id::new("page"), AREA, |ui| {
            Canvas::new("Sheet", &mut s.view).show(ui, |sheet| {
                sheet.put("a", rect(-50.0, -20.0, 100.0, 40.0), |ui| {
                    s.clicks += u32::from(ui.button("Press").clicked);
                });
            });
        });
    })
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 0.6
}

impl<S> Sim<S> {
    fn focus(&mut self, name: &str) {
        let id = self.find(name).unwrap_or_else(|| panic!("no {name:?}")).id;
        self.ctx.access_request(id, AccessRequest::Focus);
        self.frame([]);
        self.idle(2);
    }

    /// Where a point of the canvas is in the window.
    fn on(&self, view: CanvasView, p: Vec2) -> Vec2 {
        MIDDLE + (p - view.center) * view.zoom
    }
}

#[test]
fn a_canvas_is_moved_and_zoomed() {
    let mut s = sheet(CanvasView::default());
    let first = s.rect("Press");
    s.click(first.center());
    assert_eq!(s.state.clicks, 1);

    s.drag(vec2(150.0, 500.0), vec2(250.0, 450.0));
    assert!(near(s.state.view.center, vec2(-100.0, 50.0)), "{:?}", s.state.view);
    assert!(near(s.rect("Press").center(), first.center() + vec2(100.0, -50.0)));

    // What lies below the fingers stays there.
    let at = s.rect("Press").center();
    s.frame([Event::Pinch(Pinch { center: at, scale: 2.0, moved: Vec2::ZERO })]);
    s.idle(2);
    assert_eq!(s.state.view.zoom, 2.0);
    let now = s.rect("Press");
    assert!(near(now.center(), at) && (now.width() - 2.0 * first.width()).abs() < 1.0);
    s.click(now.center() + vec2(0.4 * now.width(), 0.0));
    assert_eq!(s.state.clicks, 2, "it works where it is seen");

    // The wheel moves it, and zooms it with Ctrl.
    let before = s.state.view;
    s.frame([Event::Scroll(vec2(0.0, -40.0))]);
    assert!(near(s.state.view.center, before.center + vec2(0.0, 20.0)));
    s.frame([
        Event::Modifiers(Modifiers { ctrl: true, ..Modifiers::default() }),
        Event::Scroll(vec2(0.0, -80.0)),
    ]);
    assert!(s.state.view.zoom < 2.0);
    s.frame([Event::Modifiers(Modifiers::default())]);
    s.rests();
}

#[test]
fn a_pinch_elsewhere_does_nothing() {
    let mut s = sheet(CanvasView::default());
    s.frame([Event::Pinch(Pinch { center: vec2(20.0, 20.0), scale: 2.0, moved: Vec2::ZERO })]);
    s.idle(2);
    assert_eq!(s.state.view, CanvasView::default());
    s.rests();
}

#[test]
fn a_canvas_follows_the_keys() {
    let mut s = sheet(CanvasView::default());
    s.focus("Sheet");
    s.key(Key::Right);
    s.key(Key::Down);
    assert_eq!(s.state.view.center, vec2(40.0, 40.0));
    s.frame([Event::Text("+".into())]);
    assert_eq!(s.state.view.zoom, 1.25);
    s.frame([Event::Text("--".into())]);
    assert_eq!(s.state.view.zoom, 0.8);
    s.frame([Event::Text("0".into())]);
    assert_eq!(s.state.view.zoom, 1.0);
    s.rests();
}

#[test]
fn odd_views_are_mended() {
    for (center, zoom) in
        [(vec2(f32::NAN, 0.0), f32::NAN), (vec2(f32::INFINITY, 0.0), 0.0), (vec2(1e30, 1e30), 1e30)]
    {
        let mut view = CanvasView::at(center);
        view.zoom = zoom;
        let mut s = sheet(view);
        assert!(s.state.view.center.is_finite());
        assert!((0.1..=8.0).contains(&s.state.view.zoom));
        s.rests();
    }
    let mut view = CanvasView::default();
    view.fit(rect(1000.0, 1000.0, 1200.0, 100.0));
    let mut s = sheet(view);
    assert_eq!(s.state.view.center, vec2(1600.0, 1050.0));
    assert!((s.state.view.zoom - 0.45).abs() < 0.001);
    s.state.view.fit(rect(f32::NAN, 0.0, 1.0, 1.0));
    s.idle(1);
    assert_eq!(s.state.view.center, vec2(1600.0, 1050.0));
    s.rests();
}

// ---- Nodes ----

struct Graph {
    view: CanvasView,
    places: [Vec2; 3],
    links: Vec<Link<usize>>,
    selected: Option<usize>,
    events: Vec<NodeEvent<usize>>,
    amount: f32,
}

fn graph(zoom: f32) -> Sim<Graph> {
    let mut view = CanvasView::default();
    view.zoom = zoom;
    let places = [vec2(-280.0, -150.0), vec2(0.0, -150.0), vec2(0.0, 40.0)];
    let state = Graph { view, places, links: vec![], selected: None, events: vec![], amount: 0.5 };
    Sim::new(state, |ui, g| {
        ui.at(Id::new("page"), AREA, |ui| {
            let editor = NodeEditor::new("Graph", &mut g.view);
            let events = editor.links(&g.links).selected(&mut g.selected).show(ui, |nodes| {
                let photo = Node::new(0, "Photo").output("Picture").output("Mask");
                nodes.node(photo, &mut g.places[0], |_| {});
                let blur = Node::new(1, "Blur").input("In").output("Out");
                nodes.node(blur, &mut g.places[1], |ui: &mut Ui| {
                    ui.slider("Radius", &mut g.amount, 0.0..=1.0);
                });
                let save = Node::new(2, "Save").input("In");
                nodes.node(save, &mut g.places[2], |_| {});
            });
            for event in events {
                g.events.push(event);
                match event {
                    NodeEvent::Connect(link) => g.links.push(link),
                    NodeEvent::Disconnect(link) => g.links.retain(|l| *l != link),
                    _ => {}
                }
            }
        });
    })
}

impl Sim<Graph> {
    fn port(&self, name: &str) -> Vec2 {
        self.rect(name).center()
    }

    fn events(&mut self) -> Vec<NodeEvent<usize>> {
        std::mem::take(&mut self.state.events)
    }
}

const FIRST: Link<usize> = Link::new((0, 0), (1, 0));

#[test]
fn links_are_pulled_and_taken_away() {
    for zoom in [0.7, 1.0] {
        let mut s = graph(zoom);
        s.drag(s.port("Photo, Picture"), s.port("Blur, In") + vec2(6.0, 6.0));
        assert_eq!(s.events(), [NodeEvent::Connect(FIRST)], "it snaps");
        // An input takes one link. It can be pulled from there as well.
        s.drag(s.port("Blur, In"), s.port("Save, In"));
        let there = Link::new((0, 0), (2, 0));
        assert_eq!(s.events(), [NodeEvent::Disconnect(FIRST), NodeEvent::Connect(there)]);
        s.drag(s.port("Photo, Mask"), s.port("Save, In"));
        let mask = Link::new((0, 1), (2, 0));
        assert_eq!(s.events(), [NodeEvent::Disconnect(there), NodeEvent::Connect(mask)]);
        // Let go beside everything, it is gone.
        let free = s.on(s.state.view, vec2(-200.0, 150.0));
        s.drag(s.port("Save, In"), free);
        assert_eq!(s.events(), [NodeEvent::Disconnect(mask)]);
        assert!(s.state.links.is_empty());
        // From an input to an output, and nowhere.
        s.drag(s.port("Blur, In"), s.port("Photo, Picture"));
        assert_eq!(s.events(), [NodeEvent::Connect(FIRST)]);
        s.drag(s.port("Blur, Out"), free);
        s.drag(s.port("Blur, Out"), s.port("Blur, In"));
        s.drag(s.port("Blur, In"), s.port("Blur, In") + vec2(2.0, 0.0));
        assert_eq!(s.events(), []);
        s.key(Key::Escape);
        s.rests();
    }
}

#[test]
fn links_are_made_with_clicks_and_keys() {
    let mut s = graph(1.0);
    s.click(s.port("Photo, Picture"));
    s.click(s.port("Blur, In"));
    assert_eq!(s.events(), [NodeEvent::Connect(FIRST)]);
    // Escape and a click beside everything forget it.
    s.click(s.port("Blur, Out"));
    s.key(Key::Escape);
    s.click(s.port("Save, In"));
    s.click(s.on(s.state.view, vec2(-200.0, 150.0)));
    s.click(s.port("Blur, Out"));
    s.click(s.port("Save, In"));
    let second = Link::new((1, 0), (2, 0));
    assert_eq!(s.events(), [NodeEvent::Connect(second)]);

    let mut s = graph(1.0);
    s.key(Key::Tab);
    s.focus("Photo, Mask");
    s.key(Key::Enter);
    s.focus("Save, In");
    s.key(Key::Enter);
    assert_eq!(s.events(), [NodeEvent::Connect(Link::new((0, 1), (2, 0)))]);
    s.rests();
}

#[test]
fn nodes_are_moved_chosen_and_removed() {
    let mut s = graph(0.5);
    let title = s.rect("Photo").min + vec2(30.0, 8.0);
    s.drag(title, title + vec2(20.0, 30.0));
    assert!(near(s.state.places[0], vec2(-240.0, -90.0)), "{:?}", s.state.places);
    assert_eq!(s.state.selected, Some(0));
    assert_eq!(s.state.view.center, Vec2::ZERO, "the canvas stays");
    s.key(Key::Left);
    assert!(
        near(s.state.places[0], vec2(-250.0, -90.0)),
        "{:?} {:?}",
        s.state.places,
        s.state.view
    );
    s.key(Key::Delete);
    assert_eq!(s.events(), [NodeEvent::Remove(0)]);
    // Pulling the canvas keeps the choice, a click beside everything takes it away.
    s.drag(vec2(150.0, 500.0), vec2(200.0, 500.0));
    assert_eq!(s.state.selected, Some(0));
    s.click(vec2(150.0, 500.0));
    assert_eq!(s.state.selected, None);
    // What is in a node works.
    let r = s.rect("Radius");
    s.click(vec2(r.max.x - 2.0, r.center().y));
    assert!(s.state.amount > 0.9);
    s.rests();
}

#[test]
fn links_to_nothing_are_not_drawn() {
    let mut s = graph(1.0);
    s.state.links = vec![Link::new((9, 0), (1, 0)), Link::new((0, 7), (2, 3))];
    s.state.places[0] = vec2(f32::NAN, 0.0);
    s.idle(3);
    assert_eq!(s.state.places[0], Vec2::ZERO);
    s.rests();
}

#[test]
fn a_grid_without_any_distance_is_drawn() {
    let mut view = CanvasView::default();
    view.zoom = 0.25;
    let mut s = Sim::new(view, |ui, view| {
        Canvas::new("Sheet", view).grid(1e-45).show(ui, |_| {});
    });
    s.idle(1);
}
