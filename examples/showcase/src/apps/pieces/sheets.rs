//! A table that counts, and the tools for it.

use alovira::icons;
use alovira::prelude::*;

use super::plate::{LEMON, Lies, MINT, Plates, plate};

/// What a trip costs.
const TRIP: [(&str, &str); 25] = [
    ("A1", "Trip to Lisbon"),
    ("B1", "How many"),
    ("C1", "Price"),
    ("D1", "Costs"),
    ("A2", "Nights"),
    ("B2", "3"),
    ("C2", "84"),
    ("D2", "=B2*C2"),
    ("A3", "Train"),
    ("B3", "2"),
    ("C3", "36.50"),
    ("D3", "=B3*C3"),
    ("A4", "Dinner"),
    ("B4", "6"),
    ("C4", "18"),
    ("D4", "=B4*C4"),
    ("A5", "Museum"),
    ("B5", "4"),
    ("C5", "12"),
    ("D5", "=B5*C5"),
    ("A7", "Together"),
    ("D7", "=SUM(D2:D5)"),
    ("A8", "For each"),
    ("D8", "=ROUND(D7/2, 2)"),
    ("A9", "=IF(D7>500, \"Too much\", \"Fine\")"),
];

pub struct Sheets {
    page: usize,
    cells: Cells,
    at: Option<GridCell>,
    wide: bool,
}

#[derive(Clone, Copy)]
enum Do {
    Undo,
    Redo,
    Empty,
    Count(&'static str),
    Narrow,
    Wide,
}

impl Default for Sheets {
    fn default() -> Self {
        let texts = TRIP.iter().filter_map(|(name, text)| Some((Cells::cell(name)?, *text)));
        Self { page: 0, cells: Cells::with(60, 8, texts), at: Cells::cell("D7"), wide: false }
    }
}

impl Sheets {
    pub fn ui(&mut self, ui: &mut Ui, plates: Plates) {
        let places = plates.take(ui);
        let words = ("Spreadsheet", "Write a number or a formula into any cell, such as =B2*C2.");
        plate(ui, places[0], (MINT, Lies::Sheet), words, |ui| {
            let sheet = Spreadsheet::new("Trip", &mut self.cells).selected(&mut self.at);
            sheet.column_width(if self.wide { 170.0 } else { 104.0 }).show(ui);
        });
        let words = ("Ribbon", "Many tools in groups. Those without room fold into a button.");
        plate(ui, places[1], (LEMON, Lies::Low(190.0)), words, |ui| self.tools(ui));
    }

    fn tools(&mut self, ui: &mut Ui) {
        let (chosen, filled) = (self.at.is_some(), self.at.map(|c| self.cells.text(c)));
        let filled = filled.is_some_and(|t| !t.is_empty());
        let ribbon = Ribbon::new("Tools", &mut self.page)
            .tab("Home")
            .group("Change")
            .large(Do::Undo, Icon::Undo, "Undo")
            .enabled(self.cells.can_undo())
            .small(Do::Redo, Icon::Redo, "Redo")
            .enabled(self.cells.can_redo())
            .small(Do::Empty, Icon::Trash, "Empty")
            .enabled(filled)
            .group("Count what is above")
            .large(Do::Count("SUM"), icons::SIGMA, "Sum")
            .enabled(chosen)
            .large(Do::Count("AVERAGE"), icons::DIVIDE, "Average")
            .enabled(chosen)
            .small(Do::Count("MAX"), Icon::ArrowUp, "Largest")
            .enabled(chosen)
            .small(Do::Count("MIN"), Icon::ArrowDown, "Smallest")
            .enabled(chosen)
            .small(Do::Count("COUNT"), icons::HASH, "How many")
            .enabled(chosen)
            .tab("View")
            .group("Columns")
            .large(Do::Narrow, icons::COLUMNS, "Narrow")
            .on(!self.wide)
            .large(Do::Wide, icons::TABLE, "Wide")
            .on(self.wide);
        let Some(chosen) = ribbon.show(ui) else { return };
        match (chosen, self.at) {
            (Do::Undo, _) => _ = self.cells.undo(),
            (Do::Redo, _) => _ = self.cells.redo(),
            (Do::Empty, Some(at)) => self.cells.set(at, ""),
            (Do::Count(what), Some(at)) => self.count(what, at),
            (Do::Narrow, _) => self.wide = false,
            (Do::Wide, _) => self.wide = true,
            _ => {}
        }
    }

    /// Writes a formula about the numbers right above a cell.
    fn count(&mut self, what: &str, at: GridCell) {
        let is_number = |row: &usize| {
            matches!(self.cells.value(GridCell { row: *row, ..at }), CellValue::Number(_))
        };
        // Between the numbers and the cell there may be empty ones.
        let is_empty =
            |row: &usize| *self.cells.value(GridCell { row: *row, ..at }) == CellValue::Empty;
        let last = (0..at.row).rev().find(|row| !is_empty(row)).filter(is_number);
        let Some(last) = last else { return };
        let first = (0..=last).rev().take_while(is_number).last().unwrap_or(last);
        let name = |row| Cells::name(GridCell { row, ..at });
        self.cells.set(at, format!("={what}({}:{})", name(first), name(last)));
    }
}
