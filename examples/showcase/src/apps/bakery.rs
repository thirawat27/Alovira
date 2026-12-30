//! A bakery: its orders, its numbers, the sign in its window, its colors, and its evenings. Around the pages is
//! a frame that follows the width of the window.

mod looks;
mod sign;

use alovira::icons;
use alovira::prelude::*;

use self::looks::Looks;
use self::sign::Sign;
use crate::art;
use crate::shell::DOCK;

const PAGES: [(Icon, &str); 5] = [
    (Icon::Check, "Orders"),
    (Icon::BarChart, "Numbers"),
    (icons::TEXT_SIZE, "Window sign"),
    (Icon::Palette, "Looks"),
    (Icon::Photo, "Evenings"),
];

const COLUMNS: [&str; 4] = ["Ordered", "In the oven", "On the shelf", "Picked up"];

/// Something somebody wants to eat: what it is, for whom, and whether it is for today.
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Order {
    what: &'static str,
    who: &'static str,
    hurry: bool,
}

const fn order(what: &'static str, who: &'static str, hurry: bool) -> Order {
    Order { what, who, hurry }
}

/// What the oven said last night.
const LOG: [(LogLevel, &str); 9] = [
    (LogLevel::Info, "03:58 door closed, 24 loaves inside"),
    (LogLevel::Debug, "03:58 heater 1 on, heater 2 on"),
    (LogLevel::Info, "04:10 reached 230 °C"),
    (LogLevel::Debug, "04:12 steam for 9 s"),
    (LogLevel::Warning, "04:19 the back is 12 °C colder than the front"),
    (LogLevel::Debug, "04:19 fan faster"),
    (LogLevel::Info, "04:33 the back is fine again"),
    (LogLevel::Error, "04:36 lamp 2 does not answer"),
    (LogLevel::Info, "04:41 door open"),
];

const RECIPE: [&str; 2] = [
    "500 g flour\n350 g water\n10 g salt\n3 g yeast\n\nKnead for ten minutes.\nLet it rest over night.\nBake at 230 °C.",
    "500 g flour\n380 g water\n11 g salt\n90 g sourdough\n\nKnead for ten minutes.\nFold it twice.\nLet it rest over night.\nBake at 230 °C.",
];

const EVENING: [&str; 6] =
    ["The table is set", "Rosettes", "Houses of sugar", "Moons", "Late guests", "The last crumb"];

/// How long the song of the evening is, in seconds.
const SONG: f32 = 227.0;

/// The app.
pub struct Bakery {
    /// Index of the open page.
    pub page: usize,
    orders: [Vec<Order>; COLUMNS.len()],
    chores: Vec<(String, bool)>,
    today: Date,
    sold: i64,
    vote: Option<usize>,
    sign: Sign,
    looks: Looks,
    playing: bool,
    at: f32,
}

impl Default for Bakery {
    fn default() -> Self {
        let chores =
            [("Wake the sourdough", true), ("Order butter", true), ("Mend the lamp", false)];
        Self {
            page: 0,
            orders: [
                vec![
                    order("Wedding cake, three floors", "Lin and Omar", true),
                    order("Forty rolls", "School kitchen", false),
                    order("Rye, sliced", "Mrs. Adeyemi", false),
                ],
                vec![
                    order("Two sourdoughs", "Pim", false),
                    order("Apple tart", "The library", true),
                ],
                vec![order("Pretzels", "Rowing team", false)],
                vec![order("Birthday buns", "Noah, six", false)],
            ],
            chores: chores.map(|(text, done)| (text.to_owned(), done)).to_vec(),
            // A Wednesday.
            today: Date::new(2027, 5, 12).unwrap_or(Date::MIN),
            sold: 1284,
            vote: Some(1),
            sign: Sign::default(),
            looks: Looks::default(),
            playing: false,
            at: 83.0,
        }
    }
}

impl Bakery {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        let padding = Insets { left: 20.0, top: 20.0, right: 20.0, bottom: DOCK - 4.0 };
        ui.padded(padding, |ui| {
            let mut open = self.page;
            NavFrame::new(&mut open, &PAGES).width(190.0).show(ui, |ui, page| {
                Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
                    ui.spacing = 16.0;
                    match page {
                        0 => self.orders(ui),
                        1 => self.numbers(ui),
                        2 => self.sign.ui(ui),
                        3 => self.looks.ui(ui),
                        _ => self.evenings(ui, covers),
                    }
                    // Nothing has to stay under the button in the corner.
                    ui.space(50.0);
                });
            });
            self.page = open;
        });
        if self.page == 0 {
            self.add_order(ui);
        }
    }

    fn orders(&mut self, ui: &mut Ui) {
        ui.heading("Orders");
        let board = Board::new("Orders", &COLUMNS).height(290.0).column_width(170.0);
        board.show(ui, &mut self.orders, |ui, order| {
            ui.spacing = 3.0;
            ui.strong(order.what);
            ui.secondary(order.who);
            if order.hurry {
                ui.add(Badge::new("Today").tint(Color::ORANGE));
            }
        });
        ui.stacking(&[Length::Fill(1.0), Length::Fill(1.7)], |ui, i| {
            if i == 0 {
                Checklist::new("Before we open", &mut self.chores).show(ui);
            } else {
                ui.strong("The new oven");
                self.plan(ui);
            }
        });
    }

    fn plan(&self, ui: &mut Ui) {
        let day = |n: i64| self.today.add_days(n);
        let plan = Gantt::new("The new oven").today(self.today).day_width(11.0);
        let plan = plan.task("Empty the back room", day(-12), day(-7)).progress(1.0);
        let plan = plan.task("New floor", day(-6), day(1)).progress(0.75);
        let plan = plan.task("Oven arrives", day(2), day(3)).tint(Color::ORANGE);
        let plan = plan.task("First bread", day(4), day(9));
        plan.task("Party", day(10), day(10)).tint(Color::PINK).show(ui);
    }

    /// The button in the corner.
    fn add_order(&mut self, ui: &mut Ui) {
        // Above the pages where they are at the bottom.
        let bottom = ui.room().pick(DOCK + 92.0, DOCK + 4.0, DOCK + 4.0);
        let new = SpeedDial::new("New order", Icon::Plus).inset(34.0, bottom);
        let new = new.action(icons::BREAD, "Bread").action(icons::CUPCAKE, "Cupcakes");
        if let Some(i) = new.action(icons::CAKE, "Birthday cake").show(ui) {
            let what = ["Bread", "Cupcakes", "Birthday cake"][i];
            let new = order(what, "Somebody at the counter", false);
            if self.orders.iter().flatten().any(|o| *o == new) {
                ui.toast_with(Icon::Info, "That is on the list already");
            } else {
                self.orders[0].insert(0, new);
            }
        }
    }

    fn numbers(&mut self, ui: &mut Ui) {
        ui.heading("Numbers");
        ui.row(|ui| {
            ui.add(RollingNumber::new("Sold today", self.sold).suffix(" sold"));
            if ui.button("+1").clicked() {
                self.sold += 1;
            }
            if ui.button("+100").clicked() {
                self.sold += 100;
            }
        });
        ui.tiles(300.0, 4, |ui, i| match i {
            0 => {
                ui.strong("Today");
                let day = Rings::new("Today").ring("Bread", 0.86).tint(Color::ORANGE);
                let day = day.ring("Cake", 0.55).tint(Color::PINK);
                ui.row(|ui| {
                    ui.spacing = 20.0;
                    ui.add(day.ring("Coffee", 0.7).tint(Color::TEAL).diameter(130.0));
                    ui.column(ui.available_width(), |ui| {
                        ui.facts(&[("Bread", "86%"), ("Cake", "55%"), ("Coffee", "70%")]);
                    });
                });
            }
            1 => {
                ui.strong("From the door to the bag");
                let way = Funnel::new("From the door to the bag").step("Looked in", 640);
                ui.add(way.step("Came in", 410).step("Bought", 352).step("Came back", 198));
            }
            2 => {
                ui.strong("Two flours");
                let axes = ["Taste", "Crust", "Price", "Easy", "Keeps"];
                let flours = Radar::new("Two flours", &axes, 10.0).height(210.0);
                let flours = flours.series("Wheat", &[6.0, 7.0, 9.0, 9.0, 4.0]);
                ui.add(flours.series("Rye", &[9.0, 8.0, 6.0, 3.0, 9.0]));
            }
            _ => {
                ui.strong("What we sell");
                let sold = Treemap::new("What we sell").part("Bread", 420.0).tint(Color::ORANGE);
                let sold = sold.part("Rolls", 260.0).part("Cake", 190.0).tint(Color::PINK);
                let sold = sold.part("Coffee", 170.0).tint(Color::TEAL).part("Cookies", 70.0);
                sold.part("Jam", 24.0).part("Candles", 8.0).height(236.0).show(ui);
            }
        });
        ui.stacking(&[Length::Fill(1.0), Length::Fill(1.4)], |ui, i| {
            if i == 0 {
                let poll = Poll::new("What should we bake on Sunday?", &mut self.vote);
                ui.add(poll.answer("Cinnamon rolls", 31).answer("Olive bread", 18));
            } else {
                ui.strong("The oven last night");
                LogView::new("The oven last night", &LOG).height(150.0).show(ui);
            }
        });
    }

    fn evenings(&mut self, ui: &mut Ui, covers: &[ImageId]) {
        ui.heading("Evenings");
        ui.secondary("On Fridays the ovens stay warm, and somebody plays.");
        let bar = PlayerBar::new("Flour on the piano", &mut self.playing, &mut self.at, SONG);
        bar.by("The Late Shift").skips(true, true).show(ui);
        if self.playing {
            self.at += ui.ctx.dt();
            if self.at >= SONG {
                (self.at, self.playing) = (0.0, false);
            }
            // The time changes once a second.
            ui.ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        let size = Vec2::splat(art::COVER as f32);
        let photos: Vec<_> = covers.iter().zip(EVENING).map(|(c, name)| (*c, size, name)).collect();
        Gallery::new("Evenings", &photos).tile(150.0).show(ui);
        ui.strong("The bread of these evenings");
        ui.add(DiffView::new(RECIPE[0], RECIPE[1]).title("evening-bread.txt"));
    }
}
