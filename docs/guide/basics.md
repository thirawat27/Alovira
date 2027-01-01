# Basics

[The guide](README.md) ·
[How it works](#how-it-works) ·
[Layout](#layout) ·
[Background work](#background-work) ·
[Settings](#settings) ·
[Building](#building) ·
[Troubleshooting](#troubleshooting)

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
| `ui.list(…)` `ui.reveal(…)` | What comes and goes makes room with motion, see [Motion](motion.md#motion) |
| `ui.transformed(…)` | Turned, scaled or moved, see [Motion](motion.md#motion) |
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

## Background work

The function that draws should return quickly. A `Task` does slow work in a thread and wakes the window when it is
done:

```rust
use alovira::{Task, prelude::*};

#[derive(Default)]
struct Loader {
    task: Task<String>,
    text: String,
}

impl Program for Loader {
    fn ui(&mut self, ui: &mut Ui) {
        if ui.button("Load").clicked() {
            self.task.start(ui.ctx, || "Something that took long".into());
        }
        if let Some(text) = self.task.take(ui.ctx) {
            self.text = text;
        }
        if self.task.is_running() {
            ui.spinner();
        }
        ui.label(&self.text);
    }
}
```

The thread owns what its closure uses, so give it copies with `move ||`. The result can be anything, such as a
`Result` for what may go wrong. For threads of your own, such as one that sends something again and again, clone
`ui.ctx.waker` and call `wake` when there is something new. Otherwise the window keeps sleeping.

For a clock or a timer, ask for the next frame with `ui.ctx.request_repaint_after(duration)`.

## Settings

A `Store` keeps what the user chose from one start to the next, in the folder that the system has for this, or in the
browser:

```rust,no_run
use alovira::{Store, prelude::*};

fn main() -> Result<(), Error> {
    let mut store = Store::open("My program");
    let mut volume = store.get("volume").unwrap_or(0.5);

    alovira::run("My program", move |ui| {
        if ui.slider("Volume", &mut volume, 0.0..=1.0).released {
            store.set("volume", volume);
            if let Err(e) = store.save() {
                ui.toast(format!("The settings were not saved: {e}"));
            }
        }
    })
}
```

It takes everything that can be written as text and read from it. `Store::folder` tells where that is, for files of
your own and for `App::remember`. Everybody at the computer can read it, so it is no place for passwords.

## Building

These make the finished program about a fifth smaller. It takes longer to build, and `abort` means
that a panic ends the program at once, also when it happens on another thread:

```toml
[profile.release]
lto = "thin"
codegen-units = 4
panic = "abort"
```

With the feature `live` there is a program that builds yours again whenever its files change, and starts it anew once
that worked:

```sh
cargo install alovira --features live
alovira-live
```

## Troubleshooting

`ui.ctx.set_inspecting(true)` shows what the pointer is on, how large it is, its id, and what the
last frame cost. It sees what screen readers get, so a widget that is missing there is missing for
them as well.

`Rewind` keeps every state of your program, so you can go back through them one by one and see what the window
showed. Your state needs `Clone` and `PartialEq`:

```rust
use alovira::prelude::*;

#[derive(Clone, Default, PartialEq)]
struct Notes {
    lines: Vec<String>,
}

fn window(ui: &mut Ui, past: &mut Rewind<Notes>, notes: &mut Notes) {
    if ui.ctx.input.take_shortcut('r') {
        past.set_open(!past.is_open());
    }
    past.show(ui, notes, |ui, notes| {
        if ui.button("Add a line").clicked {
            notes.lines.push(String::new());
        }
    });
}
```

The arrow keys go from one state to the next, Escape leaves, and "Go on here" continues with the state that is
shown. Leave it out of the program that you give to others: it compares and copies the state.

| | |
|---|---|
| The window does not open | `run` returns an error that says why, and `Error::kind` tells it to the program. Most often the driver of the graphics card is too old |
| It is slow while I develop | Optimize the dependencies, see [Install](../../README.md#install), or use `--release` |
| A widget loses its state, or two share it | Put it into `ui.keyed(key, …)`, or give a button with a changing label an `.id(…)` |
| Glass looks flat | It needs something behind it, see [Images](pictures.md#images) |
| New data only shows when the mouse moves | Wake the window, see [Background work](#background-work) |
| The processor is busy while nothing moves | Something asks for frames all the time. Set the environment variable `ALOVIRA_TRACE` to a file name to get one line per frame with its cost, and the input that led to it if there was any. It also tells when the graphics card was gone |
