# Widgets

[The guide](README.md) ·
[Text with styles](#text-with-styles) ·
[Large data](#large-data) ·
[Spreadsheets](#spreadsheets) ·
[Forms](#forms) ·
[Dashboards](#dashboards) ·
[Code](#code) ·
[Canvases and nodes](#canvases-and-nodes) ·
[Maps](#maps) ·
[Documents and paper](#documents-and-paper)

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
| | `MaskField::new("Phone", "###-###-####", &mut text)`, a text that is always written in the same form |
| | `ScreenKeyboard::new("Name", &mut text).layouts(&[KeyLayout::Thai, KeyLayout::English])`, keys to write by touch |
| | `Cascade::new("Area", &mut path).show(ui, …)`, a choice in steps, such as a province and a district in it |
| | `Filters::new("Orders", &fields, &mut set)`, conditions that the user puts together. `set.fits(…)` tells what they leave |
| | `SeatMap::new("Hall 1", &rows, &mut chosen).front("Screen").most(4)`, seats to choose |
| | `Crop::new("Photo", image, size, &mut part).ratio(1.0).round()`, the part of a picture to keep |
| | `StrengthMeter::new("Strength", &password)`, how hard a password is to guess |
| | `FontPicker::new("Font", &mut name)`, all installed fonts, each written in itself |
| | `IconPicker::new("Icon", &mut icon, icons::ALL)`, icons that are found by their name |
| | `GradientEditor::new("Colors", &mut stops)`, `CurveEditor::new("Motion", &mut curve)`, colors that run into each other, and how a motion speeds up and slows down |
| | `Checklist::new("Packing", &mut items).show(ui)`, a list to tick off and add to |
| | `Poll::new("Which day?", &mut mine).answer("Monday", 12).answer("Friday", 31)`, one answer, and what others chose |
| | `SignaturePad::new("Signature", &mut lines).hint("Sign here")`, a field to write in by hand |
| | `Tabs::new(&mut index).tab("Open").icon(Icon::Mail).count(3).tab("Done")`, the tabs of a page |
| | `Toolbar::new("Tools").item(Icon::Undo, "Undo").separator().item(Icon::Eye, "Grid").on(grid).show(ui)`, tools of which those without room are in a menu |
| | `Ribbon::new("Tools", &mut page).tab("Home").group("Edit").large(Do::Paste, icon, "Paste").small(…).show(ui)`, tools in groups that fold |
| | `StatusBar::new().show(ui, …, …)`, a low bar for what a program tells all the time |
| | `PageHeader::new("Members").text("Since 1998").show(ui, …)`, a title with buttons at its end |
| `nav_list` `tab_bar` | `TabBar::new(&mut index, &tabs).center(point).show(ui)` |
| | `NavFrame::new(&mut page, &pages).show(ui, …)`, see [Layouts that adapt](basics.md#layouts-that-adapt) |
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
| | `Sankey::new("Energy").flow("Sun", "House", 4.0).unit(" kWh")`, what goes where, as bands |
| | `Sunburst::new("Costs").part(0, "Home", 0.0).part(1, "Rent", 900.0).show(ui)`, parts of parts as rings |
| | `BoxPlot::new("Waiting").group("Monday", &values).unit(" min")`, how values spread |
| | `Bullet::new("Sales", 270.0, 250.0).bands(&[150.0, 225.0])`, a number beside its goal |
| | `Sparkline::new("Price", &week)`, also `.bars()`, as small as a word |
| | `Pivot::new("Sales", &sold).shaded()`, the sums of a list by two names |
| | `OrgChart::new("Team", &people, &mut chosen)`, who works for whom |
| | `Treemap::new("Disk").part("Photos", 120.0).show(ui)`, areas as large as their share |
| | `RollingNumber::new("Sold", sold).suffix(" sold")`, a number whose digits roll to the next one |
| | `Heatmap::new("Visits", &values, 24).rows(&days).columns(&hours)`, a square for each value |
| | `Waveform::new("Message", &loudness, &mut at).seconds(24.0)`, a sound and where it plays |
| | `Countdown::new("Race", left).paused(false)`, the time until something |
| | `QrCode::new("Shop", "https://…")`, a code for the camera of a phone. `QrCode::prompt_pay` writes a payment for the banks of Thailand |
| | `Barcode::new("Parcel", "TH-0042")`, `Barcode::ean13("Price", "4006381333931")`, a code for a scanner |
| | `HexView::new("File", &bytes).chosen(&mut at)`, the bytes of a file of any size |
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
| | `Masonry::new("Notes", 200.0).show(ui, count, …)`, columns for things of any height, without holes |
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
| | `WeekPicker::new("Week", &mut date)`, `QuarterPicker::new("Report", &mut date)` |
| | `WeekView::new("Week", monday).event("Race", day, from, to).show(ui)`, days beside each other with their hours |
| | `DataGrid::new("Parts", &columns)` and `Tree::new("Files")`, see [Large data](#large-data) |
| | `Spreadsheet::new("Costs", &mut cells).show(ui)`, a table with formulas, see [Spreadsheets](#spreadsheets) |
| | `ChatList::new("Talk").show(ui, …)`, `ChatInput::new("Ask anything", &mut text).show(ui)`, a conversation that stays at the newest message |
| | `Trace::new("Work", &steps)`, `Approval::new("Delete it?").show(ui)`, `Sources::new(&titles).show(ui)`, for assistants |
| | `MentionField::new("Comment", &mut text, &people)`, suggests names after an `@` |
| | `EmojiPicker::new("Emoji").show(ui)`, `TreeSelect::new("Group", label, &mut group).show(ui, …)` |
| | `Questionnaire::new("Visit", &questions, &mut answers).show(ui)`, one question after the other |
| | `JsonView::new("Answer", text).show(ui)`, a tree that tells the way to a value |
| | `TerminalView::new("Shell", &mut terminal).show(ui)`, shows what programs write, and returns what is typed |
| | `Watermark::new("Draft").show(ui, …)`, words over a page |
| | `Film::new("A cat", &mut animation)`, a picture that moves, from a GIF file, or a WebP file with the feature `webp` |
| | `DockArea::new("tools").show(ui, &mut dock, …)`, panes that are arranged by dragging their tabs |
| | `Split::new("main", &mut width).open(&mut shown).show(ui, …)`, two panes with a line to drag |
| | `Swipe::new(key).action(Icon::Trash, "Delete", Color::RED).show(ui, …)`, a row to pull aside |
| | `Form::new("Sign up").show(ui, …)`, `PropertyGrid::new("Shape").show(ui, …)`, see [Forms](#forms) |
| | `Dashboard::new("Home").show(ui, &mut tiles, …)`, see [Dashboards](#dashboards) |
| | `Scatter::new("Light").points("Basil", &pairs)`, `Histogram::new("Time", &values)`, `Chart::candles`, see [Dashboards](#dashboards) |
| | `CodeEditor::new("main.rs", &mut code).syntax(&Syntax::RUST)`, see [Code](#code) |
| | `Canvas::new("Sheet", &mut view)`, `NodeEditor::new("Mix", &mut view)`, see [Canvases and nodes](#canvases-and-nodes) |
| | `Map::new("City", &mut view, &mut tiles)`, see [Maps](#maps) |
| | `PageView::new("Manual", &mut pages)`, see [Documents and paper](#documents-and-paper) |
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

## Text with styles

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

## Large data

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

## Spreadsheets

`Cells` hold what is written, and work out the formulas. A `Spreadsheet` shows them:

```rust
use alovira::prelude::*;

fn costs(ui: &mut Ui, cells: &mut Cells, saved: &mut bool) {
    if Spreadsheet::new("Costs", cells).show(ui) {
        *saved = false;
    }
}

fn trip() -> Cells {
    let texts = [("A1", "3"), ("B1", "84"), ("C1", "=A1*B1")];
    Cells::with(50, 8, texts.map(|(name, text)| (Cells::cell(name).unwrap(), text)))
}
```

`cells.written()` goes through everything to save it, `cells.value(cell)` is a result, and `cells.undo()` takes the
last change back. The user selects, copies, cuts and pastes like in other spreadsheets, also from and to them, and
formulas move along. The page of `Cells` in the documentation names all functions. Decimals have a point, and a
circle of formulas shows `#CYCLE!`. A change only works out the formulas that depend on it. Write many cells with
one `change`, so that each formula is worked out once.

## Forms

A `Form` keeps the mistakes of its fields to itself until somebody leaves a field or sends it. Then it goes to the
first mistake:

```rust
use alovira::prelude::*;

fn sign_up(ui: &mut Ui, name: &mut String, email: &mut String) -> bool {
    Form::new("Sign up").show(ui, |form| {
        form.text("Name", TextField::new("", name), &[Rule::Needed, Rule::Most(60)]);
        form.text("Email", TextField::new("you@example.org", email), &[Rule::Needed, Rule::Email]);
        form.submit("Create account")
    })
}
```

A `PropertyGrid` shows the values of one thing below each other, for a panel at the side.

## Dashboards

The user moves the tiles of a `Dashboard` and makes them larger. The program keeps the list:

```rust
use alovira::prelude::*;

fn home(ui: &mut Ui, tiles: &mut Vec<Tile>, sales: &[f32]) {
    // Made once: vec![Tile::new("Sales", 8, 3).at(0, 0), Tile::new("Visitors", 4, 3).at(8, 0)]
    Dashboard::new("Home").show(ui, tiles, |ui, tile| {
        ui.add(Chart::new(tile.name.as_str()).line("All", sales).zooms());
    });
}
```

`.zooms()` lets the user look at a part of a chart with Ctrl and the wheel or with two fingers. `Chart::candles`
shows prices, `Scatter` pairs of numbers and `Histogram` how often values come.

## Code

`CodeEditor` colors the words, folds blocks, and finds and replaces. Only the lines that are seen are laid out, and
only those that change are read again, so a file may be long:

```rust
use alovira::prelude::*;

fn file(ui: &mut Ui, code: &mut String) {
    if ui.add(CodeEditor::new("main.rs", code).syntax(&Syntax::RUST).height(300.0)).changed() {
        // Save it, or look for mistakes.
    }
}
```

## Canvases and nodes

A `Canvas` moves and zooms, with any widgets on it. A `NodeEditor` puts nodes on one, whose ports the user links:

```rust
use alovira::prelude::*;

fn mix(ui: &mut Ui, view: &mut CanvasView, places: &mut [Vec2; 2], links: &mut Vec<Link<usize>>) {
    let events = NodeEditor::new("Mix", view).links(links).height(360.0).show(ui, |nodes| {
        nodes.node(Node::new(0, "Photo").output("Picture"), &mut places[0], |_| {});
        nodes.node(Node::new(1, "Blur").input("Picture"), &mut places[1], |_| {});
    });
    for event in events {
        match event {
            NodeEvent::Connect(link) => links.push(link),
            NodeEvent::Disconnect(link) => links.retain(|l| *l != link),
            _ => {}
        }
    }
}
```

## Maps

A `Map` is dragged and zoomed, and has pins, lines and any other widget on it. Its pictures come from a function of
yours, which runs on other threads:

```rust,ignore
let tiles = MapTiles::new(move |t| {
    let url = format!("https://tiles.example.org/{}/{}/{}.png", t.zoom, t.x, t.y);
    let bytes = agent.get(&url).call().ok()?.body_mut().read_to_vec().ok()?;
    let picture = image::load_from_memory(&bytes).ok()?.into_rgba8();
    Some((picture.width(), picture.height(), picture.into_raw()))
});
```

Any server with tiles named by zoom, x and y works, such as OpenStreetMap, MapTiler or Mapbox. For Google use its Map
Tiles API, which needs a key. Each has rules: read them, and name the owner with `Map::credit`. The
[showcase](../../examples/showcase/src/apps/waterworks/source.rs) follows those of OpenStreetMap, and keeps what was seen
on the disk.

## Documents and paper

`PageView` shows the pages of anything that implements `Pages`. With the feature `pdf` that is a `PdfFile`. With the
feature `print` a program draws its own pages with the same widgets, and saves them as a PDF file or opens them to
be printed:

```rust,ignore
let report = Print::new("Report").paper(Paper::A4).pages(2, |ui, page| {
    ui.heading(format!("Page {}", page + 1));
})?;
report.save("report.pdf")?;
```

The pages are pictures, so their text cannot be selected.
