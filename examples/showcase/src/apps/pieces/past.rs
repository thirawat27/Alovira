//! A picture made of tiles, and the way back through all that it was.

use alovira::prelude::*;
use alovira::{AccessNode, Role};

use super::plate::{Lies, PEACH, Plates, SKY, plate};

const COLUMNS: usize = 9;
const ROWS: usize = 7;

/// A plant in a pot, which paints itself first.
const PLANT: [&str; ROWS] =
    ["....g....", ".g..g..g.", ".gg.g.gg.", "..ggggg..", "....g....", "..ppppp..", "...ppp..."];

const COLORS: [Color; 4] =
    [Color::hex(0x1FA971), Color::hex(0xE07A45), Color::hex(0xF2B632), Color::hex(0x4C7DF0)];

/// The color of each tile, where 0 is none.
#[derive(Clone, Default, PartialEq)]
struct Tiles([[u8; COLUMNS]; ROWS]);

#[derive(Default)]
pub struct Past {
    tiles: Tiles,
    rewind: Rewind<Tiles>,
    /// How many tiles of the plant are painted.
    painted: usize,
}

/// The tiles of the plant from the pot up, each with its color.
fn plant() -> impl Iterator<Item = (usize, u8)> {
    let rows = PLANT.iter().enumerate().rev();
    rows.flat_map(|(row, line)| {
        line.bytes().enumerate().filter_map(move |(column, b)| match b {
            b'g' => Some((row * COLUMNS + column, 1)),
            b'p' => Some((row * COLUMNS + column, 2)),
            _ => None,
        })
    })
}

impl Past {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words = ("Tiles", "Click a tile to change its color. Every change is kept.");
        plate(ui, places[0], (SKY, Lies::Sheet), words, |ui| {
            if let Some((tile, color)) = plant().nth(self.painted)
                && !self.rewind.is_open()
            {
                self.tiles.0[tile / COLUMNS][tile % COLUMNS] = color;
                self.painted += 1;
                ui.ctx.request_repaint();
            }
            self.rewind.show(ui, &mut self.tiles, picture);
        });
        let words = ("Rewind", "Step through every state of a program, and go on from any.");
        plate(ui, places[1], (PEACH, Lies::Low(150.0)), words, |ui| {
            let open = self.rewind.is_open();
            ui.strong(format!("{} states", self.rewind.len()));
            ui.secondary("The arrow keys go from one to the next.");
            ui.space(8.0);
            let label = if open { "Back to now" } else { "Look back" };
            if ui.add(Button::new(label).id("look back").prominent()).clicked {
                self.rewind.set_open(!open);
            }
        });
    }
}

fn picture(ui: &mut Ui, tiles: &mut Tiles) {
    const GAP: f32 = 6.0;
    let all = ui.allocate(ui.available().size());
    let (columns, rows) = (COLUMNS as f32, ROWS as f32);
    let side = ((all.width() + GAP) / columns).min((all.height() + GAP) / rows) - GAP;
    let size = vec2(columns, rows) * (side + GAP) - vec2(GAP, GAP);
    let first = Rect::from_center_size(all.center(), size).min;
    for (i, tile) in tiles.0.iter_mut().flatten().enumerate() {
        let (row, column) = (i / COLUMNS, i % COLUMNS);
        let at = first + vec2(column as f32, row as f32) * (side + GAP);
        let place = Rect::from_min_size(at, vec2(side, side));
        let id = ui.id().with(("tile", i));
        let r = ui.interact(id, place, Sense::Click);
        if r.clicked {
            *tile = (*tile + 1) % (COLORS.len() as u8 + 1);
        }
        let color = tile.checked_sub(1).map(|c| COLORS[usize::from(c)]);
        let empty = if r.hovered { ui.surface.strong_fill() } else { ui.surface.fill() };
        let corners = ui.ctx.theme.corners(8.0, place.size());
        ui.painter().fill(place, corners, color.unwrap_or(empty));
        ui.describe(|| {
            let name = format!("Tile {} in row {}", column + 1, row + 1);
            AccessNode::new(id, Role::Button, place, name).value(tile.to_string())
        });
    }
}
