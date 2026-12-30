//! What came in, and where it went.

use alovira::prelude::*;

const SOLD: [(&str, &str, f64); 16] = [
    ("Tickets", "Mon", 14_200.0),
    ("Tickets", "Tue", 11_800.0),
    ("Tickets", "Wed", 19_400.0),
    ("Tickets", "Thu", 15_100.0),
    ("Tickets", "Fri", 31_700.0),
    ("Popcorn", "Mon", 5_300.0),
    ("Popcorn", "Tue", 4_100.0),
    ("Popcorn", "Wed", 7_900.0),
    ("Popcorn", "Thu", 6_050.0),
    ("Popcorn", "Fri", 13_400.0),
    ("Drinks", "Mon", 2_900.0),
    ("Drinks", "Wed", 4_600.0),
    ("Drinks", "Thu", 3_300.0),
    ("Drinks", "Fri", 8_800.0),
    ("Posters", "Wed", 700.0),
    ("Posters", "Fri", 1_900.0),
];
const WAITING: [(&str, [f32; 12]); 4] = [
    ("Mon", [2.0, 3.0, 3.5, 4.0, 4.5, 5.0, 5.0, 6.0, 7.0, 8.0, 9.0, 21.0]),
    ("Wed", [4.0, 5.0, 6.0, 7.0, 7.5, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 15.0]),
    ("Fri", [6.0, 8.0, 9.0, 11.0, 12.0, 13.0, 14.0, 16.0, 17.0, 19.0, 22.0, 34.0]),
    ("Sat", [5.0, 7.0, 9.0, 10.0, 11.0, 12.0, 13.0, 13.0, 15.0, 18.0, 20.0, 24.0]),
];

fn goals(ui: &mut Ui) {
    ui.strong("Goals of the month");
    ui.add(Bullet::new("Guests", 4_120.0, 3_800.0).bands(&[2_000.0, 3_200.0]));
    ui.add(Bullet::new("Popcorn", 168.0, 210.0).bands(&[100.0, 170.0]).unit(" k"));
    ui.add(Bullet::new("Waiting", 9.0, 12.0).bands(&[6.0, 12.0]).unit(" min").less_is_better());
    let weeks = [
        ("Tickets", [12.0, 14.0, 13.0, 17.0, 16.0, 21.0, 19.0, 26.0], false),
        ("Rain", [3.0, -1.0, 2.0, 4.0, -2.0, -3.0, 1.0, 5.0], true),
    ];
    for (name, values, bars) in weeks {
        ui.row(|ui| {
            ui.label(name);
            ui.row_right(|ui| {
                let line = Sparkline::new(name, &values).size(130.0, 24.0);
                ui.add(if bars { line.bars() } else { line });
            });
        });
    }
}

pub(super) fn ui(ui: &mut Ui) {
    ui.heading("Takings");
    ui.secondary("Money in, money out, and how long people wait.");
    Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
        ui.spacing = 20.0;
        ui.stacking(&[Length::Fill(1.5), Length::Fill(1.0)], |ui, i| {
            ui.spacing = 10.0;
            if i == 1 {
                return goals(ui);
            }
            ui.strong("Where it goes");
            let money = Sankey::new("Where it goes")
                .flow("Tickets", "Takings", 92.0)
                .flow("Popcorn", "Takings", 37.0)
                .flow("Drinks", "Takings", 20.0)
                .flow("Takings", "Films", 58.0)
                .flow("Takings", "Wages", 49.0)
                .flow("Takings", "Rent", 24.0)
                .flow("Takings", "Saved", 18.0);
            ui.add(money.unit(" k").height(230.0));
        });
        ui.stacking(&[Length::Fill(1.5), Length::Fill(1.0)], |ui, i| {
            ui.spacing = 10.0;
            if i == 0 {
                ui.strong("This week");
                ui.add(Pivot::new("This week", &SOLD).shaded());
            } else {
                ui.strong("Waiting at the counter");
                let mut waiting = BoxPlot::new("Waiting at the counter").unit(" min");
                for (day, values) in &WAITING {
                    waiting = waiting.group(*day, values);
                }
                ui.add(waiting.height(210.0));
            }
        });
        ui.space(30.0);
    });
}
