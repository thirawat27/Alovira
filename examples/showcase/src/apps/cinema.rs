//! A small cinema: seats, the counter, what came in, the guests, the people who work there, the posters
//! and the file for the printer.

mod counter;
mod guests;
mod money;
mod posters;

use alovira::icons;
use alovira::prelude::*;

use self::counter::Counter;
use self::guests::Guests;
use self::posters::Posters;
use crate::shell::DOCK;

const PAGES: [(Icon, &str); 7] = [
    (icons::THEATER_MASK, "Seats"),
    (icons::CASH_REGISTER, "Counter"),
    (icons::COINS, "Takings"),
    (icons::TICKET, "Guests"),
    (Icon::Team, "Crew"),
    (icons::CLAPPERBOARD, "Posters"),
    (icons::PRINT, "Printer"),
];

/// The hall from the front. `v` are the sofas.
const HALL: [&str; 8] = [
    "__oooo_oooo__",
    "_ooxxo_ooooo_",
    "_ooooo_oxxoo_",
    "oooooo_oooooo",
    "ooxxxx_oooxxo",
    "oooooo_oooooo",
    "xxoooo_ooooxx",
    "_vvvv__vvvv__",
];
const SOFA: Color = Color::hex(0xD28E05);

/// The app.
pub struct Cinema {
    /// Index of the open page.
    pub page: usize,
    seats: Vec<(usize, usize)>,
    /// Which film in which hall, and when.
    show: Vec<usize>,
    counter: Counter,
    guests: Guests,
    crew: Option<usize>,
    posters: Posters,
    byte: Option<usize>,
    file: Vec<u8>,
}

impl Default for Cinema {
    fn default() -> Self {
        let mut file = b"\x1B@TICKET 0042\n".to_vec();
        let art = (0..64 * 1024u32).map(|i| (i.wrapping_mul(i >> 5) ^ (i >> 2)) as u8);
        file.extend(art);
        Self {
            page: 0,
            seats: vec![(3, 4), (3, 5)],
            show: vec![1, 0, 1],
            counter: Counter::default(),
            guests: Guests::default(),
            crew: Some(2),
            posters: Posters::default(),
            byte: Some(4),
            file,
        }
    }
}

/// Films, then halls, then times.
fn shows(path: &[usize]) -> &'static [&'static str] {
    match path {
        [] => &["The Lighthouse Cat", "Rice and Rain", "Night Ferry"],
        [2] => &["Small hall"],
        [_] => &["Large hall", "Small hall"],
        [0, 0] => &["14:00", "17:30", "20:45"],
        [_, _] => &["15:15", "19:00"],
        _ => &[],
    }
}

impl Cinema {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let padding = Insets { left: 20.0, top: 20.0, right: 20.0, bottom: DOCK - 4.0 };
        ui.padded(padding, |ui| {
            let mut open = self.page;
            NavFrame::new(&mut open, &PAGES).width(150.0).show(ui, |ui, page| match page {
                0 => self.seats(ui),
                1 => self.counter.ui(ui),
                2 => money::ui(ui),
                3 => self.guests.ui(ui),
                4 => self.crew(ui),
                5 => self.posters.ui(ui, covers),
                _ => self.printer(ui),
            });
            self.page = open;
        });
    }

    fn seats(&mut self, ui: &mut Ui) {
        ui.heading("Seats");
        ui.secondary("Choose up to six. With the keyboard, the arrows go from seat to seat.");
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            Cascade::new("Show", &mut self.show).hint("Choose a film").width(360.0).show(ui, shows);
            ui.space(6.0);
            let hall = SeatMap::new("Hall", &HALL, &mut self.seats).front("Screen").most(6);
            ui.add(hall.kind('v', SOFA).size(34.0));
            ui.space(6.0);
            let sofas = self.seats.iter().filter(|s| s.0 == 7).count();
            let price = 180 * (self.seats.len() - sofas) + 320 * sofas;
            let names: Vec<_> = self.seats.iter().map(|s| SeatMap::seat_name(&HALL, *s)).collect();
            let what = if names.is_empty() { "No seat yet".into() } else { names.join(", ") };
            ui.row(|ui| {
                ui.column(220.0, |ui| {
                    ui.strong(&what);
                    ui.caption("Seats 180 ฿, sofas 320 ฿");
                });
                ui.row_right(|ui| {
                    let label = format!("Pay {price} ฿");
                    let pay = Button::new(label).prominent();
                    if ui.enabled(price > 0, |ui| ui.add(pay)).clicked {
                        self.page = 1;
                    }
                });
            });
            ui.space(30.0);
        });
    }

    fn crew(&mut self, ui: &mut Ui) {
        const CREW: [(&str, &str, Option<usize>); 11] = [
            ("Malee", "Owner", None),
            ("Somchai", "Films", Some(0)),
            ("Nok", "Counter", Some(0)),
            ("Ploy", "Money", Some(0)),
            ("Lek", "Projector", Some(1)),
            ("Arthit", "Sound", Some(1)),
            ("Fah", "Tickets", Some(2)),
            ("Boon", "Popcorn", Some(2)),
            ("Dao", "Evenings", Some(2)),
            ("Tan", "Books", Some(3)),
            ("Mint", "Popcorn, weekends", Some(7)),
        ];
        ui.heading("Crew");
        ui.secondary("The round buttons fold what is below.");
        ui.space(8.0);
        Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
            ui.add(OrgChart::new("Crew", &CREW, &mut self.crew).card_width(132.0));
            ui.space(30.0);
        });
    }

    fn printer(&mut self, ui: &mut Ui) {
        ui.heading("Printer");
        ui.secondary(
            "What goes to the printer, byte by byte. The head is green, and the text orange.",
        );
        ui.space(6.0);
        let marks = [(0..2, Color::hex(0x00A888)), (2..13, Color::hex(0xE76624))];
        let height = (ui.available_height() - 10.0).max(120.0);
        let file = HexView::new("ticket.bin", &self.file).marks(&marks).height(height);
        ui.add(file.chosen(&mut self.byte));
    }
}
