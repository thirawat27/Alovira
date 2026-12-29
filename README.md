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

Alovira draws everything on the graphics card. You describe the window in one plain function, and it takes care of
layout, motion, text, input and screen readers.

- **Real glass** that refracts, blurs and tints what lies behind it. Or paper, ceramic, fabric, flat, and more.
- **One theme for a whole project:** seven ready styles, your own colors, corners and lines, in code or in a file.
- **More than 90 widgets:** tables for any number of rows, charts, forms, a code editor, nodes, maps, calendars,
  boards, docks and dialogs.
- **Text in every script**, with input methods, emoji, and words that wrap right in Thai, Lao, Khmer and Burmese.
- **Motion on springs** that can be interrupted at any time. A window that rests draws no frames.
- **For everyone:** screen readers, the keyboard, touch, and layouts that fit every width.
- **Safe and testable:** no `unsafe` code, and tests that click and take pictures without a window.

## Install

```sh
cargo add alovira
```

It needs Rust 1.92 and a card with Vulkan, Metal or DirectX 12. It is developed and used on Windows 11. On macOS and
Linux machines test every change, but nobody has used it there yet.

Debug builds of the graphics and text libraries are slow. This in your `Cargo.toml` helps:

```toml
[profile.dev.package."*"]
opt-level = 3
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

Data is a plain value that a widget gets as `&mut`, and what a widget returns tells whether it was clicked or
changed. There are no messages and no widget objects to keep.

## Guide

| | |
|---|---|
| [Basics](https://github.com/thirawat27/Alovira/blob/main/docs/guide/basics.md) | How programs are made, layout for every width, work on other threads, and help when something is wrong |
| [Widgets](https://github.com/thirawat27/Alovira/blob/main/docs/guide/widgets.md) | All widgets with their options, forms, large tables, code, nodes, maps and documents |
| [Dialogs, menus and what floats](https://github.com/thirawat27/Alovira/blob/main/docs/guide/dialogs.md) | Dialogs, menus, drawers, messages, and windows inside of the window |
| [Lists and motion](https://github.com/thirawat27/Alovira/blob/main/docs/guide/motion.md) | Lists that move, dragging, springs, and what is turned and scaled |
| [Look and theme](https://github.com/thirawat27/Alovira/blob/main/docs/guide/theme.md) | Styles, one theme for a whole project, corners and lines, theme files, words, glass and other materials |
| [Icons, images and games](https://github.com/thirawat27/Alovira/blob/main/docs/guide/pictures.md) | More than 2,500 icons, images, and Alovira inside of a program with its own wgpu |
| [Keyboard and touch](https://github.com/thirawat27/Alovira/blob/main/docs/guide/input.md) | Shortcuts, focus, fingers and touch pads |
| [Windows and the desktop](https://github.com/thirawat27/Alovira/blob/main/docs/guide/desktop.md) | Icon and size, several windows, menus, file dialogs, the tray and messages |
| [Own widgets and tests](https://github.com/thirawat27/Alovira/blob/main/docs/guide/own.md) | Widgets of your own, and tests without a window |
| [Showcase](https://github.com/thirawat27/Alovira/blob/main/docs/guide/showcase.md) | Twelve small apps to try and to copy from |

[docs.rs](https://docs.rs/alovira) has every type, and the
[changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) what is new.

## Features

| Feature | |
|---|---|
| `icons` | More than 2,500 icons in `alovira::icons` |
| `dialogs` `tray` `notifications` | File dialogs, an icon next to the clock, and messages of the system |
| `theme-files` | Themes in TOML files, which are read again when they change |
| `print` `pdf` | Draw pages and save them as PDF files, and show PDF files |
| `live` | The program `alovira-live`, which starts yours again whenever its files change |
| `unstable` | What belongs to wgpu and winit. It may change in every version |

## Showcase

[Twelve small apps](https://github.com/thirawat27/Alovira/blob/main/docs/guide/showcase.md) in one window. Their code is a good place to copy from:

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
```

![A tour through music, messages, photos, tasks, settings and glass](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/tour.webp)

**In motion**

| | |
|---|---|
| ![Pulling the glass mark along the dock](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dock.webp) | ![A button splits into three drops and back](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/share.webp) |
| ![A slider and a switch change a picture](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/controls.webp) | ![Glass drops bend what lies behind them](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/drops.webp) |
| ![A note is moved, resized, written and folded](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/windows.webp) | ![The whole window changes its material](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/materials.webp) |
| ![Songs line up, one is taken out, and the next one plays](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/queue.webp) | ![Icons are found by their name, and one is copied](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/icons.webp) |
| ![A table is sorted, and a name in it is written anew](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/table.webp) | ![A form that finds places and suggests words](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/form.webp) |
| ![Words turn bold, and a line of code is added](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/writing.webp) | ![Panes are dragged to other places](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/panes.webp) |
| ![A banner is closed and filters are chosen](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/status.webp) | ![The inspector tells what the pointer is on](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/inspector.webp) |
| ![A finger throws a page made with Markdown](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/guide.webp) | ![The first and the last day are chosen in a calendar](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dates.webp) |
| ![A list with a row pulled aside, beside a picture of a plant and two charts](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/greenhouse.png) | ![All built in icons with their names](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/icons.png) |
| ![A menu of glass that bends the hills behind it](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/embed.png) | ![A finger throws a shelf of records, taps one and pulls a slider](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp) |
| ![Another city, one more on the list, and Fahrenheit](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp) | ![Glass that bends more, magnifies and turns thick](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp) |
| ![Pictures get a tint and more light](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp) | ![Switches, a color, and everything turns dark](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/settings.webp) |
| ![A large table, an order, panes to arrange and a guide](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/nursery.webp) | ![A message is sent and answered](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/messages.webp) |
| ![Dragging cards on a board](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/board.webp) |  |

**For work**

| | |
|---|---|
| ![Pumps, tanks and filters as nodes that are linked](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/nodes.webp) | ![A dashboard with lines, prices, a histogram and dots](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/dashboard.webp) |
| ![Bangkok on a map of OpenStreetMap, with pins and pipes](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/map.webp) | ![A table with filters and sums, and the properties of a row](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/pumps.webp) |
| ![Code with colors, numbers and blocks that fold](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/code.webp) | ![A form, and the page that it prints](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/report.webp) |

**Seven styles, and seven materials**

![Six of the styles: flat, bold, soft, editorial, terminal and compact](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/styles.webp)

![The same settings made of six materials](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png)

## Versions

Until 1.0, a new number in the middle may break programs, such as 0.11 to 0.12. The last number never does.
[Upgrading](https://github.com/thirawat27/Alovira/blob/main/docs/upgrading.md) shows what to change, and [Versions](https://github.com/thirawat27/Alovira/blob/main/docs/versions.md) what is promised.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](https://github.com/thirawat27/Alovira/blob/main/CONTRIBUTING.md) tells where things are, which checks to run, and how
to add a widget.

## License

[Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE)
