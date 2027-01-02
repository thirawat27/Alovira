# Windows and the desktop

[The guide](README.md) ·
[Window and icon](#window-and-icon) ·
[More of the desktop](#more-of-the-desktop)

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
  [The showcase](../../examples/showcase/build.rs) shows how to link one.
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

### What a window does

`ui.ctx.command(…)` asks something of the window, and `ui.ctx.window_state()` tells whether it is maximized, fills the
screen or is in the task bar:

```rust
use alovira::context::Command;
use alovira::input::Key;
use alovira::prelude::*;

fn keys(ui: &mut Ui) {
    if ui.ctx.input.take_key(Key::F(11)) {
        let full = ui.ctx.window_state().full_screen;
        ui.ctx.command(Command::FullScreen(!full));
    }
    // Ctrl and plus, minus or zero show everything larger, smaller and as usual.
    ui.ctx.zoom_with_keys();
}
```

| Command | |
|---|---|
| `FullScreen(bool)` | Fills the screen, or not any more |
| `RequestAttention` | Asks the user to look at the window, for example with its button in the task bar |
| `SetSize(size)`, `SetPosition(x, y)` | Changes the size of the content in points, and the place in pixels. Wayland decides about the place itself |
| `HideFromCapture(bool)` | Leaves the window out of pictures of the screen, on Windows and macOS |
| `Minimize`, `ToggleMaximized`, `KeepOnTop(bool)` | What their names say |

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

### Files, pictures, tray and messages

These need more libraries, so each is a feature that is off until you ask for it:

```sh
cargo add alovira --features dialogs,drag-files,clipboard-images,tray,notifications
```

| Feature | |
|---|---|
| `dialogs` | `ui.ctx.choose_files(FileDialog::open("photo"))` opens the window of the system in which files are picked. `ui.ctx.chosen_files("photo")` has the answer in a later frame, and an empty one when the user changed their mind |
| `drag-files` | `ui.button("Report").drag_files(ui, \|\| [&report])` lets the user pull files out of the window, to a folder or into another program, which gets copies. Windows and macOS can do it, and elsewhere nothing happens. On Windows the program stands still until the user lets go. Files that come in are in `ui.ctx.input.files`, without a feature |
| `clipboard-images` | `ui.ctx.copy_image(width, height, rgba)` puts a picture on the clipboard. `ui.ctx.pasted_image()` has the one that the user pasted, unless there was text as well. Phones and browsers only share text |
| `tray` | `App::tray(Tray::new("Player").item("pause", "Pause"))` puts an icon with a menu next to the clock, or into the menu bar on macOS. `ui.ctx.tray_item_clicked("pause")` tells when it was chosen. With `Tray::keep_running` the program goes on when its window closes |
| `notifications` | `ui.ctx.notify("Done", "All pictures are saved")` shows a message of the system. On Windows, set `App::id` for the name and the icon of your program |

`cargo run -p alovira --example desktop --all-features` has all of them. On Linux they talk to the
desktop, which needs a portal for files, and something that shows a tray.
