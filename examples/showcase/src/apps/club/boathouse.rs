//! The shed where the boats of the club are mended and lent.

use alovira::prelude::*;

use super::halves;

/// What can be taken along.
const GEAR: [&str; 9] = [
    "Paddle",
    "Vest",
    "Spare paddle",
    "Dry bag",
    "Rope",
    "Whistle",
    "Head lamp",
    "Thermos",
    "First aid",
];

/// Reads the sensor at the pier.
const SCRIPT: &str = "level = pier.read(\"depth\")
if level < 1.2:
    board.write(\"Too shallow today\")
else:
    board.write(f\"{level:.1f} m, all clear\")
";

/// The words of [`SCRIPT`] that have a color.
const KEYWORDS: [&str; 2] = ["if ", "else"];

/// How loud the last message was, for this many parts of it.
const VOICE: usize = 240;
const VOICE_SECONDS: f32 = 24.0;

/// The dials of the drying room.
const DIALS: [(&str, &str, Color); 3] =
    [("Heat", "°", Color::ORANGE), ("Fan", "%", Color::TEAL), ("Light", "%", Color::YELLOW)];

/// The shed.
pub struct Boathouse {
    repaired: f32,
    dials: [f32; DIALS.len()],
    voice: Vec<f32>,
    heard: f32,
    packed: Vec<usize>,
    signature: Vec<Vec<Vec2>>,
    colors: Vec<Span>,
}

impl Default for Boathouse {
    fn default() -> Self {
        Self {
            repaired: 0.5,
            dials: [38.0, 60.0, 25.0],
            voice: (0..VOICE).map(loudness).collect(),
            heard: 0.35,
            packed: vec![0, 1, 3],
            signature: vec![written()],
            colors: colors(SCRIPT),
        }
    }
}

/// How loud somebody talks who stops between words.
fn loudness(i: usize) -> f32 {
    let t = i as f32;
    let words = (0.11 * t).sin().abs() * (0.031 * t).cos().abs();
    0.08 + 0.9 * words * (0.6 + 0.4 * (2.3 * t).sin())
}

/// Something that looks like a name.
fn written() -> Vec<Vec2> {
    let point = |i: usize| {
        let t = i as f32 * 0.16;
        let fades = 1.0 - 0.7 * (i as f32 / 150.0);
        vec2(46.0 + 8.0 * t + 9.0 * (1.9 * t).cos(), 78.0 - 26.0 * fades * (1.9 * t).sin())
    };
    (0..150).map(point).collect()
}

/// Colors the texts and some words of a script.
fn colors(script: &str) -> Vec<Span> {
    let quotes: Vec<usize> = script.match_indices('"').map(|q| q.0).collect();
    let texts =
        quotes.as_chunks().0.iter().map(|[a, b]| Span::new(*a..b + 1, Mark::color(Color::TEAL)));
    let words = KEYWORDS.iter().flat_map(|word| {
        let found = script.match_indices(word);
        found.map(|(at, w)| Span::new(at..at + w.len(), Mark::color(Color::PURPLE).and(Mark::BOLD)))
    });
    texts.chain(words).collect()
}

/// A boat on the water, worn or as good as new.
fn boat(ui: &mut Ui, new: bool) {
    let area = ui.area();
    let (sky, water, hull) = if new {
        (Color::hex(0xBFE4EA), Color::hex(0x2F8C9B), Color::hex(0xE2503C))
    } else {
        (Color::hex(0xD9D8D2), Color::hex(0x7E8C8D), Color::hex(0xA89C94))
    };
    let (w, line) = (area.width(), area.min.y + 0.62 * area.height());
    let length = (0.62 * w).min(360.0);
    let body = Rect::from_center_size(vec2(area.center().x, line - 6.0), vec2(length, 46.0));
    let mut painter = ui.painter();
    painter.fill(area, 0.0, sky);
    painter.fill(Rect::from_min_max(vec2(area.min.x, line), area.max), 0.0, water);
    painter.fill(body, Corners::Capsule, hull);
    let deck = Rect::from_center_size(body.center() - vec2(0.0, 11.0), vec2(0.8 * length, 11.0));
    painter.fill(deck, Corners::Capsule, hull.lerp(Color::WHITE, if new { 0.75 } else { 0.25 }));
    let seat = Rect::from_center_size(deck.center(), vec2(54.0, 13.0));
    painter.fill(seat, Corners::Capsule, hull.lerp(Color::BLACK, 0.55));
    if !new {
        for (x, y, size) in [(-0.3, 6.0, 26.0), (-0.12, 11.0, 17.0), (0.27, 4.0, 22.0)] {
            let patch = body.center() + vec2(x * length, y);
            let place = Rect::from_center_size(patch, vec2(size, 0.55 * size));
            painter.fill(place, 5.0, hull.lerp(Color::BLACK, 0.22));
        }
    }
    // The water reaches above the lower edge of the boat.
    let waves = Rect::from_min_max(vec2(area.min.x, line + 8.0), area.max);
    painter.fill(waves, 0.0, water);
}

impl Boathouse {
    /// Shows the shed.
    pub fn ui(&mut self, ui: &mut Ui) {
        halves(ui, |ui, i| if i == 0 { self.repairs(ui) } else { self.lending(ui) });
    }

    fn repairs(&mut self, ui: &mut Ui) {
        ui.strong("Boat 7, before and after the winter");
        Compare::new("Boat 7, before and after the winter", &mut self.repaired)
            .height(200.0)
            .show(ui, |ui, pane| boat(ui, pane == Pane::Second));
        ui.strong("Drying room");
        ui.grid(DIALS.len(), 12.0, |ui, i| {
            let (name, unit, color) = DIALS[i];
            ui.align = Align::Center;
            ui.spacing = 4.0;
            ui.add(Knob::new(name, &mut self.dials[i], 0.0..=100.0).step(1.0).tint(color));
            ui.label(name);
            ui.caption(format!("{:.0}{unit}", self.dials[i]));
        });
        ui.strong("Fourteen boats");
        let boats = Breakdown::new("Fourteen boats").part("On the water", 6.0);
        let boats = boats.part("Ready", 5.0).part("In repair", 2.0).part("Lost", 1.0);
        ui.add(boats.ring(150.0).middle("14"));
    }

    fn lending(&mut self, ui: &mut Ui) {
        ui.strong("What comes along");
        let gear = TransferList::new(&GEAR, &mut self.packed).titles("In the shed", "In the boat");
        gear.height(196.0).show(ui);
        ui.strong("A word from the north pier");
        let voice = Waveform::new("A word from the north pier", &self.voice, &mut self.heard);
        ui.add(voice.seconds(VOICE_SECONDS));
        ui.strong("What the board says");
        ui.add(CodeBlock::new(SCRIPT).title("board.py").numbers().spans(&self.colors).mark(2..=3));
        ui.strong("Who takes the boat");
        let pad = SignaturePad::new("Who takes the boat", &mut self.signature);
        ui.add(pad.hint("Sign with the pointer or a finger").height(130.0));
    }
}
