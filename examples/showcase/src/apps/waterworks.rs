//! The water of a city: how it flows, what is measured, where the pumps are and what they are told, and
//! the report about all of it.

mod city;
mod drawn;
mod flow;
mod numbers;
mod pumps;
mod report;
mod rules;
mod source;

use alovira::icons;
use alovira::prelude::*;

use self::city::City;
use self::flow::Flow;
use self::numbers::Numbers;
use self::pumps::Pumps;
use self::report::Report;
use self::rules::Rules;
use crate::shell::DOCK;

const PAGES: [(Icon, &str); 6] = [
    (icons::NODES, "Flow"),
    (icons::DASHBOARD, "Numbers"),
    (icons::MAP, "City"),
    (icons::TABLE, "Pumps"),
    (icons::CODE, "Rules"),
    (icons::PRINT, "Report"),
];

/// The app.
#[derive(Default)]
pub struct Waterworks {
    /// Index of the open page.
    pub page: usize,
    flow: Flow,
    numbers: Numbers,
    city: City,
    pumps: Pumps,
    rules: Rules,
    report: Report,
}

impl Waterworks {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        let padding = Insets { left: 20.0, top: 20.0, right: 20.0, bottom: DOCK - 4.0 };
        ui.padded(padding, |ui| {
            let mut open = self.page;
            NavFrame::new(&mut open, &PAGES).width(150.0).show(ui, |ui, page| match page {
                0 => self.flow.ui(ui),
                1 => self.numbers.ui(ui),
                2 => self.city.ui(ui),
                3 => self.pumps.ui(ui),
                4 => self.rules.ui(ui),
                _ => self.report.ui(ui),
            });
            self.page = open;
        });
    }

    /// Shows the real map without a window as well.
    pub fn draw_real_map(&mut self) {
        self.city.draw_real_map();
    }

    /// Whether the map is complete, or an error if a part of it did not come.
    pub fn map_is_ready(&self) -> Result<bool, &'static str> {
        self.city.is_ready()
    }

    /// The pictures on the graphics card are gone.
    pub fn images_lost(&mut self, ctx: &mut Context) {
        self.city.images_lost(ctx);
        self.report.images_lost(ctx);
    }
}
