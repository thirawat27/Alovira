//! A shop for plants, with a large table, forms, states and panes to arrange.

mod desk;
mod order;
mod stock;

use alovira::icons;
use alovira::prelude::*;

use self::desk::notes;
use crate::shell::DOCK;

const VIEWS: [&str; 5] = ["Stock", "Order", "Status", "Desk", "Guide"];

const KINDS: [(&str, [&str; 4]); 3] = [
    ("Indoor", ["Monstera", "Calathea", "Peace lily", "Snake plant"]),
    ("Garden", ["Lavender", "Hydrangea", "Foxglove", "Peony"]),
    ("Kitchen", ["Thai basil", "Lemongrass", "Rosemary", "Bird's eye chili"]),
];

/// What stands before a kind of plants.
const SIGNS: [Icon; 3] = [icons::PLANT, icons::FLOWER, icons::CHILI];

const WEEK: [&str; 7] =
    ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

const PLACES: [&str; 14] = [
    "Ayutthaya",
    "Bangkok",
    "Chiang Mai",
    "Chiang Rai",
    "Chonburi",
    "Hua Hin",
    "Kanchanaburi",
    "Khon Kaen",
    "Krabi",
    "Nakhon Ratchasima",
    "Phuket",
    "Rayong",
    "Songkhla",
    "Udon Thani",
];

const MOMENTS: [&str; 5] = [
    "In the morning",
    "In the afternoon",
    "In the evening",
    "After a call",
    "Leave it at the door",
];

const GUIDE: &str = "# Caring for a peace lily

It forgives a lot, but *not* wet feet. **Water it when the leaves hang**, and it stands up again \
within hours. ~~Once a week~~ is a myth.

## Through the year

| Season | Water | Place |
|---|---|---|
| Hot | Every 3 days | Away from the window |
| Rainy | Every 6 days | **Bright**, no direct sun |
| Cool | Every 10 days | Not below `16 °C` |

## When it arrives

- [x] Take off the paper
- [x] Let it rest for a day
- [ ] Give it a new pot, one size larger
  - Loose soil, with bark in it
  - A hole at the bottom

> The leaves are poisonous for cats. Keep it on a high shelf, or \
[choose another plant](view:0).

1. Mix the feed
2. Pour it on *damp* soil

```
feed = 2 ml per litre, once a month from March to October
```

ดอกใหม่จะออกเมื่อได้ **แสงรำไร** เพียงพอ. More in the \
[encyclopedia](https://en.wikipedia.org/wiki/Spathiphyllum).";

/// How many plants the table has.
const PLANTS: usize = 5000;

struct Plant {
    name: String,
    kind: usize,
    pot: u32,
    price: f64,
    left: u32,
}

/// What a pane of the desk shows.
#[derive(Hash)]
enum Tool {
    Orders,
    Notes,
    Greenhouse,
    Sales,
}

impl Tool {
    fn name(&self) -> &'static str {
        match self {
            Self::Orders => "Orders",
            Self::Notes => "Notes",
            Self::Greenhouse => "Greenhouse",
            Self::Sales => "Sales",
        }
    }
}

/// The app.
pub struct Nursery {
    /// Index in [`VIEWS`].
    pub view: usize,
    plants: Vec<Plant>,
    sort: Option<Sort>,
    widths: Vec<Option<f32>>,
    at: Option<GridCell>,
    kind: Option<(usize, Option<usize>)>,
    place: usize,
    moment: String,
    days: (Date, Date),
    price: (u32, u32),
    tags: Vec<String>,
    pots: u32,
    calls: Vec<usize>,
    phone: String,
    door: String,
    code: String,
    voucher: String,
    tip: u32,
    filters: [bool; 4],
    stars: u32,
    step: usize,
    page: usize,
    offline: bool,
    late: bool,
    desk: Dock<Tool>,
    notes: StyledText,
    misted: [bool; 3],
}

impl Default for Nursery {
    fn default() -> Self {
        let plant = |i: usize| {
            let kind = i % 3;
            let of = i * 7 % 4;
            // Numbers that look random and are the same in every run.
            let dice = (i as u32).wrapping_mul(2_654_435_761) >> 16;
            let pot = 9 + 3 * (dice % 6);
            Plant {
                name: format!("{} {}", KINDS[kind].1[of], i + 1),
                kind,
                pot,
                price: f64::from(pot * 12 + dice % 97) + 0.5 * f64::from(dice % 2),
                left: dice % 61,
            }
        };
        let day = |d| Date::new(2027, 3, d).unwrap_or(Date::MIN);
        let upper = Dock::beside(0.62, Dock::tabs([Tool::Orders]), Dock::tabs([Tool::Greenhouse]));
        Self {
            view: 0,
            plants: (0..PLANTS).map(plant).collect(),
            sort: None,
            widths: Vec::new(),
            at: Some(GridCell { row: 2, column: 1 }),
            kind: None,
            place: 1,
            moment: String::new(),
            days: (day(8), day(12)),
            price: (150, 900),
            tags: vec!["Fragrant".into(), "Safe for cats".into()],
            pots: 3,
            calls: vec![0, 3],
            phone: "81234".into(),
            door: String::new(),
            code: "42".into(),
            voucher: String::new(),
            tip: 20,
            filters: [true, false, false, true],
            stars: 4,
            step: 1,
            page: 3,
            offline: true,
            late: true,
            desk: Dock::stacked(0.6, upper, Dock::tabs([Tool::Notes, Tool::Sales])),
            notes: notes(),
            misted: [true, false, false],
        }
    }
}

impl Nursery {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        let area = ui.area();
        let bottom = DOCK - 4.0;
        ui.padded(Insets { left: 24.0, right: 24.0, top: 20.0, bottom }, |ui| {
            ui.spacing = 14.0;
            let wide = area.width() > 620.0;
            ui.row(|ui| {
                if wide {
                    ui.heading("Nursery");
                }
                ui.row_right(|ui| ui.add(Segmented::new(&mut self.view, &VIEWS).fit()));
            });
            match self.view {
                0 => self.stock(ui),
                1 => ui.scroll(|ui| self.order(ui)),
                2 => ui.scroll(|ui| self.status(ui)),
                3 => self.desk(ui),
                _ => ui.scroll(|ui| self.guide(ui)),
            }
        });
    }

    fn status(&mut self, ui: &mut Ui) {
        let banner = Banner::warning("The greenhouse is offline");
        let banner = banner.text("What you change is sent once it is back.").action("Try again");
        if banner.dismissible(&mut self.offline).show(ui).clicked() {
            ui.toast("Still nothing");
        }
        let banner = Banner::success("Your order is on its way").text("It arrives tomorrow.");
        banner.dismissible(&mut self.late).show(ui);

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

    fn guide(&mut self, ui: &mut Ui) {
        ui.centered(620.0, |ui| match Markdown::new(GUIDE).show(ui) {
            // Links of the program itself, and those to the web.
            Some(link) if link == "view:0" => self.view = 0,
            Some(link) => ui.ctx.open_url(link),
            None => {}
        });
    }
}

/// How much of a plant is left, in words and a color.
fn state(p: &Plant) -> (&'static str, Color) {
    match p.left {
        0..=4 => ("Sold out", Color::RED),
        5..=14 => ("Few left", Color::ORANGE),
        _ => ("In stock", Color::GREEN),
    }
}
