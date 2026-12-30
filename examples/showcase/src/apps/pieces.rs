//! Pieces that are good to know, each on a plate of its own with its name and what it is for.

mod assistant;
mod choosing;
mod past;
mod pictures;
mod plate;
mod sheets;
mod tools;

use alovira::prelude::*;

use self::plate::Plates;
use crate::shell::DOCK;

/// The groups, in the order of the switch at the top, and what each is about.
pub const GROUPS: [(&str, &str); 6] = [
    ("Assistant", "Talk with an assistant"),
    ("Forms", "Choose, answer and mention"),
    ("Pictures", "Show it as a picture"),
    ("Tools", "Tools for bigger programs"),
    ("Sheets", "Count in a table"),
    ("Past", "Go back in time"),
];

/// The app.
#[derive(Default)]
pub struct Pieces {
    /// Index in [`GROUPS`].
    pub group: usize,
    assistant: assistant::Assistant,
    choosing: choosing::Choosing,
    pictures: pictures::Pictures,
    tools: tools::Tools,
    sheets: sheets::Sheets,
    past: past::Past,
}

impl Pieces {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        ui.padded(Insets { left: 24.0, top: 20.0, right: 24.0, bottom: 0.0 }, |ui| {
            let names = GROUPS.map(|g| g.0);
            let title = GROUPS[self.group].1;
            if ui.available_width() > 760.0 {
                ui.row(|ui| {
                    ui.heading(title);
                    ui.row_right(|ui| {
                        ui.add(Segmented::new(&mut self.group, &names).width(520.0));
                    });
                });
            } else {
                let width = ui.available_width().min(480.0);
                ui.add(Segmented::new(&mut self.group, &names).width(width));
                ui.heading(title);
            }
            ui.space(4.0);
            let room = ui.available_height() - DOCK;
            let all = Scroll::vertical().id(("pieces", self.group)).insets(0.0, DOCK);
            all.show(ui, |ui| match self.group {
                0 => self.assistant.ui(ui, Plates::new(ui.available_width(), room, 2)),
                1 => self.choosing.ui(ui, Plates::new(ui.available_width(), room, 4)),
                2 => self.pictures.ui(ui, Plates::new(ui.available_width(), room, 2)),
                3 => self.tools.ui(ui, Plates::new(ui.available_width(), room, 2)),
                4 => self.sheets.ui(ui, Plates::new(ui.available_width(), room, 1)),
                _ => self.past.ui(ui, Plates::new(ui.available_width(), room, 1)),
            });
        });
    }
}
