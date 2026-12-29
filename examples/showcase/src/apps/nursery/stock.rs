//! The plants that there are, by their kind.

use alovira::prelude::*;

use super::{KINDS, Nursery, Plant, SIGNS, state};

impl Nursery {
    pub(super) fn stock(&mut self, ui: &mut Ui) {
        let area = ui.available();
        let side = if area.width() > 640.0 { 200.0 } else { 0.0 };
        if side > 0.0 {
            let place = Rect::from_min_size(area.min, vec2(side, area.height()));
            ui.at(Id::new("kinds"), place, |ui| self.kinds(ui));
        }
        let left = area.min.x + if side > 0.0 { side + 18.0 } else { 0.0 };
        let place = Rect::from_min_max(vec2(left, area.min.y), area.max);
        ui.at(Id::new("plants"), place, |ui| self.table(ui));
    }

    fn kinds(&mut self, ui: &mut Ui) {
        Tree::new("Kinds of plants").open().show(ui, &mut self.kind, |t| {
            for (i, (kind, plants)) in KINDS.iter().enumerate() {
                t.branch((i, None), SIGNS[i], *kind, |t| {
                    for (n, plant) in plants.iter().enumerate() {
                        t.leaf((i, Some(n)), Icon::Leaf, *plant);
                    }
                });
            }
        });
    }

    /// Shows the way to what is chosen in the tree.
    fn way(&mut self, ui: &mut Ui) {
        let mut way = vec!["All plants"];
        if let Some((kind, plant)) = self.kind {
            way.push(KINDS[kind].0);
            way.extend(plant.map(|n| KINDS[kind].1[n]));
        }
        match ui.breadcrumbs(&way) {
            Some(0) => self.kind = None,
            Some(_) => self.kind = self.kind.map(|k| (k.0, None)),
            None => {}
        }
    }

    fn sort_by(&mut self, sort: Sort) {
        self.sort = Some(sort);
        self.plants.sort_by(|a, b| {
            let order = match sort.column {
                0 => a.name.cmp(&b.name),
                1 => a.kind.cmp(&b.kind),
                2 => a.pot.cmp(&b.pot),
                _ => a.price.total_cmp(&b.price),
            };
            if sort.descending { order.reverse() } else { order }
        });
    }

    pub(super) fn table(&mut self, ui: &mut Ui) {
        self.way(ui);
        let kind = self.kind;
        let fits = |p: &Plant| {
            kind.is_none_or(|(k, plant)| {
                p.kind == k && plant.is_none_or(|n| p.name.starts_with(KINDS[k].1[n]))
            })
        };
        let rows: Vec<usize> = (0..self.plants.len()).filter(|i| fits(&self.plants[*i])).collect();

        let columns = [
            Column::new("Plant").width(180.0).fill().sortable().editable(),
            Column::new("Kind").width(100.0).sortable(),
            Column::new("Pot").width(80.0).at_end().sortable(),
            Column::new("Price").width(96.0).at_end().largest_first(),
            Column::new("State").width(110.0),
        ];
        let plants = &self.plants;
        let grid = DataGrid::new("Plants", &columns).sort(self.sort).selected(&mut self.at);
        let grid = grid.widths(&mut self.widths).by_cell().draw(|ui, c| {
            if c.column != 4 {
                return false;
            }
            let (text, color) = state(&plants[rows[c.row]]);
            ui.add(Badge::new(text).tint(color));
            true
        });
        let event = grid.show(ui, rows.len(), |c| {
            let p = &plants[rows[c.row]];
            match c.column {
                0 => p.name.as_str().into(),
                1 => KINDS[p.kind].0.into(),
                2 => format!("{} cm", p.pot).into(),
                3 => format!("{:.2}", p.price).into(),
                _ => state(p).0.into(),
            }
        });
        match event {
            Some(GridEvent::Sorted(s)) => {
                self.sort_by(s);
            }
            Some(GridEvent::Edited(c, text)) if !text.trim().is_empty() => {
                self.plants[rows[c.row]].name = text.trim().into();
            }
            _ => {}
        }
    }
}
