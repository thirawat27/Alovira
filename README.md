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
- **More than 100 widgets:** tables for any number of rows, charts, forms, a code editor, nodes, maps, calendars,
  boards, docks, dialogs, QR codes and a keyboard for the screen of a shop.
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
| [In a browser](https://github.com/thirawat27/Alovira/blob/main/docs/guide/web.md) | A program in a page, and what is different there |
| [On phones](https://github.com/thirawat27/Alovira/blob/main/docs/guide/phones.md) | A program on Android and iOS, and what is different there |
| [Own widgets and tests](https://github.com/thirawat27/Alovira/blob/main/docs/guide/own.md) | Widgets of your own, and tests without a window |
| [Showcase](https://github.com/thirawat27/Alovira/blob/main/docs/guide/showcase.md) | Fourteen small apps to try and to copy from |

[docs.rs](https://docs.rs/alovira) has every type, and the
[changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) what is new.

## Features

| Feature | |
|---|---|
| `icons` | More than 2,500 icons in `alovira::icons` |
| `dialogs` `tray` `notifications` | File dialogs, an icon next to the clock, and messages of the system |
| `drag-files` `clipboard-images` | Pull files out of the window, and copy and paste pictures |
| `theme-files` | Themes in TOML files, which are read again when they change |
| `print` `pdf` | Draw pages and save them as PDF files, and show PDF files |
| `webp` | Show WebP files, also those that move |
| `live` | The program `alovira-live`, which starts yours again whenever its files change |
| `mcp` | An assistant on the same computer sees your program and uses it, while you develop it |
| `web` | Runs in browsers that have WebGPU |
| `android` | Runs on Android |
| `android-screen-reader` | Lets TalkBack and others into a program on Android, which nobody tried on a device yet |
| `unstable` | What belongs to wgpu and winit. It may change in every version |

## Showcase

[Fourteen small apps](https://github.com/thirawat27/Alovira/blob/main/docs/guide/showcase.md) in one window. Their code is a good place to copy from:

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
```

[![Glass, looks, cards, icons, charts, a map, a spreadsheet and an assistant, one after the other](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/tour.webp)](https://github.com/thirawat27/Alovira/blob/main/assets/motion/showcase.mp4)

[The whole film](https://github.com/thirawat27/Alovira/blob/main/assets/motion/showcase.mp4) shows all of it in five minutes.

| | |
|---|---|
| **Music**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/queue.webp" width="400" alt="Songs line up, one is taken out, and the next one plays"> | **Weather**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp" width="400" alt="Another city, one more on the list, and Fahrenheit"> |
| **Photos**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp" width="400" alt="Pictures get a tint and more light"> | **Glass**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp" width="400" alt="Glass that bends more, magnifies and turns thick"> |
| **Dashboard**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/dashboard.webp" width="400" alt="A dashboard with lines, prices, a histogram and dots"> | **Map**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/map.webp" width="400" alt="Bangkok on a map of OpenStreetMap, with pins and pipes"> |
| **Nodes**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/nodes.webp" width="400" alt="Pumps, tanks and filters as nodes that are linked"> | **Code**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/code.webp" width="400" alt="Code with colors, numbers and blocks that fold"> |
| **Styles**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/styles.webp" width="400" alt="Six of the styles: flat, bold, soft, editorial, terminal and compact"> | **Materials**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png" width="400" alt="The same settings made of six materials"> |

[More pictures](https://github.com/thirawat27/Alovira/blob/main/docs/guide/showcase.md) are in the guide.

## Versions

Until 1.0, a new number in the middle may break programs, such as 0.12 to 0.13. The last number never does.
[Upgrading](https://github.com/thirawat27/Alovira/blob/main/docs/upgrading.md) shows what to change, and [Versions](https://github.com/thirawat27/Alovira/blob/main/docs/versions.md) what is promised.

## Contributing

Contributions are welcome. [CONTRIBUTING.md](https://github.com/thirawat27/Alovira/blob/main/CONTRIBUTING.md) tells where things are, which checks to run, and how
to add a widget.

## License

[Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE)
