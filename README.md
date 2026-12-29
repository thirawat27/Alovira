<p align="center">
  <img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/logo/alovira-mark.svg" width="300" alt="Alovira logo">
</p>

<h1 align="center">Alovira</h1>

<p align="center">
  <strong>A Rust UI framework for desktop apps, with glass that really bends light, spring motion, text in any script, and a whole app in one plain function.</strong>
</p>

<p align="center">
  <a href="https://github.com/thirawat27/Alovira/actions/workflows/ci.yml"><img src="https://github.com/thirawat27/Alovira/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/thirawat27/Alovira/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-0f9a6c" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/rust-1.92%2B-0f9a6c" alt="Rust 1.92 or newer">
</p>

![Records fly from the shelf to the player in an app made with Alovira](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/records.webp)

Alovira is a library you add to a Rust project. It draws everything on the graphics card. Its
glass refracts, blurs and tints what lies behind it, live, at the frame rate of your screen. You
describe the window in one function, and Alovira takes care of layout, motion, text, tables, forms,
dialogs, dragging, touch and screen readers.

- **Real glass.** Refraction, color fringes, blur, light on the rim, and a shadow that follows
  the backdrop. Small glass turns light or dark with what is behind it.
- **Other materials too.** Paper, rubber, acrylic, hologram foil, ceramic and fabric, for every
  widget, in light and dark.
- **Made for work.** Tables for any number of rows with cells to write into, trees, charts,
  calendars, fields that suggest words, and panes that are arranged by dragging their tabs.
- **Text with styles.** A field with bold, italic and code, and pages made with Markdown.
- **It floats.** Windows inside of the window that resize and snap, and small pieces that float
  on the desktop.
- **At home on the desktop.** Several windows, and if you ask for them, the file dialogs, tray icon
  and messages of the system.
- **Touch.** A finger scrolls, throws, drags and opens menus.
- **Fits into your game.** Draw it inside of a program that has its own wgpu, and its glass
  bends the picture of that program.
- **Springs everywhere.** Every motion can be interrupted and keeps its speed.
- **Lists that move.** What is new makes room, what is gone fades, and the rest glides.
- **Asleep when nothing moves.** A window that rests draws no frames.
- **Text in every script.** Shaping, emoji, input methods, and shortcuts that work on keyboards
  without Latin letters. Any font, for one word or for everything.
- **Fits every width.** Columns stack, tiles line up anew and the navigation moves to the bottom
  when the window gets narrow.
- **Accessible.** Screen readers see the widgets, and the Tab key reaches them.
- **Testable.** Run a program without a window, send it input and take pictures.
- **Safe.** No `unsafe` code in any of its crates.

## In motion

A tour of the showcase, 41 seconds at 60 frames per second:

![A tour through music, messages, photos, tasks, settings and glass](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/tour.webp)

And its parts from close by:

| | |
|---|---|
| ![Pulling the glass mark along the dock](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dock.webp) | ![A button splits into three drops and back](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/share.webp) |
| ![A slider and a switch change a picture](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/controls.webp) | ![Glass drops bend what lies behind them](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/drops.webp) |
| ![A note is moved, resized, written and folded](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/windows.webp) | ![The whole window changes its material](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/materials.webp) |
| ![Songs line up, one is taken out, and the next one plays](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/queue.webp) | ![Icons are found by their name, and one is copied](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/icons.webp) |

Tables, forms and tools for work:

| | |
|---|---|
| ![A table is sorted, and a name in it is written anew](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/table.webp) | ![A form that finds places and suggests words](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/form.webp) |
| ![Words turn bold, and a line of code is added](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/writing.webp) | ![Panes are dragged to other places](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/panes.webp) |
| ![A banner is closed and filters are chosen](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/status.webp) | ![The inspector tells what the pointer is on](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/inspector.webp) |
| ![A finger throws a page made with Markdown](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/guide.webp) | ![The first and the last day are chosen in a calendar](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dates.webp) |

Cards that move between lists, and a timer that opens from a bubble:

![Dragging cards on a board](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/board.webp)

## Contents

[In motion](#in-motion) ·
[Install](#install) ·
[First program](#first-program) ·
[How it works](#how-it-works) ·
[Layout](#layout) ·
[Widgets](#widgets) ·
[Dialogs and menus](#dialogs-and-menus) ·
[Floating](#floating) ·
[Lists and dragging](#lists-and-dragging) ·
[Motion](#motion) ·
[Look and theme](#look-and-theme) ·
[Icons](#icons) ·
[Images](#images) ·
[Inside of a game](#inside-of-a-game) ·
[Keyboard](#keyboard) ·
[Touch](#touch) ·
[Background work](#background-work) ·
[Own widgets](#own-widgets) ·
[Window and icon](#window-and-icon) ·
[More of the desktop](#more-of-the-desktop) ·
[Testing](#testing) ·
[Showcase](#showcase) ·
[Troubleshooting](#troubleshooting) ·
[Versions](#versions) ·
[Contributing](#contributing)

## Install

```sh
cargo add alovira
```

To follow the development, put this into your `Cargo.toml` instead. The
[changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) tells what is new there:

```toml
[dependencies]
alovira = { git = "https://github.com/thirawat27/Alovira" }
```

| | |
|---|---|
| Rust | 1.92 or newer |
| Windows | Windows 11, where Alovira is developed and used |
| macOS and Linux | Machines test every change on both, also with a real window, but nobody has used it there yet |
| Graphics | A card with Vulkan, Metal or DirectX 12 |

Debug builds of the graphics and text libraries are slow. These lines in your `Cargo.toml` make
only your own code compile without optimization:

```toml
[profile.dev.package."*"]
opt-level = 3
```

These make the finished program about a fifth smaller. It takes longer to build, and `abort` means
that a panic ends the program at once, also when it happens on another thread:

```toml
[profile.release]
lto = "thin"
codegen-units = 4
panic = "abort"
```

## First program

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let mut name = String::new();
    let mut volume = 0.6;
    alovira::run("Hello", move |ui| {
        ui.padded(24.0, |ui| {
            ui.heading("Hello");
            ui.text_field("Your name", &mut name);
            ui.slider("Volume", &mut volume, 0.0..=1.0);
            if ui.prominent_button("Greet").clicked() {
                ui.toast(format!("Nice to meet you, {name}"));
            }
        });
    })
}
```

Start it with `cargo run`. The function runs again for every frame, so what you see always
matches your data.

## How it works

There are three ideas to know.

**1. Your data is the state.** A widget gets a `&mut` to a value and changes it. There are no
messages, no callbacks and no widget objects to keep.

**2. A widget returns a `Response`.** It tells what happened in this frame:

| | |
|---|---|
| `clicked()` | It was clicked, also with the keyboard or by a screen reader |
| `changed()` | Its value changed |
| `hovered()` | The pointer is over it |
| `.double_clicked` `.secondary_clicked` | Other clicks |
| `.held` `.delta` | It is being dragged, and how far in this frame |
| `.rect` | Where it is |

**3. Widgets are known by their label and place.** That is how an animation finds its widget
again in the next frame. Give the items of a list a key, so they keep their state when the list
changes:

```rust
use alovira::prelude::*;

fn files(ui: &mut Ui, files: &mut Vec<String>) {
    let mut gone = None;
    for (i, file) in files.iter().enumerate() {
        ui.keyed(file, |ui| {
            ui.row(|ui| {
                ui.label(file);
                if ui.button("Remove").clicked() {
                    gone = Some(i);
                }
            });
        });
    }
    if let Some(i) = gone {
        files.remove(i);
    }
}
```

Larger programs keep their state in a struct and implement `Program`. Split the window into as
many methods as you like:

```rust,no_run
use alovira::prelude::*;

#[derive(Default)]
struct Notes {
    text: String,
    saved: bool,
}

impl Program for Notes {
    fn ui(&mut self, ui: &mut Ui) {
        ui.padded(20.0, |ui| {
            if ui.add(TextField::new("Write something", &mut self.text).rows(8)).changed() {
                self.saved = false;
            }
            self.status(ui);
        });
    }
}

impl Notes {
    fn status(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            self.saved |= ui.button("Save").clicked();
            ui.secondary(if self.saved { "Saved" } else { "Not saved" });
        });
    }
}

fn main() -> Result<(), Error> {
    App::new("Notes").size(640.0, 420.0).run_program(Notes::default())
}
```

## Layout

Widgets go below each other until you say otherwise. All lengths are points, which the scale of
the screen turns into pixels.

| | |
|---|---|
| `ui.row(…)` | Side by side. `row_centered` and `row_right` choose the place |
| `ui.column(width, …)` | Below each other in a fixed width, for example inside of a row |
| `ui.grid(columns, gap, …)` | Equal columns. The code runs once per column |
| `ui.columns(&[…], …)` | Columns that are `Length::Fixed`, as wide as their contents with `Length::Fit`, or share the rest with `Length::Fill`. `ui.rows` does it for heights |
| `ui.padded(space, …)` | Space around: `16.0`, `(left_right, top_bottom)` or `Insets` |
| `ui.centered(max_width, …)` | A column in the middle that does not get too wide |
| `ui.at(id, rect, …)` | Any rectangle of the window |
| `ui.scroll(…)` | What does not fit scrolls |
| `ui.flow(count, …)` | Side by side, and on in the next line where there is no more room. The code runs once per item |
| `ui.list(…)` `ui.reveal(…)` | What comes and goes makes room with motion, see [Motion](#motion) |
| `ui.transformed(…)` | Turned, scaled or moved, see [Motion](#motion) |
| `ui.space(8.0)` | More space before the next widget |
| `ui.spacing = 14.0` | The gap between widgets, until the region ends |
| `ui.stacking(&[…], …)` | Like `ui.columns`, and below each other where the region is narrow |
| `ui.tiles(180.0, count, …)` | As many of the same width side by side as fit, each at least that wide |
| `ui.room()` | Whether the region is `Room::Narrow`, `Medium` or `Wide`, see [Layouts that adapt](#layouts-that-adapt) |
| `ui.available_width()` | What is left, in points |

```rust
use alovira::prelude::*;

fn page(ui: &mut Ui) {
    ui.padded(24.0, |ui| {
        ui.row(|ui| {
            ui.heading("Reports");
            ui.row_right(|ui| ui.button("Export"));
        });
        ui.grid(3, 16.0, |ui, column| {
            ui.section(format!("Part {}", column + 1), |ui| ui.label("Text wraps by itself."));
        });
        // The side stays 220 points wide, and the page gets the rest.
        ui.columns(&[Length::Fixed(220.0), Length::Fill(1.0)], |ui, column| {
            ui.label(if column == 0 { "Side" } else { "Page" });
        });
    });
}
```

### Layouts that adapt

A `NavFrame` puts the pages of a program into a frame. Where there is room, their names are in a list at the
side. With less room only their icons are left, and in a narrow window they are a bar at the lower edge:

```rust
use alovira::prelude::*;

const PAGES: [(Icon, &str); 3] =
    [(Icon::Home, "Home"), (Icon::Photo, "Photos"), (Icon::Gear, "Settings")];

fn program(ui: &mut Ui, page: &mut usize, photos: &[String]) {
    NavFrame::new(page, &PAGES).show(ui, |ui, page| {
        ui.heading(PAGES[page].1);
        // Beside each other, and below each other in a narrow window.
        ui.stacking(&[Length::Fixed(220.0), Length::Fill(1.0)], |ui, column| {
            ui.label(if column == 0 { "Side" } else { "Page" });
        });
        // As many in a row as fit when each has 160 points or more.
        ui.tiles(160.0, photos.len(), |ui, i| _ = ui.label(&photos[i]));
        // Anything else.
        let space = ui.room().pick(8.0, 16.0, 32.0);
        ui.space(space);
    });
}
```

`ui.room()` counts the region it is asked in and not the window, so the same code fits into a dialog too. A
region is narrow below 600 points and wide from 960. `theme.breakpoints` changes both for the whole window,
`ui.stacking_below(500.0, …)` has a width of its own, and `NavFrame::style` keeps one of the three looks.

## Widgets

Every widget has a short method. Where you need more options, build it and pass it to `ui.add`.

| Short | With options |
|---|---|
| `label` `strong` `secondary` `caption` `heading` `subheading` | `ui.text(text, &style, color)` |
| `markdown` | `RichText::new("Press ").code("Ctrl+K").bold(" now")`, see [Text with styles](#text-with-styles) |
| `text_button` `hyperlink(text, url)` | |
| `copyable(text)` `keys(&["Ctrl", "K"])` | a text that a click copies, and a shortcut |
| `button` `prominent_button` `icon_button` | `Button::new("Save").icon(Icon::Check).tint(Color::TEAL).small()` |
| `button_group` `split_button` | |
| `slider` | `Slider::new("Size", &mut v, 0.0..=10.0).step(0.5).width(200.0)` |
| `stepper` | `Stepper::new("Minutes", &mut v, 0..=60).step(15)` |
| | `DragValue::new("Width", &mut v).range(0.0..=100.0).decimals(1).suffix(" mm")` |
| | `NumberField::new("Dose", &mut v).range(0.0..=2.0).step(0.25).suffix("ml")`, a number that is typed |
| `toggle` `checkbox` `radio` | `Toggle::new("Wi-Fi", &mut on).tint(Color::BLUE).hide_label()` |
| `segmented` | `Segmented::new(&mut index, &["Day", "Week"]).fit()` |
| `combo` `combo_sized` | |
| `color_picker` | `ColorPicker::new("Color", &mut color).palette(&colors).hex_field().alpha()` |
| | `ComboBox::new("City", &mut index, &cities).show(ui)`, a long list that is searched by typing |
| | `MultiSelect::new("Days", &mut indices, &days).hint("No day yet").show(ui)`, any number of options |
| | `Autocomplete::new("City", &mut text, &cities)`, a field that suggests how to go on |
| | `RangeSlider::new("Price", &mut (low, high), 0..=100).step(5)` |
| `chip` | `Chip::new("Travel").icon(Icon::Heart).selected(on).removable()` |
| | `TagField::new("Add a tag", &mut tags)`, `Rating::new("Taste", &mut stars)` |
| `text_field` `search_field` | `TextField::new("Password", &mut text).password()`, `.rows(4)`, `.icon(…)` |
| | `TextField::new("Phone", &mut text).prefix("+66").accept(…).max_length(9).error("Too short")` |
| | `CodeField::new("Code", &mut code, 6)`, a box for each digit |
| | `ChoiceCards::new(&mut index).card("By post", "Two days").icon(Icon::Mail).note("฿40")`, one of a few large cards |
| | `ToggleGroup::new(&mut on, &[(Icon::Sun, "Sunny"), (Icon::Cloud, "Rainy")])`, buttons that stay down, each on its own |
| | `TransferList::new(&items, &mut chosen).titles("Left out", "Shown").show(ui)`, two lists between which items move |
| | `Knob::new("Heat", &mut v, 0.0..=100.0).step(1.0).diameter(56.0)`, a dial to turn |
| | `NumberPad::new("Amount", &mut text).decimals(2)`, large digits for fingers |
| | `ShortcutField::new("Search", &mut shortcut)`, takes the keys that are pressed. `shortcut.is_pressed(ui)` asks for them later |
| | `StrengthMeter::new("Strength", &password)`, how hard a password is to guess |
| | `FontPicker::new("Font", &mut name)`, all installed fonts, each written in itself |
| | `IconPicker::new("Icon", &mut icon, icons::ALL)`, icons that are found by their name |
| | `GradientEditor::new("Colors", &mut stops)`, `CurveEditor::new("Motion", &mut curve)`, colors that run into each other, and how a motion speeds up and slows down |
| | `Checklist::new("Packing", &mut items).show(ui)`, a list to tick off and add to |
| | `Poll::new("Which day?", &mut mine).answer("Monday", 12).answer("Friday", 31)`, one answer, and what others chose |
| | `SignaturePad::new("Signature", &mut lines).hint("Sign here")`, a field to write in by hand |
| | `Tabs::new(&mut index).tab("Open").icon(Icon::Mail).count(3).tab("Done")`, the tabs of a page |
| | `PageHeader::new("Members").text("Since 1998").show(ui, …)`, a title with buttons at its end |
| `nav_list` `tab_bar` | `TabBar::new(&mut index, &tabs).center(point).show(ui)` |
| | `NavFrame::new(&mut page, &pages).show(ui, …)`, see [Layouts that adapt](#layouts-that-adapt) |
| | `SpeedDial::new("New", Icon::Plus).action(Icon::Mail, "Letter").show(ui)`, a round button in the corner that opens more |
| `breadcrumbs` `pagination` `steps` | |
| `badge` `skeleton` | `Badge::new("Late").icon(Icon::Clock).tint(Color::RED).solid()` |
| | `Avatar::new("Ada Lovelace").image(photo).status(Color::GREEN)` |
| | `AvatarGroup::new(avatars).most(4)`, faces that overlap, and how many more there are |
| | `ListRow::new("Mali").text("Rayong").avatar(…).detail("Today").arrow()`, a row that can be clicked |
| | `ChatBubble::new("On my way").mine().note("9:15")` |
| | `Timeline::new().event("Sent").time("8:30").icon(Icon::Mail).text("…")`, what happened, in order |
| | `EmptyState::new(Icon::Photo, "No photos yet").text("…").action("Choose a folder")` |
| | `PriceCard::new("Family", "฿290").per("a month").feature("…").missing("…").action("Join")` |
| | `Stat::new("Visitors", "1,284").change(4.2).note("since May").values(&visits)`, a number and where it goes |
| | `Breakdown::new("Disk").part("Photos", 120.0).part("Music", 64.0)`, the parts of a whole, and with `.ring(120.0).middle("184 GB")` as a ring |
| | `Rings::new("Today").ring("Steps", 0.8).ring("Sleep", 0.6)`, how much of each goal is reached |
| | `Radar::new("Bread", &["Taste", "Crust", "Price"], 10.0).series("Rye", &values)`, several qualities at once |
| | `Funnel::new("Shop").step("Looked", 640).step("Bought", 352)`, how many are left after each step |
| | `Treemap::new("Disk").part("Photos", 120.0).show(ui)`, areas as large as their share |
| | `RollingNumber::new("Sold", sold).suffix(" sold")`, a number whose digits roll to the next one |
| | `Heatmap::new("Visits", &values, 24).rows(&days).columns(&hours)`, a square for each value |
| | `Waveform::new("Message", &loudness, &mut at).seconds(24.0)`, a sound and where it plays |
| | `Countdown::new("Race", left).paused(false)`, the time until something |
| | `CodeBlock::new(code).title("main.rs").numbers().mark(3..=5)`, code to read and copy |
| | `DiffView::new(before, after).title("notes.txt").around(3)`, what is different between two texts |
| | `LogView::new("Log", &lines).least(LogLevel::Warning).show(ui)`, lines that can be searched and left out by their level |
| | `Marquee::new("Closed on Mondays")`, a line that goes past when it does not fit |
| | `Compare::new("Photo", &mut at).show(ui, …)`, two pictures with a line to drag between them |
| | `Banner::warning("You are offline").text("…").action("Try again").show(ui)` |
| `progress` `gauge` `spinner` | `Progress::new("Copying", 0.4).height(6.0)`, `Gauge::new("54%", 0.54).diameter(90.0)`, `Spinner::new().diameter(18.0)` |
| `card` `section` `glass_card` `separator` `divider(text)` | |
| `facts(&[("Lives in", "Rayong")])` | |
| `setting` | `Setting::new("Wi-Fi").icon(Icon::Wifi, Color::BLUE).show(ui, …)` |
| `collapsing` `collapsing_open` `table` | |
| | `Accordion::new(&mut open).show(ui, &titles, …)`, of which one is open at a time |
| | `Drawer::new("Filters", &mut open).width(320.0).show(ui, …)`, a panel that comes in from the side |
| | `Carousel::new("Photos", &mut page, count).height(240.0).show(ui, …)`, pages to pull aside |
| | `Gallery::new("Photos", &photos).tile(150.0).show(ui)`, small pictures, one of which opens over everything |
| | `PlayerBar::new("Song", &mut playing, &mut at, 227.0).skips(true, true).show(ui)`, for sound that your program plays |
| | `Board::new("Tasks", &["To do", "Done"]).show(ui, &mut lists, …)`, columns of cards that are dragged, or moved with the arrow keys |
| | `Gantt::new("Plan").task("Floor", first, last).progress(0.5).show(ui)`, tasks over days |
| | `FileDrop::new("Drop photos here").show(ui, &mut files)`, takes files from other programs |
| | `DatePicker::new("Due", &mut date).range(today..=last).show(ui)` |
| | `TimePicker::new("Alarm", &mut time).step(5).show(ui)`, `Wheel::new("Size", &mut index, &sizes)` |
| | `Chart::new("Week").line("High", &high).labels(&days).unit("°")`, also `.area(…)` and `.bars(…)` |
| | `DateRangePicker::new("Stay", &mut (from, to)).show(ui)` |
| | `MonthView::new("Trips", &mut date).mark(day, "Race").tint(Color::RED)`, a month that is always open |
| | `WeekView::new("Week", monday).event("Race", day, from, to).show(ui)`, days beside each other with their hours |
| | `DataGrid::new("Parts", &columns)` and `Tree::new("Files")`, see [Large data](#large-data) |
| | `DockArea::new("tools").show(ui, &mut dock, …)`, panes that are arranged by dragging their tabs |
| | `Split::new("main", &mut width).open(&mut shown).show(ui, …)`, two panes with a line to drag |
| | `Swipe::new(key).action(Icon::Trash, "Delete", Color::RED).show(ui, …)`, a row to pull aside |
| `scroll` | `Scroll::vertical().height(300.0).fade(16.0, 16.0).show(ui, …)` |

```rust
use alovira::prelude::*;

struct Options {
    wifi: bool,
    size: u32,
    view: usize,
    password: String,
}

fn options(ui: &mut Ui, o: &mut Options) {
    ui.section("Options", |ui| {
        Setting::new("Wi-Fi").icon(Icon::Wifi, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new("Wi-Fi", &mut o.wifi).hide_label());
        });
        ui.setting("Text size", |ui| ui.stepper("Text size", &mut o.size, 8..=32));
        ui.segmented(&mut o.view, &["List", "Grid", "Columns"]);

        let field = TextField::new("Password", &mut o.password).password().icon(Icon::Lock);
        if ui.add(field).submitted(ui) {
            ui.toast_with(Icon::Check, "Signed in");
        }
        ui.enabled(o.wifi, |ui| {
            ui.button("Connect").tooltip(ui, "Needs Wi-Fi");
        });
    });
}
```

![A list with a row pulled aside, beside a picture of a plant and two charts](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/greenhouse.png)

This is `cargo run --release -p alovira --example greenhouse`. Its main parts are a split view, rows
with actions, and charts:

```rust
use alovira::prelude::*;

fn plants(ui: &mut Ui, side: &mut f32, names: &mut Vec<String>, moisture: &[f32]) {
    Split::new("main", side).range(200.0..=360.0).show(ui, |ui, pane| match pane {
        Pane::First => {
            let mut gone = None;
            for (i, name) in names.iter().enumerate() {
                let row = Swipe::new(name).action(Icon::Trash, "Remove", Color::RED);
                // Pulled all the way, clicked, or chosen from the menu of the row.
                if row.show(ui, |ui| _ = ui.label(name)).is_some() {
                    gone = Some(i);
                }
            }
            if let Some(i) = gone {
                names.remove(i);
            }
        }
        Pane::Second => {
            let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
            ui.add(Chart::new("Moisture").area("Moisture", moisture).labels(&days).unit("%"));
        }
    });
}
```

A chart moves to new values by itself. For numbers that come in all the time, add `.live()`. With
`.plain()` it is a small line for a row, and `.legend()` names its colors even then. Values that are `NaN` leave a gap.

`submitted` is true when the user pressed Enter in the field. `ui.enabled(false, …)` dims
widgets and takes away their input.

### Text with styles

`RichText` has words that are bold, colored, crossed out or links. `Markdown` reads headings, lists,
tasks, quotes, tables and code from a text:

```rust
use alovira::prelude::*;

fn help(ui: &mut Ui, notes: &str, page: &mut usize) {
    let text = RichText::new("Saved ").bold("just now").push(", see the ");
    ui.add(text.link("history", "https://example.com"));

    // Links open in the browser with `ui.markdown(notes)`. Here the program takes them.
    match Markdown::new(notes).show(ui) {
        Some(link) if link == "page:2" => *page = 2,
        Some(link) => ui.ctx.open_url(link),
        None => {}
    }
}
```

`ui.text` shows a text in any `TextStyle`, with a font of its own, as much room between letters and
lines as you like, and at either side, in the middle or from edge to edge:

```rust
use alovira::FontFeature;
use alovira::prelude::*;

fn poster(ui: &mut Ui, chosen: &Option<String>) {
    let ink = ui.surface.text();
    let title = TextStyle::new(40.0).weight(Weight::Black).letter_spacing(-0.02).line_height(1.1);
    ui.text("Fresh since four", &title.align(TextAlign::Center), ink);

    // A font that the user chose, such as with a `FontPicker`.
    let mut text = ui.ctx.theme.body().line_height(1.6).align(TextAlign::Justify);
    if let Some(name) = chosen {
        text = text.font(Font::named(name));
    }
    ui.text("Our bread needs a night to rise, and four minutes to be gone.", &text, ink);

    // Digits of one width, so that prices line up.
    let price = ui.ctx.theme.body().features(&[FontFeature::TABULAR_DIGITS]);
    ui.text("111.10", &price, ink);
    // One word in another font, and a small letter above the line.
    let formula = RichText::new("E = mc").marked("2", Mark::SUPERSCRIPT).push(", says ");
    ui.add(formula.marked("Albert", Mark::font(Font::new("Georgia"))));
}
```

Room between letters is a multiple of the size of the text, so 0.05 is a lot already. Thai vowels and tone
marks stay with their letter.

For own widgets, `ui.layout_marked(text, &spans, &style, width)` takes a `Mark` for any range of
bytes, for example to color code.

The user marks words in a `TextField::styled`, with the buttons above the text or with `Ctrl`+`B`,
`I` and `U`. A `StyledText` holds the text and its marks:

```rust
use alovira::prelude::*;

fn note(ui: &mut Ui, note: &mut StyledText) {
    ui.add(TextField::styled("Note", note).rows(6));
    // The same without a field.
    ui.add(RichText::from(&*note));
}
```

`text()` and `spans()` are what to save, and `StyledText::with_spans` makes it from both again. It
has bold, italic, underlined and crossed out words and code, but no headings, lists or pictures.

### Large data

A `DataGrid` only asks for the cells that are visible, so a million rows cost as much as twenty. The
program keeps the rows, and sorts and changes them when the grid tells it to:

```rust
use alovira::prelude::*;

struct Part {
    name: String,
    price: f64,
}

fn parts(ui: &mut Ui, parts: &mut [Part], sort: &mut Option<Sort>, at: &mut Option<GridCell>) {
    let columns = [
        Column::new("Name").fill().sortable().editable(),
        Column::new("Price").width(90.0).at_end().sortable(),
    ];
    let grid = DataGrid::new("Parts", &columns).sort(*sort).selected(at).by_cell();
    let event = grid.show(ui, parts.len(), |c| match c.column {
        0 => parts[c.row].name.as_str().into(),
        _ => format!("{:.2}", parts[c.row].price).into(),
    });
    match event {
        Some(GridEvent::Sorted(s)) => {
            parts.sort_by(|a, b| match s.column {
                0 => a.name.cmp(&b.name),
                _ => a.price.total_cmp(&b.price),
            });
            if s.descending {
                parts.reverse();
            }
            *sort = Some(s);
        }
        Some(GridEvent::Edited(c, text)) => parts[c.row].name = text,
        _ => {}
    }
}
```

With `by_cell` it works like a spreadsheet: the arrow keys go from cell to cell, typing writes into
one, `Enter` keeps it and `Escape` does not. Without it, whole rows are selected. `Ctrl`+`C` copies.
`draw` puts widgets into cells.
`.widths(&mut widths)` keeps how wide the user made the columns, and `Column::largest_first` sorts
the largest to the top with the first click. When rows can move or go while the user writes, give each
a key, such as `.keys(|row| parts[row].number)`, so that the text goes to the right one.

Rows can lie in others. Tell how each does with `nested`, and leave out what is closed:

```rust
use alovira::prelude::*;

struct Shelf {
    name: &'static str,
    books: Vec<&'static str>,
    open: bool,
}

fn library(ui: &mut Ui, shelves: &mut [Shelf], at: &mut Option<GridCell>) {
    // The number of a shelf, and that of a book in it.
    let mut rows = Vec::new();
    for (i, s) in shelves.iter().enumerate() {
        rows.push((i, None));
        rows.extend((0..s.books.len()).filter(|_| s.open).map(|b| (i, Some(b))));
    }
    let columns = [Column::new("Name")];
    let grid = DataGrid::new("Library", &columns).selected(at).nested(|row| match rows[row] {
        (i, None) => Nesting::branch(0, shelves[i].open),
        _ => Nesting::leaf(1),
    });
    let event = grid.show(ui, rows.len(), |c| match rows[c.row] {
        (i, None) => shelves[i].name.into(),
        (i, Some(b)) => shelves[i].books[b].into(),
    });
    // The arrow of a row was clicked, or an arrow key pressed.
    if let Some(GridEvent::Turned(row)) = event {
        let shelf = &mut shelves[rows[row].0];
        shelf.open = !shelf.open;
    }
}
```

A `Tree` shows things that lie in each other. What is closed is not asked for:

```rust
use alovira::prelude::*;

fn files(ui: &mut Ui, selected: &mut Option<&'static str>) {
    let opened = Tree::new("Files").show(ui, selected, |t| {
        t.branch("src", Icon::Folder, "src", |t| {
            t.leaf("src/main.rs", Icon::Code, "main.rs");
        });
        t.leaf("README.md", Icon::Document, "README.md");
    });
    if let Some(path) = opened {
        ui.toast(path);
    }
}
```

## Dialogs and menus

Whether something is open is a `bool` of yours. The dialog sets it to `false` when it closes.

```rust
use alovira::prelude::*;

fn toolbar(ui: &mut Ui, ask: &mut bool, tools: &mut bool, grid: &mut bool) {
    MenuButton::new("View").chevron().show(ui, |ui| {
        if ui.add(MenuItem::new("Grid").checked(*grid).keep_open()).clicked() {
            *grid = !*grid;
        }
        ui.separator();
        if ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked() {
            *ask = true;
        }
    });

    // The last button is the suggested one.
    let answer = ui.alert(ask, "Delete the file?", "This cannot be undone.", &["Cancel", "Delete"]);
    if answer == Some(1) {
        ui.toast("Deleted");
    }

    Window::new("Tools").position((40.0, 80.0)).width(240.0).open(tools).show(ui, |ui| {
        ui.label("A window that can be moved and folded");
    });
}
```

| | |
|---|---|
| `ui.alert(…)` | A question with buttons. Returns the index of the clicked one |
| `ui.modal(name, &mut open, width, …)` | A panel in the middle with anything in it |
| `ui.sheet(name, &mut open, size, …)` | A panel that rises from the bottom |
| `ui.menu(label, …)` with `ui.item(label)` | A simple menu |
| `response.context_menu(ui, …)` | A menu for the secondary mouse button |
| `response.popover(ui, width, …)` | A bubble next to a widget, with anything in it. `ui.close_popover()` closes it |
| `response.hover_card(ui, width, …)` | A card that opens while the pointer rests on a widget, and that the pointer can go into |
| `response.tooltip(ui, text)` | A hint while the pointer rests on a widget |
| `ui.toast(text)` | A short message at the top |
| `Window::new(title)` | A window inside of the window, see [Floating](#floating) |
| `Bubble::new(name, icon)` | A round button above everything, which can be put anywhere |
| `Tour::new(&mut stop).stop(rect, title, text)` | Shows one place after the other and darkens the rest |
| `CommandPalette::new(hint, &mut open)` | A field that finds and runs commands from the keyboard |
| `Panel::new(name, rect)` | Glass at a fixed place, for tool bars and side bars |

A command palette takes a list and tells which item was chosen:

```rust
use alovira::prelude::*;

fn commands(ui: &mut Ui, open: &mut bool, page: &mut usize) {
    if ui.ctx.input.take_shortcut('k') {
        *open = !*open;
    }
    let items = [
        PaletteItem::new("Go to the inbox").icon(Icon::Mail),
        PaletteItem::new("Go to the calendar").icon(Icon::Calendar).keywords("date appointment"),
    ];
    if let Some(i) = CommandPalette::new("Search commands", open).show(ui, &items) {
        *page = i;
    }
}
```

A date picker starts its weeks on Monday, unless you add `.from_sunday()`. It speaks the
[language of the theme](#words), or that of `.names(CalendarNames::THAI)`, which has the years of the
Buddhist Era. Alovira does not know the time zone, so `Date::today` takes the
distance from Greenwich in minutes.

## Floating

A `Window` follows its content. These make more of it:

```rust
use alovira::prelude::*;

fn tools(ui: &mut Ui, open: &mut bool, place: &mut Rect, unread: u32) {
    Window::new("Layers")
        .open(open)
        .place(place) // Keeps place and size, so you can store them.
        .width(260.0)
        .height(320.0)
        .resizable((200.0, 160.0))
        .snaps() // To the edges of the screen and to other windows.
        .show(ui, |ui| {
            ui.scroll(|ui| ui.label("Background"));
        });

    Bubble::new("Help", Icon::Chat).badge(unread).show(ui, |ui| {
        ui.label("How can we help?");
    });
}
```

The whole program can float over the desktop. `App::floating` makes its window transparent, takes
away the frame, and keeps it above the others and out of the task bar:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    App::new("Clock").size(260.0, 120.0).position(-24.0, 24.0).floating().run(|ui| {
        let all = ui.ctx.screen();
        ui.window_handle(all); // Drag the window by any free place.
        Panel::new("clock", all.shrink(16.0)).show(ui, |ui| ui.heading("12:30"));
    })
}
```

| | |
|---|---|
| `frameless` | No title bar of the system. `TitleBar::new(title).show(ui, …)` draws one. The edges still resize |
| `transparent` `frosted` | Shows the desktop where nothing is drawn, as it is or blurred by the system |
| `always_on_top` `skip_task_bar` `fixed_size` | |
| `position(x, y)` | Negative numbers count from the right and the bottom |

While a program runs, `ui.ctx.command(…)` takes `Command::KeepOnTop`, `ClickThrough`, `Minimize`,
`ToggleMaximized` and `DragWindow`. Glass cannot bend the desktop, because no program may see
what lies behind its window. There it is a tinted sheet. On Windows, transparent windows use
DirectX 12.

### An island at the upper edge

`Island` is a small piece that grows when it is clicked. In a window that floats, it sits on the
desktop. With `click_through_gaps`, clicks beside it go to the programs below. That works on
Windows. Elsewhere the whole window takes the clicks:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let (mut open, mut plays) = (false, true);
    let app = App::new("Player").size(440.0, 240.0).top_center(0.0).floating();
    app.fixed_size().click_through_gaps().run(move |ui| {
        let island = Island::new("Player", &mut open).compact(190.0, 38.0).expanded(380.0, 120.0);
        island.close_after(1.5).show(ui, |ui, stage| match stage {
            Stage::Expanded => _ = ui.toggle("Playing", &mut plays),
            _ => _ = ui.strong("Aloe"),
        });
    })
}
```

`cargo run --release -p alovira --example island` is a timer for tea made this way. The examples
`table`, `form` and `dock` start the same way.

### Where it was

`App::remember` opens the window where it was closed the last time, as large as it was then. The
program chooses the file. What is inside of the window belongs to the program, and it can store it
like everything else: `Window::place`, `Split::new`, `DataGrid::widths`, and a `Dock` as text:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let tabs = ["Files", "Editor", "Log"];
    let known = |name: &str| tabs.into_iter().find(|tab| *tab == name);
    let kept = std::fs::read_to_string("dock.txt").ok();
    let kept = kept.and_then(|text| Dock::from_text(&text, known));
    let mut dock = kept.unwrap_or_else(|| Dock::tabs(tabs));

    App::new("Desk").remember("window.txt").run(move |ui| {
        let before = dock.clone();
        DockArea::new("desk").show(ui, &mut dock, |tab| (*tab).into(), |ui, tab| {
            ui.label(*tab);
        });
        if dock != before {
            _ = std::fs::write("dock.txt", dock.to_text(|tab| tab.to_string()));
        }
    })
}
```

## Lists and dragging

A long list only runs the code of what can be seen. `show_items` is for items of any height, such as
in a chat or a feed:

```rust
use alovira::prelude::*;

struct Message {
    id: u64,
    text: String,
}

fn chat(ui: &mut Ui, messages: &[Message]) {
    let area = Scroll::vertical().stick_to_end();
    // An item counts as 40 points high until it is seen.
    area.show_items(ui, 40.0, messages.len(), |i| messages[i].id, |ui, i| {
        ui.label(messages[i].text.as_str());
    });
}
```

- What the user reads stays where it is while items come and go above it, so older messages can be
  loaded at any time. Give each item a key that moves with it, not its index.
- `stick_to_end` starts at the end and follows what is added there, until the user scrolls up. It
  works for every `Scroll`.
- `scroll_to_item` goes to one of them.

`show_rows` is for rows of the same height:

```rust
use alovira::prelude::*;

fn log(ui: &mut Ui, lines: &[String]) {
    Scroll::vertical().show_rows(ui, 24.0, lines.len(), |ui, visible| {
        for i in visible {
            ui.keyed(i, |ui| ui.label(&lines[i]));
        }
    });
}
```

`reorder` sorts a list by dragging. With `drag_source` and `drop_zone` you move values of any
type between places:

```rust
use alovira::prelude::*;

fn board(ui: &mut Ui, order: &mut Vec<String>, todo: &mut Vec<String>, done: &mut Vec<String>) {
    ui.reorder("order", order, |ui, name| {
        ui.label(name);
    });

    ui.grid(2, 16.0, |ui, column| {
        if column == 0 {
            for (i, task) in todo.iter().enumerate() {
                ui.drag_source(task, i, |ui| {
                    ui.label(task);
                });
            }
            return;
        }
        let (_, dropped) = ui.drop_zone::<usize, _>("done", (0.0, 200.0), |ui| {
            for task in done.iter() {
                ui.label(task);
            }
        });
        if let Some(i) = dropped {
            done.push(todo.remove(i));
        }
    });
}
```

## Motion

The widgets move by themselves. This is for what you add.

### Lists that change

`ui.list` lets new items make room and appear, lets those that are gone fade and close their gap, and
lets items glide when they change places. Change the list however you like, for example with `retain`,
`sort` or data from a server:

```rust
use alovira::prelude::*;

struct Song {
    id: u32,
    name: String,
}

fn songs(ui: &mut Ui, songs: &mut Vec<Song>) {
    let mut gone = None;
    ui.list("songs", songs.iter_mut(), |song| song.id, |ui, song| {
        ui.row(|ui| {
            ui.label(song.name.as_str());
            if ui.icon_button(Icon::Close).clicked() {
                gone = Some(song.id);
            }
        });
    });
    songs.retain(|song| Some(song.id) != gone);
    ui.reveal("empty", songs.is_empty(), |ui| ui.secondary("Nothing to play."));
}
```

- The key of an item has to stay the same while the item moves, so take its number and not its index.
- `ui.reveal` does the same for a single part of a page.
- Inside of `ui.row` the items go side by side.
- Every item is laid out in every frame. For thousands of them take
  [`show_items`](#lists-and-dragging), a table or a tree.

### Values that follow or play

| | |
|---|---|
| `ui.ctx.animate(id, target, motion)` | A number that follows its target with a spring, also when the target changes on the way. `animate_vec2`, `animate_rect` and `animate_color` do it for others |
| `ui.ctx.play(id, &track)` | Plays a `Track`, which has a time for each part. It starts when it is shown first. `replay` starts it again, and `is_playing` tells whether it is over |
| `ui.ctx.morph(key, view, rect)` | Moves something from one page to another, such as a cover that grows |

```rust
use alovira::prelude::*;

/// Dots that appear one after the other, and then pulse.
fn dots(ui: &mut Ui) {
    let r = ui.allocate(vec2(60.0, 20.0));
    for i in 0..3 {
        let pulse = Track::new(0.3)
            .delay(0.15 * i as f32)
            .to(1.0, 0.4, Easing::OUT)
            .to(0.3, 0.4, Easing::IN)
            .wait(0.6)
            .forever();
        let opacity = ui.ctx.play(Id::new(("dot", i)), &pulse);
        let at = vec2(r.min.x + 10.0 + 20.0 * i as f32, r.center().y);
        let dot = Rect::from_center_size(at, vec2(10.0, 10.0));
        ui.painter().fill(dot, Corners::Capsule, Color::BLUE.alpha(opacity));
    }
}
```

- `Motion::SNAP`, `SMOOTH`, `PRESS` and `BOUNCY` are springs, and `Motion::new(response, damping)` makes
  your own: the seconds of a swing, and 1 for no overshoot or less for more.
- `Easing::LINEAR`, `IN`, `OUT`, `IN_OUT` and `OVERSHOOT` are curves, and `Easing::bezier` takes the four
  numbers of `cubic-bezier` in CSS.
- A track can `wait`, start after a `delay`, `repeat`, go on `forever` and move `back_and_forth`. It
  takes numbers, `Vec2`, `Rect`, `Color` and whatever implements `Blend`.
- The window sleeps while nothing moves, also during a `wait`.

### Turned and scaled

`ui.transformed` turns, scales and moves whatever is in it. Buttons, fields, lists and glass work there
as usual, and menus open turned as well. The layout takes the space it would have without it, so
nothing around moves:

```rust
use alovira::prelude::*;

/// A card that lifts and tilts while the pointer is on it.
fn card(ui: &mut Ui) {
    let id = ui.id().with("lift");
    let on = ui.ctx.get::<bool>(id);
    let t = ui.ctx.animate(id.with("t"), if on { 1.0 } else { 0.0 }, Motion::BOUNCY);
    let tilt = Transform::turn(-0.04 * t).scaled(1.0 + 0.06 * t);
    let placed = ui.transformed(tilt, |ui| ui.card(|ui| ui.button("Open")));
    let over = ui.ctx.input.pointer.is_some_and(|p| placed.rect.contains(p));
    ui.ctx.set(id, over);
}
```

- Angles are in radians and clockwise. The middle stays where it is, or the point from `.around(…)`.
- Dialogs belong outside of it, as they would be turned and scaled too.
- Text is not sharper than usual while it is turned, so use small angles for what has to be read.

### The rhythm of the window

`motion_speed` and `motion_bounce` of the theme change all of it at once, with the widgets. With
`reduce_motion` springs are short and do not overshoot, and tracks are over at once.

`cargo run --release -p alovira --example motion` shows everything of this chapter. In the
[showcase](#showcase) the queue of the music, the messages and the board move this way.

## Look and theme

`Theme` holds the colors, sizes and glass of the whole window. Set it at the start with
`App::theme`, or change `ui.ctx.theme` at any time. On Windows the window appears before its first
frame is ready, light or dark like the theme from `App::theme`:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let mut theme = Theme::dark();
    theme.accent = Color::hex(0x0F9A6C);
    theme.body_size = 15.0;
    App::new("Green").theme(theme).run(|ui| {
        let mut dark = ui.ctx.theme.dark;
        if ui.toggle("Dark", &mut dark).changed() {
            ui.ctx.theme.dark = dark;
            ui.surface = ui.ctx.theme.content();
        }
    })
}
```

With `App::follow_system_theme` the window is light or dark like the system, and changes with it, on
Windows and macOS. `ui.ctx.system_dark` tells what the system has, for a setting with three choices.

The window behind everything turns light or dark with the theme. Set `ui.ctx.clear` for a color of
your own.

| Field | |
|---|---|
| `dark` `accent` | Light or dark, and the color of main buttons, links and the focus |
| `info` `success` `warning` `danger` | The colors of messages, of switches that are on and of what deletes something |
| `roundness` | 1 is the usual, 0 has square corners. Switches and sliders stay round |
| `font` `mono_font` `title_font` | Names of installed fonts, or of those from `ui.ctx.text.add_font`, for text, for code and for headings |
| `fallback_fonts` | Fonts for characters that those lack, in their order, such as one for Thai |
| `line_height` | Height of a line as a multiple of its size |
| `breakpoints` | From which width a region is medium or wide, see [Layouts that adapt](#layouts-that-adapt) |
| `words` | What widgets say by themselves, see [Words](#words) |
| `glass_tint` | From 0, the clearest, to 1, fully tinted |
| `adaptive` | Small glass turns light or dark with its backdrop |
| `control_height` `spacing` `body_size` `caption_size` `title_size` | Sizes |
| `regular` `clear` `thick` `lens` | The materials of controls, of controls over photos, of panels, and of lifted thumbs |
| `motion_speed` `motion_bounce` | How fast everything moves and how much it overshoots. 1 is the usual, see [Motion](#motion) |
| `reduce_motion` `reduce_transparency` | For people who need a calmer or clearer picture |
| `increase_contrast` | Stronger text, lines and edges. Own widgets follow when they take their colors from `ui.surface` |

```rust
use alovira::prelude::*;

fn own_look() -> Theme {
    let mut theme = Theme::default();
    theme.accent = Color::hex(0xB4552D);
    theme.success = Color::hex(0x5E7F3A);
    theme.roundness = 0.25;
    theme.font = Some("Georgia".into());
    theme
}
```

A font that is not installed changes nothing. Characters it does not have come from `fallback_fonts`, and
after those from any font that has them. `ui.ctx.text.families()` lists the fonts there are, and
`has_family` tells about one.

### Words

Some widgets have texts of their own, such as "Search" in a menu with many options, "Nothing here" in an
empty table, the months of a calendar, and the names of buttons with only an icon, which screen readers
say. They are English, or Thai with `Words::THAI`. For another language change those you need:

```rust
use alovira::prelude::*;

static GERMAN: Words = {
    let mut words = Words::ENGLISH;
    words.search = "Suchen";
    words.close = "Schließen";
    words
};

fn speak_german(ui: &mut Ui) {
    ui.ctx.theme.words = &GERMAN;
}
```

### Materials

A `Material` describes glass. Start from a preset and change what you need. The studio in the
[showcase](#showcase) has a slider for nearly every field:

```rust
use alovira::prelude::*;

const ICE: Material = {
    let mut ice = Material::CLEAR;
    ice.blur = 1.5;
    ice.refraction = 30.0;
    ice
};

fn card(ui: &mut Ui) {
    ui.glass_card(ICE, |ui| ui.strong("Cold"));
}
```

### Other materials

A `Finish` turns glass into something else: `PAPER`, `RUBBER`, `ACRYLIC`, `HOLOGRAM`, `CERAMIC` or
`FABRIC`. Shapes, shadows and motion stay, and labels are readable on all of them in light and
dark:

![The same settings made of six materials](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png)

```rust
use alovira::prelude::*;

// Your own: start from a preset, or from a color with `Finish::plain`.
const MINT: Finish = Finish::CERAMIC.colored(Color::rgb(0.80, 0.94, 0.88), Color::rgb(0.06, 0.17, 0.14));

fn made_of(ui: &mut Ui) {
    // Everything in here, and what opens above it.
    ui.made_of(Finish::PAPER, |ui| {
        ui.button("Paper");
    });
    // One surface.
    ui.glass_card(Material::REGULAR.made_of(MINT), |ui| ui.strong("Mint"));
}
```

For the whole window, use `Theme::dark().made_of(Finish::FABRIC)`. Most of them take less time to
draw than glass. Acrylic takes more, because it still lets some light through.

## Icons

`Icon` has 108 icons, which stay sharp in every size and take the color of the text around them:

![All built in icons with their names](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/icons.png)

Make your own with `Icon::line` or `Icon::solid`. They go everywhere the built in ones go:

```rust
use alovira::prelude::*;

const TENT: Icon = Icon::line("Camping", "M12 4.5L21 19.5H3ZM8.5 19.5L12 13L15.5 19.5");

fn trip(ui: &mut Ui) {
    ui.add(Button::new("Plan a trip").icon(TENT));
}
```

- The path is what stands in the `d` of an SVG `<path>`, on a grid of 24 by 24. If a file has several,
  put them behind each other.
- Screen readers say the first text where a button has no other name.
- A mistake in a path panics in a debug build, so you see it the first time the icon is drawn.
- For a picture with colors of its own, use an image.
- `Icon::layers` puts several shapes on top of each other, and can cut holes into those below.
- `icon.weight(0.7)` has thinner lines, and `icon.weight(1.3)` thicker ones. It works for every icon.

### More icons

There are 2,620 of them in a crate of their own, which costs nothing until you ask for it:

```sh
cargo add alovira --features icons
```

```rust,ignore
use alovira::{icons, prelude::*};

fn invoice(ui: &mut Ui) {
    ui.add(Button::new("New invoice").icon(icons::DOCUMENT_PLUS));
    ui.icon_button(icons::BELL_OFF);
}
```

The program only holds the icons it uses. [All of them with their names](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-icons#readme)
are in the README of the crate, next to the SVG files they are made from. The files of the
[showcase](#showcase) have a page that finds them by their name. A click copies `icons::BELL_OFF`.

## Images

Upload the pixels once, 8 bit RGBA and row by row, and keep the `ImageId`. Any library can
decode the file. `Program::setup` runs before the first frame and is the right place:

```rust
use alovira::Context;
use alovira::prelude::*;

#[derive(Default)]
struct Gallery {
    picture: Option<ImageId>,
}

impl Program for Gallery {
    fn setup(&mut self, ctx: &mut Context) {
        let pixels = [15, 154, 108, 255].repeat(64 * 64);
        self.picture = ctx.add_image(64, 64, pixels);
    }

    fn ui(&mut self, ui: &mut Ui) {
        if let Some(picture) = self.picture {
            ui.wallpaper(picture, (64.0, 64.0));
            ui.image(picture, (200.0, 200.0), 16.0);
        }
    }
}
```

Glass needs something behind it to look like glass, so a wallpaper or a photo makes a big
difference. `ctx.remove_image` frees an image.

`ui.ctx.update_image(picture, width, height, pixels)` gives an image new pixels, for a film, a
camera or a drawing. Only the places that show it are drawn again. The example `live_image` fills
a whole window like this.

Files that were dropped on the window are in `ui.ctx.input.files`.

## Inside of a game

A program that already draws with wgpu can put Alovira on top. `Embedded` takes the events, the
picture of the program and a place to draw, and leaves the window to you. It needs the feature
`unstable`, see [Versions](#versions):

![A menu of glass that bends the hills behind it](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/embed.png)

```rust,no_run
use alovira::Embedded;
use alovira::prelude::*;
use alovira::wgpu::wgpu;
use alovira::winit::event::WindowEvent;

/// Once, at the start: `Embedded::new(&device, &queue, format)`.
fn on_event(ui: &mut Embedded, e: &WindowEvent, scale: f64) {
    if ui.window_event(e, scale) {
        return; // It was meant for the menu.
    }
    // Your game reacts here.
}

fn draw(ui: &mut Embedded, game: &wgpu::TextureView, screen: &wgpu::TextureView) {
    ui.set_backdrop(Some(game));
    let painted = ui.draw(screen, (1280, 720), 1.0, &mut |ui: &mut Ui| {
        ui.padded(20.0, |ui| ui.button("Resume"));
    });
    // `painted` has the shape of the pointer, and when the next frame is needed.
    _ = painted.cursor;
}
```

- It needs the same version of wgpu as Alovira, which is 31. `alovira::wgpu::wgpu` is that one.
- Draw the game into a texture with `TEXTURE_BINDING`, in a format that is not sRGB.
- Other windows than those of winit hand in `Event`s with `ui.event(…)`.
- `ui.renderer.set_texture(image, &view)` shows any other texture of yours in a widget. The name
  comes from `ui.ctx.new_image()`.

`cargo run --release -p alovira --example embed --features unstable` is a whole program with its own window.

## Keyboard

Tab moves between widgets, and stays in a dialog while one is open. Fields know the usual shortcuts.
React to your own like this. Control is the Command key on macOS:

```rust
use alovira::input::Key;
use alovira::prelude::*;

fn shortcuts(ui: &mut Ui, saved: &mut bool) {
    if ui.ctx.input.take_shortcut('s') {
        *saved = true;
    }
    if ui.ctx.input.take_key(Key::PageDown) {
        ui.toast("Next page");
    }
}
```

## Touch

![A finger throws a shelf of records, taps one and pulls a slider](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp)

A finger clicks and drags like the mouse. It also scrolls, and what it throws glides on until it
comes to rest or is tapped. Resting on something for half a second opens its context menu, or lifts
it when it can be dragged. Sliders and switches keep the finger that lands on them.

An own widget that is dragged asks for `ui.ctx.drag_sense()` instead of `Sense::Drag`, so that a
finger can still scroll the list it is in, and drags once `ui.ctx.may_lift()` is true.

Only the first finger counts. There is no zooming with two fingers yet.

## Background work

The function that draws should return quickly. Do slow work in a thread, and wake the window
when there is something new. Otherwise it keeps sleeping:

```rust
use std::sync::mpsc::{Receiver, channel};

use alovira::prelude::*;

#[derive(Default)]
struct Loader {
    result: Option<Receiver<String>>,
    text: String,
}

impl Program for Loader {
    fn ui(&mut self, ui: &mut Ui) {
        if ui.button("Load").clicked() {
            let (sender, receiver) = channel();
            let waker = ui.ctx.waker.clone();
            self.result = Some(receiver);
            std::thread::spawn(move || {
                _ = sender.send("Something that took long".into());
                if let Some(waker) = waker {
                    waker.wake();
                }
            });
        }
        if let Some(text) = self.result.as_ref().and_then(|r| r.try_recv().ok()) {
            (self.text, self.result) = (text, None);
        }
        if self.result.is_some() {
            ui.spinner();
        }
        ui.label(&self.text);
    }
}
```

For a clock or a timer, ask for the next frame with `ui.ctx.request_repaint_after(duration)`.

## Own widgets

A widget takes space, asks what happened there, and paints:

```rust
use alovira::prelude::*;

/// A dot that grows while the pointer is over it.
struct Dot(Color);

impl Widget for Dot {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name("dot");
        let r = ui.allocate_response(id, vec2(32.0, 32.0), Sense::Click);
        let size = if r.hovered() { 28.0 } else { 18.0 };
        let size = ui.ctx.animate(id.with("size"), size, Motion::BOUNCY);
        let place = Rect::from_center_size(r.rect.center(), Vec2::splat(size));
        ui.painter().fill(place, Corners::Capsule, self.0);
        r
    }
}

fn dots(ui: &mut Ui) {
    ui.row(|ui| {
        for color in [Color::RED, Color::ORANGE, Color::GREEN] {
            ui.add(Dot(color));
        }
    });
}
```

- `ui.painter()` draws shapes, lines, arcs, icons, text, images, shadows and glass.
- `ui.ctx.animate` follows a target with a spring, see [Motion](#motion). The window sleeps again by
  itself once it arrives.
- `ui.ctx.set(id, value)` and `ui.ctx.get(id)` keep state between frames.
- `ui.focusable(&r)` and `ui.describe(…)` open the widget to the keyboard and to screen readers.
- `ui.ctx.hold_focus()` keeps the keyboard in a dialog of your own. Call it in every frame in which the
  dialog is open.

## Window and icon

```rust,no_run
use alovira::prelude::*;
use alovira::{Power, Quality};

fn main() -> Result<(), Error> {
    let icon = [15, 154, 108, 255].repeat(32 * 32);
    App::new("My program")
        .size(900.0, 600.0)
        .min_size(480.0, 360.0)
        .icon(32, 32, icon)
        .power(Power::High)
        .quality(Quality::Auto)
        .run(|ui| {
            ui.label("Hello");
        })
}
```

- Windows show the Alovira icon until you set your own.
- The icon of the `.exe` file itself is a resource of Windows.
  [The showcase](https://github.com/thirawat27/Alovira/blob/main/examples/showcase/build.rs) shows how to link one.
- `Program::close_requested` may return `false` to keep the window open, for example to ask
  about unsaved work. On macOS it is also asked when the user quits from the menu or with
  Cmd+Q, but not from the Dock or when they log out.
- When the graphics card goes away, for example while its driver is updated, the window opens it
  again by itself. Images lost their pixels then. Give them back with `Context::update_image` in
  `Program::images_lost`, or their places stay empty.
- With several graphics cards, Windows use the one that drives the screen they open on. Pictures
  would have to travel between the cards otherwise, which costs time in every frame.
  `Power::Low` and `Power::High` choose one by its speed.

## More of the desktop

### Several windows

A program describes all of its windows with the same function. `ui.ctx.window()` tells which one it
is, and the first one has no name:

```rust,no_run
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let mut sound = true;
    alovira::run("Player", move |ui| match ui.ctx.window() {
        "settings" => {
            ui.toggle("Sound", &mut sound);
        }
        _ => {
            if ui.button("Settings").clicked() {
                ui.ctx.open_window(NewWindow::new("settings").size(360.0, 240.0));
            }
        }
    })
}
```

They share the theme, the fonts and the images, and close with the first one. `Embedded` and
`Headless` have one window, and hand `Command::OpenWindow` to the program around them.

### Menus

`App::menu_bar` gives a program menus. On Windows and Linux they are a bar at the top of the window, and
on macOS they are at the top of the screen, next to the one with the name of the program. Items have a
name, and you ask for it like for a button:

```rust,no_run
use alovira::prelude::*;
use alovira::{App, MenuBar};

fn main() -> Result<(), Error> {
    let menus = MenuBar::new("File")
        .item("open", "Open…")
        .shortcut('o')
        .separator()
        .item("export", "Export")
        .menu("Help")
        .item("about", "What's New");

    App::new("Editor").menu_bar(menus).run(|ui| {
        // Chosen with the mouse, or with Ctrl+O, which is Command+O on macOS.
        if ui.ctx.menu_item_clicked("open") {
            ui.toast("Open");
        }
    })
}
```

The program gets the space below the bar, which is `ui.area()`. `ui.ctx.screen()` is still the whole
window. Only the first window has the menus.

### Files, tray and messages

These need more libraries, so each is a feature that is off until you ask for it:

```sh
cargo add alovira --features dialogs,tray,notifications
```

| Feature | |
|---|---|
| `dialogs` | `ui.ctx.choose_files(FileDialog::open("photo"))` opens the window of the system in which files are picked. `ui.ctx.chosen_files("photo")` has the answer in a later frame, and an empty one when the user changed their mind |
| `tray` | `App::tray(Tray::new("Player").item("pause", "Pause"))` puts an icon with a menu next to the clock, or into the menu bar on macOS. `ui.ctx.tray_item_clicked("pause")` tells when it was chosen. With `Tray::keep_running` the program goes on when its window closes |
| `notifications` | `ui.ctx.notify("Done", "All pictures are saved")` shows a message of the system. On Windows, set `App::id` for the name and the icon of your program |

`cargo run -p alovira --example desktop --all-features` has all of them. On Linux they talk to the
desktop, which needs a portal for files, and something that shows a tray.

## Testing

`Headless` runs a program with a simulated clock and real pictures, but without a window:

```rust,no_run
use alovira::Headless;
use alovira::input::Event;
use alovira::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut clicks = 0;
    let mut program = |ui: &mut Ui| {
        if ui.button("Count").clicked() {
            clicks += 1;
        }
    };

    let mut window = Headless::new(400, 300, 1.0)?;
    assert!(window.settle(&mut program, 2.0), "it should come to rest");
    let button = vec2(20.0, 15.0);
    window.step(&mut program, 0.02, [Event::PointerMoved(button)]);
    window.step(&mut program, 0.02, [Event::PointerDown, Event::PointerUp]);
    window.settle(&mut program, 2.0);

    let picture = window.picture();
    assert_eq!((picture.width, picture.height), (400, 300));
    assert_eq!(clicks, 1);
    Ok(())
}
```

`settle` returns `false` when a program never stops drawing, which is worth a test of its own.

## Showcase

Eleven small apps in one window: music, messages, weather, photos, tasks, files, a
plant nursery, a club, a bakery, settings and a studio to play with the glass. [Their code](https://github.com/thirawat27/Alovira/tree/main/examples/showcase/src/apps) is a good place to copy
from.

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
```

| | |
|---|---|
| ![Another city, one more on the list, and Fahrenheit](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp) | ![Glass that bends more, magnifies and turns thick](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp) |
| ![Pictures get a tint and more light](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp) | ![Switches, a color, and everything turns dark](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/settings.webp) |
| ![A large table, an order, panes to arrange and a guide](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/nursery.webp) | ![A message is sent and answered](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/messages.webp) |

Drop a picture on the window to use it as the wallpaper. This saves pictures of every page
without opening a window:

```sh
cargo run --release -p showcase -- --capture captures
```

The films above were made by the showcase as well. This needs `ffmpeg`:

```sh
cargo run --release -p showcase -- --film films
```

These show a timer that floats on the desktop, and measure what every page costs:

```sh
cargo run --release -p showcase -- --float
cargo run --release -p showcase -- --bench bench.txt
```

## Troubleshooting

`ui.ctx.set_inspecting(true)` shows what the pointer is on, how large it is, its id, and what the
last frame cost. It sees what screen readers get, so a widget that is missing there is missing for
them as well.

| | |
|---|---|
| The window does not open | `run` returns an error that says why, and `Error::kind` tells it to the program. Most often the driver of the graphics card is too old |
| It is slow while I develop | Optimize the dependencies, see [Install](#install), or use `--release` |
| A widget loses its state, or two share it | Put it into `ui.keyed(key, …)`, or give a button with a changing label an `.id(…)` |
| Glass looks flat | It needs something behind it, see [Images](#images) |
| New data only shows when the mouse moves | Wake the window, see [Background work](#background-work) |
| The processor is busy while nothing moves | Something asks for frames all the time. Set the environment variable `ALOVIRA_TRACE` to a file name to get one line per frame with its cost, and the input that led to it if there was any. It also tells when the graphics card was gone |

## Versions

[Upgrading](https://github.com/thirawat27/Alovira/blob/main/docs/upgrading.md) shows what to change in a program
when it moves to a new version, with the code before and after.

- Until 1.0, a new number in the middle may break programs, such as 0.9 to 0.10. The last number never does.
- [The way to 1.0](https://github.com/thirawat27/Alovira/blob/main/docs/1.0.md) lists what has to be true before that version.
- From 1.0 on, only a new first number may. What is about to go is marked as deprecated in an earlier
  version, and says what to use instead.
- This holds for everything that `alovira` shows. New fields and values are not a break, which is why some
  structs and enums are `#[non_exhaustive]`.
- It does not hold for the feature `unstable`, which has what belongs to wgpu and winit and the insides of
  Alovira, nor for `alovira-wgpu`. They may change in every version. The other crates have hidden parts for
  which the same is true.
- How something looks, moves or is worded may get better in every version.
- A newer Rust may be needed when one of the numbers in front changes, but not for the last one.

## Crates

| Crate | |
|---|---|
| `alovira` | Everything below, and what programs depend on |
| [`alovira-core`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-widgets`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-widgets) | The widgets |
| [`alovira-wgpu`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-shell`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |
| [`alovira-icons`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-icons) | More than 2,500 icons, with the feature `icons` |

`alovira-core` knows nothing about windows or graphics cards, so Alovira can be put into other
programs and frameworks. `cargo doc --open -p alovira` shows the documentation of every type.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](https://github.com/thirawat27/Alovira/blob/main/CONTRIBUTING.md) tells where things are and how to
add a widget. Please run these before you open a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Tests that draw need a graphics card and are skipped without one. The examples of this page are
compiled by the tests as well.

### Releasing

1. Change `version` in `Cargo.toml`, also that of the crates under `workspace.dependencies`,
   and describe the release in `CHANGELOG.md`.
2. Push a tag with the same version, such as `v0.1.0`.

GitHub Actions then runs all checks and publishes the crates on crates.io with the secret
`CARGO_REGISTRY_TOKEN`. If that stops halfway, run the job again: it goes on with the crates
that are missing. A published version cannot be replaced, only withdrawn with `cargo yank`.

## License

[Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE)
