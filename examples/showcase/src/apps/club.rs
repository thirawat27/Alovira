//! A club of people who paddle: its numbers, its members, its days, its shed, how to join, and what
//! is often asked.

mod boathouse;
mod calendar;

use std::path::PathBuf;

use alovira::prelude::*;

use self::boathouse::Boathouse;
use self::calendar::Plans;
use crate::shell::DOCK;

/// The view that takes files which are dropped on the window.
pub const HELP: usize = 5;

/// Everyone in the club: the name, the pier, the last time on the water, and whether they are
/// there now.
const MEMBERS: [(&str, &str, &str, bool); 7] = [
    ("Anong Prasert", "North pier", "Today", true),
    ("Felix Brandt", "Old mill", "Today", true),
    ("Suda Klinhom", "North pier", "Yesterday", false),
    ("Marisol Vega", "Lotus bridge", "Monday", false),
    ("Krit Boonmee", "Old mill", "Monday", true),
    ("Hana Mori", "Lotus bridge", "8 May", false),
    ("Tunde Bello", "North pier", "2 May", false),
];

/// How many boats were out in each of the last weeks.
const BOATS: [f32; 12] = [9.0, 14.0, 11.0, 16.0, 15.0, 21.0, 19.0, 26.0, 24.0, 31.0, 29.0, 34.0];

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
/// The hours from five in the morning on.
const HOURS: [&str; 16] =
    ["5", "", "", "8", "", "", "11", "", "", "14", "", "", "17", "", "", "20"];

/// The next trips: a name, some words, and their look.
const TRIPS: [(&str, &str, Icon, Color); 3] = [
    ("Mist on the reservoir", "9 km, before sunrise, thermos welcome", Icon::Cloud, Color::TEAL),
    ("Through the mangroves", "14 km with the tide, narrow in places", Icon::Leaf, Color::GREEN),
    ("Lanterns at the bridge", "5 km, after dark, for everybody", Icon::Moon, Color::INDIGO),
];

/// What a map of a trip can show.
const LAYERS: [(Icon, &str); 4] = [
    (Icon::Drop, "Depth"),
    (Icon::Bolt, "Currents"),
    (Icon::Camera, "Views"),
    (Icon::Warning, "Rocks"),
];

const QUESTIONS: [(&str, &str); 3] = [
    ("Do I have to swim well?", "Two hundred metres are enough, and everybody wears a vest."),
    ("Who brings the boats?", "The club does. Fourteen of them lie at the north pier."),
    ("What about storms?", "Nobody goes out then. The new day is on the board by five."),
];

/// The app.
pub struct Club {
    /// Index of the open tab.
    pub view: usize,
    /// Whether the details of a member are shown.
    pub details: bool,
    /// The stop of the tour, while somebody is shown around.
    pub tour: Option<usize>,
    plans: Plans,
    shed: Boathouse,
    member: usize,
    trip: usize,
    layers: [bool; LAYERS.len()],
    /// How many boats are out in each hour of a week.
    week: [f32; DAYS.len() * HOURS.len()],
    pickup: usize,
    question: Option<usize>,
    photos: Vec<PathBuf>,
}

impl Default for Club {
    fn default() -> Self {
        Self {
            view: 0,
            details: false,
            tour: None,
            plans: Plans::default(),
            shed: Boathouse::default(),
            member: 0,
            trip: 0,
            layers: [true, true, false, false],
            week: std::array::from_fn(|i| boats_out(i / HOURS.len(), i % HOURS.len())),
            pickup: 0,
            question: Some(0),
            photos: Vec::new(),
        }
    }
}

/// How many boats are usually out: early at the end of the week, and late on other days.
fn boats_out(day: usize, hour: usize) -> f32 {
    let near = |at: f32, wide: f32| (-((hour as f32 - at) / wide).powi(2)).exp();
    let boats = match day {
        5 | 6 => 12.0 * near(2.0, 2.6) + 5.0 * near(11.0, 2.0),
        _ => 2.0 * near(1.0, 1.0) + (4.0 + day as f32) * near(12.5, 1.7),
    };
    boats.round()
}

/// Shows two things beside each other, or one below the other where there is less room.
fn halves(ui: &mut Ui, mut content: impl FnMut(&mut Ui, usize)) {
    let before = std::mem::replace(&mut ui.spacing, 28.0);
    ui.stacking(&[Length::Fill(1.0); 2], |ui, i| {
        ui.spacing = before;
        content(ui, i);
    });
    ui.spacing = before;
}

impl Club {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        let padding = Insets { left: 24.0, top: 20.0, right: 24.0, bottom: DOCK - 4.0 };
        ui.padded(padding, |ui| {
            ui.spacing = 14.0;
            let head = PageHeader::new("Slow Water Paddlers").text("On the river since 1998.");
            let (mut faces, mut invite) = (Rect::ZERO, Rect::ZERO);
            head.show(ui, |ui| {
                if ui.icon_button(Icon::Help).tooltip(ui, "Show me around").clicked() {
                    self.tour = Some(0);
                }
                faces = ui.add(AvatarGroup::new(MEMBERS.iter().map(|m| Avatar::new(m.0)))).rect;
                let button = ui.prominent_button("Invite");
                invite = button.rect;
                if button.clicked() {
                    ui.toast_with(Icon::Send, "The invitation is on its way");
                }
            });
            let tabs = Tabs::new(&mut self.view).tab("Overview").icon(Icon::BarChart);
            let tabs = tabs.tab("Members").icon(Icon::Team).count(MEMBERS.len());
            let tabs = tabs.tab("Calendar").icon(Icon::Calendar).tab("Boathouse").icon(Icon::Home);
            let tabs = ui.add(tabs.tab("Join").icon(Icon::Tag).tab("Help").icon(Icon::Help));
            Tour::new(&mut self.tour)
                .stop(Rect::ZERO, "Welcome to the river", "Three stops, and you know your way.")
                .stop(tabs.rect, "Everything has a tab", "The calendar has the next trips.")
                .stop(faces, "These people paddle", "Say hello, they like that.")
                .stop(invite, "Bring somebody", "The first trip costs nothing.")
                .show(ui);
            ui.keyed(self.view, |ui| {
                Scroll::vertical().fade(8.0, 20.0).show(ui, |ui| {
                    ui.spacing = 18.0;
                    match self.view {
                        0 => self.overview(ui),
                        1 => halves(ui, |ui, i| if i == 0 { self.members(ui) } else { chat(ui) }),
                        2 => self.plans.ui(ui),
                        3 => self.shed.ui(ui),
                        4 => self.join(ui),
                        _ => halves(ui, |ui, i| if i == 0 { self.ask(ui) } else { self.show(ui) }),
                    }
                    ui.space(10.0);
                });
            });
        });
        self.about_member(ui);
    }

    fn overview(&mut self, ui: &mut Ui) {
        let out = Stat::new("Boats out", "34").icon(Icon::Location).change(17.2);
        let depth = Stat::new("Water level", "2.4 m").icon(Icon::Drop).change(-3.0);
        let lost = Stat::new("Lost paddles", "3").icon(Icon::Warning).change(-40.0);
        let money = Stat::new("In the tin", "฿8,150").icon(Icon::Cart).change(6.5);
        let stats = [
            out.note("since April").values(&BOATS),
            depth.note("since Friday"),
            lost.less_is_better().note("since April"),
            money.note("since April"),
        ];
        ui.tiles(220.0, stats.len(), |ui, i| _ = ui.add(stats[i].clone()));
        halves(ui, |ui, i| if i == 0 { self.trips(ui) } else { self.costs(ui) });
    }

    fn trips(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            ui.strong("Next trips");
            ui.row_right(|ui| _ = ui.add(ToggleGroup::new(&mut self.layers, &LAYERS)));
        });
        let trips = Carousel::new("Next trips", &mut self.trip, TRIPS.len()).height(190.0);
        trips.show(ui, |ui, i| {
            let (name, text, icon, color) = TRIPS[i];
            let area = ui.area();
            let (light, dark) = (color.lerp(Color::WHITE, 0.2), color.lerp(Color::BLACK, 0.3));
            let corners = ui.ctx.theme.corners(20.0, area.size());
            let mut painter = ui.painter();
            painter.fill(area, corners, Paint::diagonal(light, dark));
            painter.icon(area.max - vec2(76.0, 84.0), 104.0, icon, Color::WHITE.alpha(0.2));
            ui.space(116.0);
            ui.padded((52.0, 0.0), |ui| {
                ui.spacing = 2.0;
                ui.text(name, &TextStyle::new(19.0).weight(Weight::Semibold), Color::WHITE);
                ui.text(text, &TextStyle::new(13.0), Color::WHITE.alpha(0.9));
            });
        });
    }

    fn costs(&self, ui: &mut Ui) {
        ui.strong("Where the money goes");
        let costs = Breakdown::new("Where the money goes").part("Boats", 4300.0);
        let costs = costs.part("Pier", 2600.0).part("Vests", 1150.0);
        ui.add(costs.part("Saved", 1900.0).tint(Color::gray(0.55)));
        ui.space(6.0);
        ui.strong("When we are out");
        let week = Heatmap::new("When we are out", &self.week, HOURS.len());
        ui.add(week.rows(&DAYS).columns(&HOURS).unit(" boats"));
    }

    fn members(&mut self, ui: &mut Ui) {
        ui.spacing = 2.0;
        for (i, (name, pier, last, here)) in MEMBERS.into_iter().enumerate() {
            let face = Avatar::new(name);
            let face = if here { face.status(Color::GREEN) } else { face };
            let row = ListRow::new(name).text(pier).detail(last).avatar(face).arrow();
            if ui.add(row.selected(self.details && i == self.member)).clicked() {
                (self.member, self.details) = (i, true);
            }
        }
    }

    fn join(&mut self, ui: &mut Ui) {
        let plan = |name, price| PriceCard::new(name, price).feature("A boat and a vest");
        let once = plan("One trip", "฿120").per("a trip").text("See whether you like it.");
        let year = plan("Paddler", "฿450").per("a month").text("Come as often as you want.");
        let own = plan("With a berth", "฿980").per("a month").text("Your boat lies at the pier.");
        let plans = [
            once.missing("The keys to the pier").missing("A place for a boat").action("Try it"),
            year.feature("The keys to the pier")
                .missing("A place for a boat")
                .badge("Most chosen")
                .highlighted()
                .action("Join"),
            own.feature("The keys to the pier")
                .feature("A place for a boat")
                .action("Take a berth"),
        ];
        ui.tiles(220.0, plans.len(), |ui, i| {
            if ui.add(plans[i].clone()).clicked() {
                ui.toast_with(Icon::Heart, "Welcome aboard");
            }
        });
        ui.strong("How you get your vest");
        let ways = ChoiceCards::new(&mut self.pickup).card("At the pier", "On your first day");
        let ways = ways.icon(Icon::Location).note("Free");
        let ways = ways.card("By post", "In two or three days").icon(Icon::Mail).note("฿45");
        let ways = ways.card("From a friend", "Somebody near you brings it along");
        ui.add(ways.icon(Icon::Team).note("Free"));
    }

    fn ask(&mut self, ui: &mut Ui) {
        let questions = QUESTIONS.map(|q| q.0);
        Accordion::new(&mut self.question)
            .show(ui, &questions, |ui, i| _ = ui.secondary(QUESTIONS[i].1));
        ui.space(8.0);
        ui.row(|ui| {
            ui.secondary("Your number");
            ui.copyable("SWP-0317");
        });
        ui.row(|ui| {
            ui.secondary("Find anything with");
            ui.keys(&["Ctrl", "K"]);
        });
    }

    fn show(&mut self, ui: &mut Ui) {
        let place = FileDrop::new("Drop photos of the last trip").icon(Icon::Photo);
        place.text("They go on the board at the pier").show(ui, &mut self.photos);
        if self.photos.is_empty() {
            ui.add(EmptyState::new(Icon::Camera, "The board is empty").text("Be the first."));
        }
        for (i, photo) in self.photos.iter().enumerate() {
            let name = photo.file_name().unwrap_or_default().to_string_lossy();
            ui.keyed(i, |ui| ui.add(ListRow::new(name).icon(Icon::Photo, Color::TEAL)));
        }
    }

    fn about_member(&mut self, ui: &mut Ui) {
        let (name, pier, last, _) = MEMBERS[self.member];
        Drawer::new(name, &mut self.details).show(ui, |ui| {
            ui.spacing = 14.0;
            let boat = "Red, wooden, and repaired so often that hardly anything of it is old";
            ui.facts(&[("Starts at", pier), ("Last out", last), ("Boat", boat)]);
            ui.strong("Lately");
            let lately = Timeline::new().event("Found the lost anchor").icon(Icon::Star);
            let lately = lately.tint(Color::ORANGE).time("Sun").event("Painted the pier");
            let lately = lately.text("Both sides, and a part of the river.").time("8 May");
            ui.add(lately.event("Joined the club").time("April"));
        });
    }
}

fn chat(ui: &mut Ui) {
    ui.spacing = 10.0;
    ui.divider("Today");
    let ask = ChatBubble::new("Has anyone seen the key to the shed?").author("Anong");
    ui.add(ask.avatar(Avatar::new(MEMBERS[0].0)).note("7:40"));
    ui.add(
        ChatBubble::new("It hangs behind the blue boat. I put a cork on it, so it floats.").mine(),
    );
    ui.add(ChatBubble::new("Coffee is ready too").mine().note("Read 7:43"));
    let last = ChatBubble::new("ขอบคุณครับ เดี๋ยวตามไป").author("Krit");
    ui.add(last.avatar(Avatar::new(MEMBERS[4].0)).note("7:51"));
}
