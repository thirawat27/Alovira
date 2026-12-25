//! A table with many rows that is sorted, searched and written into.
//!
//! `cargo run --release -p alovira --example table`

use alovira::prelude::*;

const TEAS: [(&str, &str); 6] = [
    ("Gyokuro", "Japan"),
    ("Keemun", "China"),
    ("Assam", "India"),
    ("Darjeeling", "India"),
    ("Tie Guan Yin", "China"),
    ("Doi Mae Salong", "Thailand"),
];

struct Tea {
    name: String,
    origin: &'static str,
    grams: u32,
}

struct Shop {
    teas: Vec<Tea>,
    search: String,
    /// The rows that fit the search, until it or the teas change. To look at all names takes
    /// longer than to show the table.
    found: Option<Vec<usize>>,
    sort: Option<Sort>,
    at: Option<GridCell>,
    /// What the user made of the columns. A program can store it.
    widths: Vec<Option<f32>>,
}

impl Shop {
    fn new() -> Self {
        let tea = |i: usize| {
            let (name, origin) = TEAS[i * 5 % TEAS.len()];
            Tea { name: format!("{name} {}", i + 1), origin, grams: (i as u32 * 37) % 900 + 50 }
        };
        let teas = (0..20_000).map(tea).collect();
        Self { teas, search: String::new(), found: None, sort: None, at: None, widths: Vec::new() }
    }

    fn find(&self) -> Vec<usize> {
        let wanted = self.search.to_lowercase();
        let fits = |i: &usize| self.teas[*i].name.to_lowercase().contains(&wanted);
        (0..self.teas.len()).filter(fits).collect()
    }

    fn sort_by(&mut self, s: Sort) {
        self.sort = Some(s);
        self.teas.sort_by(|a, b| {
            let order = match s.column {
                0 => a.name.cmp(&b.name),
                1 => a.origin.cmp(b.origin),
                _ => a.grams.cmp(&b.grams),
            };
            if s.descending { order.reverse() } else { order }
        });
    }
}

impl Program for Shop {
    fn ui(&mut self, ui: &mut Ui) {
        ui.padded(20.0, |ui| {
            if ui.search_field("Search", &mut self.search).changed {
                self.found = None;
            }
            let rows = self.found.take().unwrap_or_else(|| self.find());

            let columns = [
                Column::new("Tea").fill().sortable().editable(),
                Column::new("From").width(140.0).sortable(),
                Column::new("Left").width(110.0).at_end().sortable(),
            ];
            let grid = DataGrid::new("Teas", &columns).sort(self.sort).selected(&mut self.at);
            let grid = grid.widths(&mut self.widths).by_cell().empty("No tea has this name");
            let event = grid.show(ui, rows.len(), |c| {
                let tea = &self.teas[rows[c.row]];
                match c.column {
                    0 => tea.name.as_str().into(),
                    1 => tea.origin.into(),
                    _ => format!("{} g", tea.grams).into(),
                }
            });
            match event {
                Some(GridEvent::Sorted(sort)) => self.sort_by(sort),
                Some(GridEvent::Edited(c, name)) => self.teas[rows[c.row]].name = name,
                _ => self.found = Some(rows),
            }
        });
    }
}

fn main() -> Result<(), Error> {
    App::new("Teas").size(720.0, 560.0).run_program(Shop::new())
}
