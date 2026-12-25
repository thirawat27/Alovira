//! A shop for plants, with a large table, forms, states and panes to arrange.

use alovira::icons;
use alovira::prelude::*;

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

    fn stock(&mut self, ui: &mut Ui) {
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

    fn table(&mut self, ui: &mut Ui) {
        // The way to what is chosen in the tree.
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
                self.sort = Some(s);
                self.plants.sort_by(|a, b| {
                    let order = match s.column {
                        0 => a.name.cmp(&b.name),
                        1 => a.kind.cmp(&b.kind),
                        2 => a.pot.cmp(&b.pot),
                        _ => a.price.total_cmp(&b.price),
                    };
                    if s.descending { order.reverse() } else { order }
                });
            }
            Some(GridEvent::Edited(c, text)) if !text.trim().is_empty() => {
                self.plants[rows[c.row]].name = text.trim().into();
            }
            _ => {}
        }
    }

    fn order(&mut self, ui: &mut Ui) {
        ui.steps(&["Plants", "Delivery", "Payment", "Done"], self.step);
        ui.space(6.0);
        let columns = if ui.available_width() > 640.0 { 2 } else { 1 };
        let step = self.step;
        let mut part = |ui: &mut Ui, first: bool| {
            ui.spacing = 8.0;
            match step {
                0 => self.wishes(ui, first),
                1 => self.delivery(ui, first),
                2 => self.payment(ui, first),
                _ => self.packing(ui, first),
            }
        };
        if columns == 2 {
            ui.grid(2, 28.0, |ui, i| part(ui, i == 0));
        } else {
            ui.keyed("where", |ui| part(ui, true));
            ui.keyed("what", |ui| part(ui, false));
        }
        ui.space(4.0);
        ui.row(|ui| {
            if ui.enabled(self.step > 0, |ui| ui.button("Back")).clicked() {
                self.step -= 1;
            }
            if ui.enabled(self.step < 4, |ui| ui.prominent_button("Continue")).clicked() {
                self.step += 1;
            }
        });
    }

    fn wishes(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            let (low, high) = self.price;
            ui.caption(format!("Price from ฿{low} to ฿{high}"));
            let slider = RangeSlider::new("Price", &mut self.price, 0..=1500).step(50);
            ui.add(slider.width(width));
            ui.caption("How many pots");
            let field = NumberField::new("How many pots", &mut self.pots).range(1..=40);
            ui.add(field.suffix("pots").width(width));
        } else {
            ui.caption("What matters to you, up to five wishes");
            ui.add(TagField::new("Add a wish", &mut self.tags).most(5));
            ui.caption("How was the last one?");
            ui.add(Rating::new("Last order", &mut self.stars));
            ui.caption("What others say");
            ui.row(|ui| {
                ui.add(Rating::new("Others", &mut 4).size(16.0).read_only());
                ui.caption("from 218 orders");
            });
        }
    }

    fn delivery(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            ui.caption("Where to");
            ComboBox::new("Where to", &mut self.place, &PLACES).width(width).show(ui);
            ui.caption("When it suits you");
            let field = Autocomplete::new("Such as in the evening", &mut self.moment, &MOMENTS);
            ui.add(field.icon(Icon::Clock).width(width));
            ui.caption("Days that suit you");
            DateRangePicker::new("Days that suit you", &mut self.days).width(width).show(ui);
        } else {
            ui.caption("When we may call");
            let days = MultiSelect::new("When we may call", &mut self.calls, &WEEK);
            days.hint("Never").width(width).show(ui);
            ui.caption("Phone");
            let short = !self.phone.is_empty() && self.phone.len() < 9;
            let error = if short { "A number has 9 digits after +66" } else { "" };
            let field = TextField::new("Phone", &mut self.phone).prefix("+66").max_length(9);
            ui.add(field.accept(|c| c.is_ascii_digit()).error(error).width(width));
            ui.caption("At the door");
            let field = TextField::new("Such as beware of the dog", &mut self.door);
            ui.add(field.icon(icons::PAW).max_length(60).width(width));
        }
    }

    fn payment(&mut self, ui: &mut Ui, first: bool) {
        let width = ui.available_width();
        if first {
            ui.caption("Code from the message");
            let field = CodeField::new("Code from the message", &mut self.code, 6);
            if ui.add(field).submitted(ui) {
                ui.toast_with(Icon::Check, "The code is right");
            }
            ui.caption("Voucher");
            let field = TextField::new("Up to 8 letters and digits", &mut self.voucher);
            let field = field.accept(|c| c.is_ascii_alphanumeric()).max_length(8);
            ui.add(field.icon(Icon::Tag).width(width));
        } else {
            ui.caption("To pay");
            let mut sum = format!("{}", 350 * self.pots + self.tip);
            let field = TextField::new("To pay", &mut sum).read_only().prefix("฿");
            ui.add(field.suffix("with delivery").width(width));
            ui.caption("For the driver");
            ui.row(|ui| {
                ui.add(DragValue::new("Tip", &mut self.tip).range(0..=200).prefix("฿").width(80.0));
                ui.add(Stepper::new("Tip in steps", &mut self.tip, 0..=200).step(10));
            });
        }
    }

    fn packing(&mut self, ui: &mut Ui, first: bool) {
        if first {
            let banner = Banner::success("Thank you for your order").icon(icons::FLOWER);
            banner.text("We pick the plants tomorrow morning.").show(ui);
        } else {
            ui.row(|ui| {
                ui.add(Spinner::new().diameter(18.0).tint(ui.ctx.theme.accent));
                ui.secondary("Looking for a driver");
            });
            ui.add(Progress::new("Packing", 0.4).width(ui.available_width().min(260.0)));
        }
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

    fn desk(&mut self, ui: &mut Ui) {
        let (notes, misted) = (&mut self.notes, &mut self.misted);
        let title = |t: &Tool| t.name().into();
        DockArea::new("desk").show(ui, &mut self.desk, title, |ui, tool| {
            ui.spacing = 8.0;
            match tool {
                Tool::Orders => ui.scroll(|ui| {
                    let rows = [
                        ["Malee", "3 peonies", "today"],
                        ["Jonas", "Lemongrass", "tomorrow"],
                        ["Priya", "2 calatheas", "Friday"],
                    ];
                    ui.table(&["Who", "What", "When"], &rows);
                }),
                Tool::Notes => {
                    let (width, height) = (ui.available_width(), ui.available_height() - 26.0);
                    // The buttons take 36 points, which a low pane has no room for.
                    let tools = height > 100.0;
                    let rows = (height - if tools { 36.0 } else { 0.0 }) / 18.0;
                    let field = TextField::styled("Notes", notes).rows(rows.max(1.0) as usize);
                    let field = if tools { field } else { field.without_tools() };
                    ui.add(field.width(width));
                }
                Tool::Greenhouse => ui.scroll(|ui| {
                    for (on, name) in misted.iter_mut().zip(["Orchids", "Ferns", "Herbs"]) {
                        ui.toggle(name, on);
                    }
                }),
                Tool::Sales => {
                    let height = (ui.available_height() - 8.0).max(90.0);
                    let sold = [12.0, 18.0, 9.0, 22.0, 31.0, 27.0, 14.0];
                    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                    ui.add(Chart::new("Sales").bars("Plants", &sold).labels(&days).height(height));
                }
            }
        });
    }
}

/// What somebody wrote down already.
fn notes() -> StyledText {
    const TEXT: &str = "Repot the monstera.\nThe basil wants more sun.\nรดน้ำกล้วยไม้ทุกเช้า";
    let part = |words: &str, mark| {
        let start = TEXT.find(words).unwrap_or(0);
        Span::new(start..start + words.len(), mark)
    };
    let marks = [
        part("monstera", Mark::BOLD),
        part("more sun", Mark::ITALIC),
        part("ทุกเช้า", Mark::BOLD.and(Mark::UNDERLINE)),
    ];
    StyledText::with_spans(TEXT, &marks)
}

/// How much of a plant is left, in words and a color.
fn state(p: &Plant) -> (&'static str, Color) {
    match p.left {
        0..=4 => ("Sold out", Color::RED),
        5..=14 => ("Few left", Color::ORANGE),
        _ => ("In stock", Color::GREEN),
    }
}
