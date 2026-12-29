//! What is going on, and who is there.

use alovira::icons;
use alovira::prelude::*;

use super::Nursery;

impl Nursery {
    pub(super) fn status(&mut self, ui: &mut Ui) {
        let banner = Banner::warning("The greenhouse is offline");
        let banner = banner.text("What you change is sent once it is back.").action("Try again");
        if banner.dismissible(&mut self.offline).show(ui).clicked() {
            ui.toast("Still nothing");
        }
        let banner = Banner::success("Your order is on its way").text("It arrives tomorrow.");
        banner.dismissible(&mut self.late).show(ui);

        self.filters(ui);
        people(ui);
        ui.strong("Loading");
        ui.row(|ui| {
            ui.skeleton((44.0, 44.0), Corners::Capsule);
            ui.column(260.0, |ui| {
                ui.spacing = 8.0;
                ui.skeleton((220.0, 13.0), 6.0);
                ui.skeleton((150.0, 13.0), 6.0);
            });
        });

        ui.strong("Pages");
        ui.pagination(&mut self.page, 24);
    }

    fn filters(&mut self, ui: &mut Ui) {
        ui.strong("Filters");
        const FILTERS: [(&str, Icon); 4] = [
            ("In stock", Icon::Check),
            ("On sale", Icon::Tag),
            ("Likes shade", icons::MUSHROOM),
            ("Loved by many", Icon::Heart),
        ];
        ui.keyed("filters", |ui| {
            ui.spacing = 8.0;
            ui.flow(FILTERS.len(), |ui, i| {
                let (label, icon) = FILTERS[i];
                let on = &mut self.filters[i];
                if ui.add(Chip::new(label).icon(icon).selected(*on)).clicked() {
                    *on = !*on;
                }
            });
        });
    }
}

fn people(ui: &mut Ui) {
    ui.strong("People");
    const PEOPLE: [(&str, &str, Color); 4] = [
        ("Malee Suwan", "Waters the orchids", Color::GREEN),
        ("Jonas Berg", "Back on Monday", Color::ORANGE),
        ("เอกชัย ใจดี", "ดูแลเรือนเพาะชำ", Color::GREEN),
        ("Priya Nair", "Packs the orders", Color::GREEN),
    ];
    ui.keyed("people", |ui| {
        ui.flow(PEOPLE.len(), |ui, i| {
            let (name, text, color) = PEOPLE[i];
            ui.add(Avatar::new(name).status(color));
            ui.column(170.0, |ui| {
                ui.spacing = 0.0;
                ui.strong(name);
                ui.caption(text);
            });
        });
    });
}
