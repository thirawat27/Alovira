//! What happens to the water on its way, as nodes that are linked.

use alovira::prelude::*;

/// What a node does, by its number.
const LAKE: usize = 0;
const PUMP: usize = 1;
const FILTER: usize = 2;
const TANK: usize = 3;
const TOWN: usize = 4;
const FIELDS: usize = 5;

/// The nodes and their links.
pub struct Flow {
    view: CanvasView,
    places: [Vec2; 6],
    here: [bool; 6],
    links: Vec<Link<usize>>,
    selected: Option<usize>,
    level: f32,
    power: f32,
    layer: usize,
    spare: bool,
}

impl Default for Flow {
    fn default() -> Self {
        let mut view = CanvasView::default();
        view.fit(rect(-20.0, -20.0, 860.0, 460.0));
        Self {
            view,
            places: [
                vec2(0.0, 110.0),
                vec2(210.0, 30.0),
                vec2(420.0, 130.0),
                vec2(210.0, 250.0),
                vec2(640.0, 40.0),
                vec2(640.0, 270.0),
            ],
            here: [true; 6],
            links: [
                ((LAKE, 0), (PUMP, 0)),
                ((LAKE, 0), (TANK, 0)),
                ((PUMP, 0), (FILTER, 0)),
                ((FILTER, 0), (TOWN, 0)),
                ((TANK, 0), (FIELDS, 0)),
            ]
            .map(|(from, to)| Link::new(from, to))
            .to_vec(),
            selected: Some(FILTER),
            level: 0.72,
            power: 0.6,
            layer: 1,
            spare: true,
        }
    }
}

impl Flow {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Flow");
        ui.secondary(
            "Pull from a dot to another one to lay a pipe. Delete takes away what is chosen.",
        );
        let blue = Color::hex(0x1E88B8);
        let green = Color::hex(0x4E8B3A);
        let height = ui.available_height();
        let editor = NodeEditor::new("Flow", &mut self.view).links(&self.links);
        let editor = editor.selected(&mut self.selected).height(height);
        let (places, here) = (&mut self.places, self.here);
        let events = editor.buttons(rect(-20.0, -20.0, 860.0, 460.0)).show(ui, |nodes| {
            let mut show = |node: Node<'_, usize>, i: usize, inside: &mut dyn FnMut(&mut Ui)| {
                if here[i] {
                    nodes.node(node.width(170.0), &mut places[i], |ui| inside(ui));
                }
            };
            show(Node::new(LAKE, "Lake").output("Water").tint(blue), LAKE, &mut |ui| {
                ui.add(Progress::new("Level", self.level));
            });
            let pump = Node::new(PUMP, "Pump house").input("Water").output("Pressure");
            show(pump, PUMP, &mut |ui| {
                ui.slider("Power", &mut self.power, 0.0..=1.0);
            });
            let filter = Node::new(FILTER, "Filter").input("In").output("Clean").output("Mud");
            show(filter, FILTER, &mut |ui| {
                ui.segmented(&mut self.layer, &["Sand", "Coal"]);
            });
            show(Node::new(TANK, "Tank").input("In").output("Out"), TANK, &mut |ui| {
                ui.toggle("Spare", &mut self.spare);
            });
            show(Node::new(TOWN, "Town").input("Water").tint(blue), TOWN, &mut |ui| {
                ui.secondary("4,180 homes");
            });
            show(Node::new(FIELDS, "Fields").input("Water").tint(green), FIELDS, &mut |ui| {
                ui.secondary("From dusk to dawn");
            });
        });
        for event in events {
            match event {
                NodeEvent::Connect(link) => self.links.push(link),
                NodeEvent::Disconnect(link) => self.links.retain(|l| *l != link),
                NodeEvent::Remove(key) => {
                    self.here[key] = false;
                    self.links.retain(|l| l.from.0 != key && l.to.0 != key);
                }
                _ => {}
            }
        }
    }
}
