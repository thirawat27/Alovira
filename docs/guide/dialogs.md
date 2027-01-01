# Dialogs, menus and what floats

[The guide](README.md) ·
[Dialogs and menus](#dialogs-and-menus) ·
[Floating](#floating)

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
| `MenuItem::new(label).submenu(ui, …)` | An item that opens another menu, in any of them |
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
[language of the theme](theme.md#words), or that of `.names(CalendarNames::THAI)`, which has the years of the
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
