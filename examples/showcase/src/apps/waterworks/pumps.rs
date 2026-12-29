//! A table of pumps with filters, ranges and totals, and everything about one of them beside it.

use alovira::GridRange;
use alovira::prelude::*;

struct Pump {
    name: String,
    place: &'static str,
    /// Kilowatts.
    power: f32,
    /// Hours since it was new.
    hours: u32,
    on: bool,
    color: Color,
    note: String,
}

/// The pumps and what is chosen.
pub struct Pumps {
    pumps: Vec<Pump>,
    selected: Option<GridCell>,
    range: Option<GridRange>,
    filters: Vec<String>,
    sort: Option<Sort>,
}

const PLACES: [&str; 4] = ["Pump house", "Hill", "Filter", "Old well"];

impl Default for Pumps {
    fn default() -> Self {
        const NAMES: [&str; 6] = ["Otter", "Heron", "Beaver", "Trout", "Newt", "Kingfisher"];
        let pump = |i: usize| Pump {
            name: format!("{} {}", NAMES[i % NAMES.len()], i / NAMES.len() + 1),
            place: PLACES[(i * 7 + i / 5) % PLACES.len()],
            power: 4.0 + ((i * 37) % 90) as f32 * 0.5,
            hours: (i as u32 * 7919) % 26_000,
            on: !i.is_multiple_of(3),
            color: Color::hex([0x1E88B8, 0x4E8B3A, 0xD2553B][i % 3]),
            note: String::new(),
        };
        Self {
            pumps: (0..120).map(pump).collect(),
            selected: Some(GridCell { row: 2, column: 0 }),
            range: None,
            filters: Vec::new(),
            sort: None,
        }
    }
}

impl Pump {
    fn text(&self, column: usize) -> String {
        match column {
            0 => self.name.clone(),
            1 => self.place.into(),
            2 => format!("{:.1}", self.power),
            3 => self.hours.to_string(),
            _ => if self.on { "On" } else { "Off" }.into(),
        }
    }
}

impl Pumps {
    pub(super) fn ui(&mut self, ui: &mut Ui) {
        ui.heading("Pumps");
        ui.secondary("Pull over cells to choose many, and copy them with Ctrl+C.");
        let height = ui.available_height();
        // Below each other they are higher than a narrow window.
        Scroll::vertical().show(ui, |ui| {
            ui.stacking(&[Length::Fill(1.9), Length::Fill(1.0)], |ui, i| {
                if i == 0 { self.table(ui, height) } else { self.about(ui) }
            });
        });
    }

    fn table(&mut self, ui: &mut Ui, height: f32) {
        let columns = [
            Column::new("Name").width(130.0).sortable().filterable().editable(),
            Column::new("Place").width(120.0).sortable().filterable(),
            Column::new("kW").width(80.0).at_end().sortable().largest_first(),
            Column::new("Hours").width(90.0).at_end().sortable().largest_first(),
            Column::new("State").width(80.0).filterable(),
        ];
        let pumps = &self.pumps;
        let shown: Vec<usize> = (0..pumps.len())
            .filter(|i| DataGrid::fits(&self.filters, |c| pumps[*i].text(c).into()))
            .collect();
        let count = shown.len();
        let power: f32 = shown.iter().map(|i| pumps[*i].power).sum();
        let grid = DataGrid::new("Pumps", &columns).by_cell().frozen(1).height(height);
        let grid = grid.sort(self.sort).selected(&mut self.selected).range(&mut self.range);
        let grid = grid.filters(&mut self.filters).summary(move |column| match column {
            0 => format!("{count} pumps").into(),
            2 => format!("{power:.0}").into(),
            _ => "".into(),
        });
        let event = grid.show(ui, count, |c| pumps[shown[c.row]].text(c.column).into());
        match event {
            Some(GridEvent::Sorted(s)) => {
                self.pumps.sort_by(|a, b| match s.column {
                    0 => a.name.cmp(&b.name),
                    1 => a.place.cmp(b.place),
                    2 => a.power.total_cmp(&b.power),
                    _ => a.hours.cmp(&b.hours),
                });
                if s.descending {
                    self.pumps.reverse();
                }
                self.sort = Some(s);
            }
            Some(GridEvent::Edited(c, text)) => self.pumps[shown[c.row]].name = text,
            _ => {}
        }
    }

    fn about(&mut self, ui: &mut Ui) {
        let filters = &self.filters;
        let row = self.selected.map_or(0, |c| c.row);
        let mut shown = self.pumps.iter_mut();
        let fits = |p: &&mut Pump| DataGrid::fits(filters, |c| p.text(c).into());
        let Some(p) = shown.by_ref().filter(fits).nth(row) else {
            ui.secondary("No pump is chosen.");
            return;
        };
        PropertyGrid::new("Pump").search().show(ui, |rows| {
            rows.group("Pump", |rows| {
                rows.text("Name", &mut p.name);
                let mut place = PLACES.iter().position(|n| *n == p.place).unwrap_or(0);
                rows.choice("Place", &mut place, &PLACES);
                p.place = PLACES[place];
                rows.value("Hours", &p.hours.to_string());
            });
            rows.group("Work", |rows| {
                rows.toggle("On", &mut p.on);
                rows.usual("Power", &mut p.power, &20.0, |ui, power| {
                    ui.add(DragValue::new("Power", power).range(1.0..=60.0).suffix(" kW"))
                });
            });
            rows.group("On the map", |rows| {
                rows.color("Color", &mut p.color);
                rows.text("Note", &mut p.note);
            });
        });
    }
}
