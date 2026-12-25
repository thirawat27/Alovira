//! Uses many widgets at once like somebody who hits everything without looking.

mod common;

use std::path::PathBuf;

use alovira_core::context::{Repaint, Viewport};
use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Color, Context, Icon, Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Accordion, Autocomplete, Carousel, ChoiceCards, CodeField, ColorPicker, Column, ComboBox,
    DataGrid, Dock, DockArea, Drawer, FileDrop, GridCell, GridEvent, Heatmap, ListRow, MultiSelect,
    Nesting, NumberField, PageHeader, RangeSlider, Rating, ResponseExt, Sort, Tabs, TagField,
    TextField, ToggleGroup, Tree, Widgets,
};
use common::{Sim, VIEWPORT};

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())].clone()
    }

    fn within(&mut self, size: Vec2) -> Vec2 {
        vec2(self.below(size.x as usize + 1) as f32, self.below(size.y as usize + 1) as f32)
    }

    fn event(&mut self) -> Event {
        // Marks that join, scripts from right to left, and signs of several characters.
        const TEXTS: [&str; 9] = [
            "a",
            "สวัสดี",
            "\u{1F468}\u{200D}\u{1F469}",
            "שלום",
            "e\u{301}\u{302}",
            "\n",
            "long word ",
            "",
            "7",
        ];
        const KEYS: [Key; 12] = [
            Key::Escape,
            Key::Enter,
            Key::Tab,
            Key::Backspace,
            Key::Delete,
            Key::Left,
            Key::Right,
            Key::Up,
            Key::Down,
            Key::Space,
            Key::Char('a'),
            Key::Char('z'),
        ];
        match self.below(20) {
            0..=6 => Event::PointerMoved(self.within(VIEWPORT.size)),
            7..=9 => Event::PointerDown,
            10..=12 => Event::PointerUp,
            13 => Event::SecondaryClick,
            14 => Event::Scroll(self.within(vec2(80.0, 200.0)) - vec2(40.0, 100.0)),
            15 | 16 => Event::Key(self.one(&KEYS)),
            17 => Event::Modifiers(Modifiers {
                shift: self.below(2) == 0,
                command: self.below(3) == 0,
                ..Modifiers::default()
            }),
            18 => Event::Text(self.one(&TEXTS).into()),
            _ => self.one(&[
                Event::PointerLeft,
                Event::Focus(false),
                Event::Focus(true),
                Event::Compose("ก".into(), None),
                Event::Paste("two\nlines".into()),
            ]),
        }
    }

    /// Mostly what a finger does, also in an order that makes no sense.
    fn touch(&mut self) -> Event {
        let what = match self.below(16) {
            0..=2 => Touch::Down,
            3..=9 => Touch::Moved,
            10..=11 => Touch::Up,
            12 => Touch::Canceled,
            _ => return self.event(),
        };
        Event::Touch(what, self.within(VIEWPORT.size))
    }
}

#[derive(Default)]
struct Everything {
    line: String,
    text: String,
    on: bool,
    part: f32,
    choice: usize,
    sheet: bool,
    rows: usize,
    sort: Option<Sort>,
    cell: Option<GridCell>,
    leaf: Option<u32>,
    tags: Vec<String>,
    town: String,
    price: (u32, u32),
    stars: u32,
    page: usize,
    dock: Dock<u32>,
    dose: f64,
    code: String,
    days: Vec<usize>,
    color: Color,
}

fn everything(ui: &mut Ui, s: &mut Everything) {
    ui.scroll(|ui| {
        ui.button("Menu").popover(ui, 220.0, |ui| {
            ui.toggle("Inside", &mut s.on);
            if ui.button("Close").clicked() {
                ui.close_popover();
            }
        });
        s.sheet |= ui.button("Sheet").clicked();
        ui.toggle("On", &mut s.on);
        ui.slider("Part", &mut s.part, 0.0..=1.0);
        ui.segmented(&mut s.choice, &["One", "Two", "Three"]);
        ui.text_field("Line", &mut s.line);
        ui.add(TextField::new("Text", &mut s.text).rows(4));
        ui.menu("More", |ui| s.on |= ui.item("Turn on").clicked);
        ComboBox::new("City", &mut s.page, &["Oslo", "Bangkok", "Berlin"]).show(ui);
        ui.add(Autocomplete::new("Town", &mut s.town, &["ab", "abc", "ก็ได้"]));
        ui.add(TagField::new("Tag", &mut s.tags));
        ui.add(RangeSlider::new("Price", &mut s.price, 0..=10));
        ui.add(Rating::new("Stars", &mut s.stars));
        ui.add(NumberField::new("Dose", &mut s.dose).range(-1.0..=2.0).step(0.25));
        ui.add(CodeField::new("Code", &mut s.code, 4).letters());
        MultiSelect::new("Days", &mut s.days, &["Mo", "Tu", "We"]).show(ui);
        let palette = [Color::RED, Color::WHITE];
        ui.add(ColorPicker::new("Color", &mut s.color).alpha().palette(&palette));
        let short = TextField::new("Short", &mut s.line).max_length(5).error("Wrong");
        ui.add(short.name("Short").prefix("(").suffix(")"));
        ui.pagination(&mut s.page, 12);
        // Whatever is typed is also read as Markdown.
        ui.markdown(format!("# *a* [b](c)\n- {}\n\n{}", s.line, s.text));
        let columns = [Column::new("A").sortable().editable(), Column::new("B").editable()];
        let grid = DataGrid::new("Grid", &columns).sort(s.sort).selected(&mut s.cell).by_cell();
        // Deeper than there is room for.
        let grid = grid.nested(|row| match row % 3 {
            1 => Nesting::leaf(row * row),
            _ => Nesting::branch(row * row, row % 2 == 0),
        });
        // Rows come and go while they are used.
        match grid.height(200.0).show(ui, s.rows, |c| c.row.to_string().into()) {
            Some(GridEvent::Sorted(sort)) => (s.sort, s.rows) = (Some(sort), 3),
            Some(GridEvent::Edited(..)) => s.rows += 7,
            Some(GridEvent::Opened(row)) => s.rows = row,
            Some(GridEvent::Turned(row)) => s.rows = row + 2,
            Some(e) => panic!("an event that this test does not know: {e:?}"),
            None => {}
        }
        Tree::new("Tree").height(120.0).show(ui, &mut s.leaf, |t| {
            t.branch(0, Icon::Folder, "a", |t| {
                t.branch(1, Icon::Folder, "b", |t| t.leaf(2, Icon::Code, "c"));
            });
        });
    });
    let area = rect(420.0, 0.0, 380.0, 300.0);
    ui.at(Id::new("dock"), area, |ui| {
        let title = |t: &u32| t.to_string().into();
        DockArea::new("dock").show(ui, &mut s.dock, title, |ui, t| _ = ui.label(t.to_string()));
    });
    ui.sheet("sheet", &mut s.sheet, vec2(300.0, 200.0), |ui| {
        ui.label("Over everything");
    });
}

/// The pieces that a page is put together from.
#[derive(Clone, Debug, Default, PartialEq)]
struct Pieces {
    tab: usize,
    open: Option<usize>,
    page: usize,
    card: usize,
    marks: [bool; 3],
    clicks: u32,
    drawer: bool,
    line: String,
    order: Vec<u32>,
    files: Vec<PathBuf>,
}

fn new_pieces() -> Pieces {
    Pieces { order: (0..5).collect(), ..Pieces::default() }
}

fn pieces(ui: &mut Ui, s: &mut Pieces) {
    ui.scroll(|ui| {
        PageHeader::new("Head").text("Words").show(ui, |ui| {
            s.clicks += u32::from(ui.button("Go").clicked());
        });
        ui.add(Tabs::new(&mut s.tab).tab("One").count(3).tab("Two"));
        Accordion::new(&mut s.open).show(ui, &["A", "B"], |ui, _| {
            ui.text_field("Line", &mut s.line);
        });
        Carousel::new("Pages", &mut s.page, 4).height(90.0).show(ui, |ui, i| {
            s.clicks += u32::from(ui.button(format!("Page {i}")).clicked());
        });
        ui.add(ChoiceCards::new(&mut s.card).card("C", "x").card("D", "y").card("E", "z"));
        let marks = [(Icon::Star, "Star"), (Icon::Sun, "Sun"), (Icon::Moon, "Moon")];
        ui.add(ToggleGroup::new(&mut s.marks, &marks));
        s.drawer |= ui.button("Drawer").clicked();
        FileDrop::new("Files").show(ui, &mut s.files);
        ui.add(Heatmap::new("Heat", &[1.0, 2.0, 3.0, 4.0], 2));
        ui.copyable("copy");
        ui.reorder("order", &mut s.order, |ui, i| _ = ui.add(ListRow::new(i.to_string())));
    });
    Drawer::new("Side", &mut s.drawer).show(ui, |ui| ui.text_field("Inside", &mut s.line));
}

#[test]
fn random_input_breaks_no_page() {
    for seed in 1..=6_u64 {
        let mut dice = Dice(seed.wrapping_mul(0xD1B5_4A32_D192_ED03));
        let mut s = Sim::start(Context::default(), 0, new_pieces(), pieces);
        for _ in 0..1500 {
            let events = (0..dice.below(4)).map(|_| match dice.below(30) {
                0 => Event::FileDropped("a/b.png".into()),
                1..=10 => dice.touch(),
                _ => dice.event(),
            });
            let events: Vec<_> = events.collect();
            s.frame(events);
            let Pieces { tab, page, card, open, order, .. } = &s.state;
            let mut order = order.clone();
            order.sort_unstable();
            assert_eq!(order, [0, 1, 2, 3, 4], "seed {seed}");
            assert!(
                *tab < 2 && *page < 4 && *card < 3 && open.is_none_or(|i| i < 2),
                "seed {seed}"
            );
        }
        s.frame([Event::Touch(Touch::Canceled, Vec2::ZERO)]);
        s.frame([Event::PointerUp, Event::PointerLeft, Event::Focus(false)]);
        s.idle(300);
        assert_ne!(s.out.repaint, Repaint::Now, "seed {seed}");
    }
}

/// Keys of a fast hand, or of a slow frame, do the same as keys with time between them.
#[test]
fn keys_that_come_at_once_do_what_they_do_one_by_one() {
    const KEYS: [Key; 9] = [
        Key::Tab,
        Key::Tab,
        Key::Enter,
        Key::Space,
        Key::Left,
        Key::Right,
        Key::Down,
        Key::Escape,
        Key::Backspace,
    ];
    for seed in 1..=40_u64 {
        let mut dice = Dice(seed.wrapping_mul(0xA076_1D64_78BD_642F));
        let before = dice.below(22);
        let keys: Vec<_> = (0..2 + dice.below(4)).map(|_| Event::Key(dice.one(&KEYS))).collect();
        let play = |together: bool| {
            let mut s = Sim::start(Context::default(), 2, new_pieces(), pieces);
            for _ in 0..before {
                s.frame([Event::Key(Key::Tab)]);
                s.idle(1);
            }
            s.idle(60);
            if together {
                s.frame(keys.clone());
            } else {
                for key in &keys {
                    s.frame([key.clone()]);
                    s.idle(60);
                }
            }
            s.idle(60);
            s.state
        };
        assert_eq!(play(true), play(false), "{before} Tabs, then {keys:?}");
    }
}

#[test]
fn random_input_breaks_nothing_and_comes_to_rest() {
    hit_everything(Dice::event);
}

#[test]
fn a_random_finger_breaks_nothing_and_comes_to_rest() {
    hit_everything(Dice::touch);
}

#[test]
fn a_window_of_any_size_breaks_nothing() {
    const NAN: f32 = f32::NAN;
    const INFINITY: f32 = f32::INFINITY;
    let sizes = [(0.0, 0.0), (-5.0, 3.0), (NAN, 100.0), (300.0, INFINITY), (1.0, 1.0), (1e9, 1e9)];
    let scales = [0.0, -1.0, NAN, INFINITY, 1e-6, 1e9];
    let odd = sizes.map(|(x, y)| Viewport::new(vec2(x, y), VIEWPORT.pixels_per_point));
    let odd = odd.into_iter().chain(scales.map(|s| Viewport::new(VIEWPORT.size, s)));
    for view in odd {
        let mut s = Sim::start(Context::default(), 0, new_everything(), everything);
        s.view = view;
        s.click(vec2(40.0, 40.0));
        s.idle(5);
        s.view = VIEWPORT;
        s.idle(120);
        for d in &s.out.draws.draws {
            let what = format!("{d:?}");
            assert!(!what.contains("NaN") && !what.contains("inf"), "after {view:?}: {what}");
        }
    }
}

fn new_everything() -> Everything {
    let dock = Dock::beside(0.5, Dock::tabs([0, 1]), Dock::tabs([2, 3]));
    Everything { rows: 40, dock, ..Everything::default() }
}

fn hit_everything(event: fn(&mut Dice) -> Event) {
    for seed in 1..=6_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut s = Sim::start(Context::default(), 0, new_everything(), everything);
        for _ in 0..1500 {
            let events: Vec<_> = (0..dice.below(4)).map(|_| event(&mut dice)).collect();
            s.frame(events);
            let part = s.state.part;
            assert!((0.0..=1.0).contains(&part) && s.state.choice < 3, "seed {seed}");
            let (low, high) = s.state.price;
            assert!(low <= high && high <= 10 && s.state.stars <= 5, "seed {seed}");
            assert!((-1.0..=2.0).contains(&s.state.dose), "seed {seed}");
            assert!(s.state.code.len() <= 4 && s.state.days.is_sorted(), "seed {seed}");
            let Color { r, g, b, a } = s.state.color;
            assert!([r, g, b, a].iter().all(|v| (0.0..=1.0).contains(v)), "seed {seed}");
            let mut tabs: Vec<_> = s.state.dock.iter().copied().collect();
            tabs.sort_unstable();
            assert_eq!(tabs, [0, 1, 2, 3], "seed {seed}");
        }
        s.frame([Event::Touch(Touch::Canceled, Vec2::ZERO)]);
        s.frame([Event::PointerUp, Event::PointerLeft, Event::Focus(false)]);
        s.idle(300);
        // A blinking caret may ask for a frame later, but nothing keeps moving.
        assert_ne!(s.out.repaint, Repaint::Now, "seed {seed}");
    }
}
