//! Uses many widgets at once like somebody who hits everything without looking.

mod common;

use std::path::PathBuf;
use std::time::Duration;

use alovira_core::context::{Repaint, Viewport};
use alovira_core::input::{Event, Key, Modifiers, Touch};
use alovira_core::{Color, Context, Icon, Id, Ui, Vec2, rect, vec2};
use alovira_widgets::{
    Accordion, Answer, Approval, Autocomplete, Board, Breakdown, Carousel, Cells, ChatInput,
    ChatList, Checklist, ChoiceCards, CodeBlock, CodeField, ColorPicker, Column, ComboBox, Compare,
    Countdown, CurveEditor, DataGrid, Date, DiffView, Dock, DockArea, Drawer, EmojiPicker,
    FileDrop, FontPicker, Gantt, GradientEditor, GridCell, GridEvent, Heatmap, IconPicker,
    JsonView, Knob, ListRow, LogLevel, LogView, MentionField, MonthView, MultiSelect, NavFrame,
    Nesting, NumberField, NumberPad, PageHeader, PlayerBar, Poll, QuarterPicker, Question,
    Questionnaire, RangeSlider, Rating, ResponseExt, Ribbon, Shortcut, ShortcutField, SignaturePad,
    Sort, SpeedDial, Spreadsheet, Sunburst, Tabs, TagField, Terminal, TerminalView, TextField,
    Time, ToggleGroup, Toolbar, Tour, TransferList, Tree, TreeSelect, Treemap, Waveform, WeekClick,
    WeekPicker, WeekView, Widgets,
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

/// What a page for plans and tools keeps.
#[derive(Default)]
struct Shed {
    /// How many days after the first one of 1970.
    day: i64,
    heat: f32,
    heard: f32,
    line: f32,
    taken: Vec<usize>,
    signature: Vec<Vec<Vec2>>,
    tour: Option<usize>,
    events: Vec<(Date, Time)>,
}

const GEAR: [&str; 4] = ["Rope", "Vest", "Paddle", "Lamp"];

fn shed(ui: &mut Ui, s: &mut Shed) {
    let mut first = alovira_core::Rect::ZERO;
    ui.scroll(|ui| {
        let start = ui.button("Show me around");
        first = start.rect;
        if start.clicked() {
            s.tour = Some(0);
        }
        start.hover_card(ui, 200.0, |ui| ui.button("Inside"));
        let mut day = Date::from_days(s.day);
        let month = MonthView::new("Month", &mut day);
        ui.add(s.events.iter().fold(month, |m, (day, _)| m.mark(*day, "Trip")));
        s.day = day.days();
        let week = WeekView::new("Week", day).height(200.0);
        let end = Time::new(23, 59).unwrap_or_default();
        let week = s.events.iter().fold(week, |w, (day, at)| w.event("Trip", *day, *at, end));
        match week.show(ui) {
            Some(WeekClick::Free(day, at)) => s.events.push((day, at)),
            Some(WeekClick::Event(i)) => _ = s.events.remove(i),
            _ => {}
        }
        ui.add(Knob::new("Heat", &mut s.heat, -1.0..=2.0).step(0.25));
        ui.add(Waveform::new("Voice", &[0.1, 0.9, 0.4], &mut s.heard));
        Compare::new("Boat", &mut s.line).height(80.0).show(ui, |ui, _| _ = ui.label("Boat"));
        TransferList::new(&GEAR, &mut s.taken).height(90.0).show(ui);
        ui.add(CodeBlock::new("one\ntwo\nthree").title("a.rs").numbers().mark(2..=9).height(40.0));
        ui.add(SignaturePad::new("Name", &mut s.signature));
        ui.add(Countdown::new("Race", Duration::from_secs(90)).paused(true));
        ui.add(Breakdown::new("Boats").part("Out", s.heat).part("In", 1.0).ring(60.0));
    });
    let tour = Tour::new(&mut s.tour).stop(first, "One", "Text");
    tour.stop(alovira_core::Rect::ZERO, "Two", "Text").show(ui);
}

#[test]
fn random_input_breaks_no_plans_and_tools() {
    for seed in 1..=6_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x8EBC_6AF0_9C88_C6E3));
        // Also at both ends of what a calendar knows.
        let day = [0, Date::MIN.days(), Date::MAX.days()][seed as usize % 3];
        let start = Shed { day, ..Shed::default() };
        let mut s = Sim::start(Context::default(), 0, start, shed);
        for _ in 0..1500 {
            let events = (0..dice.below(4)).map(|_| match dice.below(30) {
                0..=9 => dice.touch(),
                _ => dice.event(),
            });
            let events: Vec<_> = events.collect();
            s.frame(events);
            let Shed { heat, heard, line, taken, signature, .. } = &s.state;
            assert!((-1.0..=2.0).contains(heat), "seed {seed}: {heat}");
            let parts = [heard, line].map(|part| (0.0..=1.0).contains(part));
            assert_eq!(parts, [true; 2], "seed {seed}: {heard} {line}");
            let mut once = taken.clone();
            once.sort_unstable();
            once.dedup();
            assert!(once.len() == taken.len() && once.iter().all(|i| *i < GEAR.len()));
            assert!(signature.iter().flatten().all(|p| p.x.is_finite() && p.y.is_finite()));
        }
        s.frame([Event::Touch(Touch::Canceled, Vec2::ZERO)]);
        s.frame([Event::PointerUp, Event::PointerLeft, Event::Focus(false)]);
        s.idle(300);
        assert_ne!(s.out.repaint, Repaint::Now, "seed {seed}");
    }
}

/// What a page for work and design keeps.
#[derive(Default)]
struct Yard {
    lists: [Vec<u8>; 3],
    packing: Vec<(String, bool)>,
    vote: Option<usize>,
    amount: String,
    keys: Option<Shortcut>,
    font: Option<String>,
    icon: Option<Icon>,
    playing: bool,
    at: f32,
    curve: [f32; 4],
    colors: Vec<(f32, Color)>,
    log: Vec<(LogLevel, String)>,
    open: usize,
    clicks: usize,
}

fn yard(ui: &mut Ui, s: &mut Yard) {
    const PAGES: [(Icon, &str); 3] =
        [(Icon::Home, "Home"), (Icon::Star, "Star"), (Icon::Mail, "Mail")];
    let Yard { lists, open, clicks, .. } = s;
    let r = NavFrame::new(open, &PAGES).show(ui, |ui, page| {
        ui.scroll(|ui| match page {
            0 => {
                let board = Board::new("Work", &["A", "B", "C"]).height(200.0);
                board.show(ui, lists, |ui, n| _ = ui.label(n.to_string()));
                Checklist::new("Packing", &mut s.packing).show(ui);
                ui.add(Poll::new("Where?", &mut s.vote).answer("Pier", 1).answer("Café", 0));
                ui.add(NumberPad::new("Amount", &mut s.amount).decimals(2).max_length(6));
                ui.add(ShortcutField::new("Keys", &mut s.keys));
            }
            1 => {
                ui.add(FontPicker::new("Font", &mut s.font));
                let mut icon = s.icon.unwrap_or(Icon::Star);
                ui.add(IconPicker::new("Icon", &mut icon, &PAGES.map(|(icon, name)| (name, icon))));
                s.icon = Some(icon);
                ui.add(CurveEditor::new("Curve", &mut s.curve));
                ui.add(GradientEditor::new("Sky", &mut s.colors));
                let map = Treemap::new("Map").part("One", 3.0).part("Two", 1.0).height(80.0);
                *clicks += map.show(ui).map_or(0, |i| i + 1);
            }
            _ => {
                let bar = PlayerBar::new("Song", &mut s.playing, &mut s.at, 90.0);
                if let Some(event) = bar.skips(true, true).show(ui) {
                    s.log.push((LogLevel::Info, format!("{event:?}")));
                }
                LogView::new("Log", &s.log).height(90.0).show(ui);
                let first = Date::from_days(20_000);
                let plan = Gantt::new("Plan").task("One", first, first.add_days(60));
                *clicks += plan.show(ui).map_or(0, |i| i + 1);
                ui.add(DiffView::new("a\nb\nc", s.amount.as_str()));
            }
        });
    });
    *clicks += usize::from(r.changed);
    let dial = SpeedDial::new("New", Icon::Plus).action(Icon::Mail, "Letter");
    *clicks += dial.action(Icon::Folder, "Folder").show(ui).map_or(0, |i| i + 1);
}

#[test]
fn random_input_breaks_no_work_and_design() {
    for seed in 1..=6_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9FB2_1C65_1E98_DF25));
        let start = Yard {
            lists: [vec![1, 2, 3], vec![4], vec![]],
            packing: vec![("Rope".into(), false), ("Vest".into(), true)],
            colors: vec![(0.0, Color::BLACK), (1.0, Color::WHITE)],
            open: seed as usize % 3,
            ..Yard::default()
        };
        let mut s = Sim::start(Context::default(), 0, start, yard);
        for _ in 0..1500 {
            let events = (0..dice.below(4)).map(|_| match dice.below(30) {
                0..=9 => dice.touch(),
                _ => dice.event(),
            });
            let events: Vec<_> = events.collect();
            s.frame(events);
            let y = &s.state;
            let mut cards = y.lists.concat();
            cards.sort_unstable();
            assert_eq!(cards, [1, 2, 3, 4], "seed {seed}: no card is lost");
            assert!(y.vote.is_none_or(|v| v < 2) && y.open < 3, "seed {seed}");
            assert!(y.amount.is_empty() || y.amount.parse::<f64>().is_ok(), "{:?}", y.amount);
            assert!((0.0..=90.0).contains(&y.at) && y.curve.iter().all(|v| v.is_finite()));
            assert!(y.colors.len() >= 2 && y.colors.iter().all(|c| (0.0..=1.0).contains(&c.0)));
        }
        s.frame([Event::Touch(Touch::Canceled, Vec2::ZERO)]);
        s.frame([Event::PointerUp, Event::PointerLeft, Event::Focus(false)]);
        s.idle(300);
        assert_ne!(s.out.repaint, Repaint::Now, "seed {seed}");
    }
}

/// What a page keeps where people talk, choose and count.
struct Office {
    answers: Vec<Answer>,
    text: String,
    group: Option<u8>,
    day: Date,
    terminal: Terminal,
    cells: Cells,
    page: usize,
    count: usize,
}

fn office(ui: &mut Ui, s: &mut Office) {
    ui.scroll(|ui| match s.count % 4 {
        0 => {
            ChatList::new("Talk").height(120.0).show(ui, |ui| ui.label(&s.text));
            _ = ChatInput::new("Ask", &mut s.text).show(ui);
            _ = Approval::new("Delete it?").show(ui);
            ui.add(MentionField::new("Comment", &mut s.text, &["Ada", "Grace"]));
            if let Some(emoji) = EmojiPicker::new("Emoji").show(ui) {
                s.text.push_str(emoji);
            }
        }
        1 => {
            let questions = [Question::one("How?", &["Bus", "Car"]), Question::words("What?")];
            Questionnaire::new("Visit", &questions, &mut s.answers).show(ui);
            TreeSelect::new("Group", "Choose", &mut s.group).show(ui, |t| {
                t.branch(1, Icon::Folder, "Fruit", |t| {
                    t.leaf(2, Icon::Leaf, "Apple");
                });
            });
            ui.add(WeekPicker::new("Week", &mut s.day));
            ui.add(QuarterPicker::new("Quarter", &mut s.day));
        }
        2 => {
            _ = JsonView::new("Data", r#"{"a": [1, {"b": null}]}"#).height(120.0).show(ui);
            let typed = TerminalView::new("Shell", &mut s.terminal).height(120.0).show(ui);
            s.terminal.write(&typed);
            _ = Sunburst::new("Costs").part(0, "Rent", 3.0).part(0, "Food", 1.0).show(ui);
        }
        _ => {
            let tools = Ribbon::new("Tools", &mut s.page).tab("Home").group("Change");
            let tools = tools.large(1, Icon::Undo, "Undo").small(2, Icon::Redo, "Redo");
            match tools.tab("View").small(3, Icon::Star, "Next").show(ui) {
                Some(1) => _ = s.cells.undo(),
                Some(2) => _ = s.cells.redo(),
                _ => {}
            }
            Spreadsheet::new("Costs", &mut s.cells).height(260.0).show(ui);
        }
    });
    let bar = Toolbar::new("Pages").item(Icon::Plus, "Turn").separator().item(Icon::Star, "Stay");
    s.count += usize::from(bar.show(ui) == Some(0));
}

#[test]
fn random_input_breaks_no_office() {
    for seed in 1..=8_u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9FB2_1C65_1E98_DF25));
        let at = |name| Cells::cell(name).unwrap();
        let start = Office {
            answers: Vec::new(),
            text: "Hello @A".into(),
            group: None,
            day: Date::from_days(20_000),
            terminal: Terminal::new(),
            cells: Cells::with(30, 6, [(at("A1"), "2"), (at("B2"), "=SUM(A1:A9)")]),
            page: 0,
            count: seed as usize,
        };
        let mut s = Sim::start(Context::default(), 0, start, office);
        for _ in 0..1200 {
            let events = (0..dice.below(4)).map(|_| match dice.below(30) {
                0..=9 => dice.touch(),
                10 => Event::Paste("=A1*2\t7\n=B$1".into()),
                _ => dice.event(),
            });
            let events: Vec<_> = events.collect();
            s.frame(events);
            let cells = &s.state.cells;
            assert!(cells.written().all(|(c, _)| c.row < 30 && c.column < 6), "seed {seed}");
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
