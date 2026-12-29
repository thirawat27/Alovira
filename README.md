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

### The twelve apps

| | |
|---|---|
| **Music**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/queue.webp" width="400" alt="Songs line up, one is taken out, and the next one plays"> | **Messages**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/messages.webp" width="400" alt="A message is sent and answered"> |
| **Weather**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp" width="400" alt="Another city, one more on the list, and Fahrenheit"> | **Photos**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp" width="400" alt="Pictures get a tint and more light"> |
| **Tasks**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/tasks.webp" width="400" alt="Cards in the columns of a board"> | **Files**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/files.webp" width="400" alt="A long list of files, and what is known about one of them"> |
| **Nursery**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/nursery.webp" width="400" alt="A large table, an order, panes to arrange and a guide"> | **Club**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/club.webp" width="400" alt="The calendar of a rowing club"> |
| **Bakery**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/bakery.webp" width="400" alt="Rings, a funnel and a map of what is sold"> | **Waterworks**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/nodes.webp" width="400" alt="Pumps, tanks and filters as nodes that are linked"> |
| **Settings**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/settings.webp" width="400" alt="Switches, a color, and everything turns dark"> | **Glass**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp" width="400" alt="Glass that bends more, magnifies and turns thick"> |

### For work

| | |
|---|---|
| **Dashboard**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/dashboard.webp" width="400" alt="A dashboard with lines, prices, a histogram and dots"> | **Map**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/map.webp" width="400" alt="Bangkok on a map of OpenStreetMap, with pins and pipes"> |
| **Table and properties**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/pumps.webp" width="400" alt="A table with filters and sums, and the properties of a row"> | **Code**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/code.webp" width="400" alt="Code with colors, numbers and blocks that fold"> |
| **Form and print**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/report.webp" width="400" alt="A form, and the page that it prints"> | **Charts and lists**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/greenhouse.png" width="400" alt="A list with a row pulled aside, beside a picture of a plant and two charts"> |

### Up close

| | |
|---|---|
| **Shelf of records**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/records.webp" width="400" alt="Records fly from the shelf to the player in an app made with Alovira"> | **Touch**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp" width="400" alt="A finger throws a shelf of records, taps one and pulls a slider"> |
| **Windows inside**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/windows.webp" width="400" alt="A note is moved, resized, written and folded"> | **Icons by name**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/icons.webp" width="400" alt="Icons are found by their name, and one is copied"> |
| **Calendar**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dates.webp" width="400" alt="The first and the last day are chosen in a calendar"> | **Markdown**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/guide.webp" width="400" alt="A finger throws a page made with Markdown"> |
| **Glass drops**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/drops.webp" width="400" alt="Glass drops bend what lies behind them"> | **Inspector**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/inspector.webp" width="400" alt="The inspector tells what the pointer is on"> |
| **Glass in your own renderer**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/embed.png" width="400" alt="A menu of glass that bends the hills behind it"> | **Built in icons**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/icons.png" width="400" alt="All built in icons with their names"> |
| **Panes**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/panes.webp" width="400" alt="Panes are dragged to other places"> | **Banner and filters**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/status.webp" width="400" alt="A banner is closed and filters are chosen"> |
| **Slider and switch**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/controls.webp" width="400" alt="A slider and a switch change a picture"> | **Sorting a table**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/table.webp" width="400" alt="A table is sorted, and a name in it is written anew"> |
| **Form**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/form.webp" width="400" alt="A form that finds places and suggests words"> | **Writing**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/writing.webp" width="400" alt="Words turn bold, and a line of code is added"> |
| **Drops that split**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/share.webp" width="400" alt="A button splits into three drops and back"> | **Board**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/board.webp" width="400" alt="Dragging cards on a board"> |

### Styles and materials

| | |
|---|---|
| **Styles**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/styles.webp" width="400" alt="Six of the styles: flat, bold, soft, editorial, terminal and compact"> | **Materials**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png" width="400" alt="The same settings made of six materials"> |
| **Changing the material**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/materials.webp" width="400" alt="The whole window changes its material"> | **Dock**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dock.webp" width="400" alt="Pulling the glass mark along the dock"> |

## Versions

Until 1.0, a new number in the middle may break programs, such as 0.11 to 0.12. The last number never does.
[Upgrading](https://github.com/thirawat27/Alovira/blob/main/docs/upgrading.md) shows what to change, and [Versions](https://github.com/thirawat27/Alovira/blob/main/docs/versions.md) what is promised.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](https://github.com/thirawat27/Alovira/blob/main/CONTRIBUTING.md) tells where things are, which checks to run, and how
to add a widget.

## License

[Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE)
