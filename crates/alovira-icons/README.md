# alovira-icons

[![crates.io](https://img.shields.io/crates/v/alovira-icons.svg)](https://crates.io/crates/alovira-icons)
[![docs.rs](https://img.shields.io/docsrs/alovira-icons)](https://docs.rs/alovira-icons)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0f9a6c)](https://github.com/thirawat27/Alovira/blob/main/LICENSE)

2,620 icons for the [Alovira](https://github.com/thirawat27/Alovira) UI framework, in one style and with soft corners.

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

If you write widgets on top of `alovira-core`, depend on this crate directly.

Each icon is a constant, so a program only holds those it uses. They stay sharp in every size, take
the color of the text around them, and tell screen readers what they show.

## Names

About 950 are drawings of their own. The others are made from them, so you can guess their names:

| | |
|---|---|
| `BELL` `BELL_SOLID` | Lines, and filled |
| `STAR` `STAR_LINE` | Ten icons are filled by themselves and have an outline instead |
| `CIRCLE_PLUS` `CIRCLE_PLUS_SOLID` `SQUARE_PLUS` `SQUARE_PLUS_SOLID` | In a frame |
| `DOCUMENT_PLUS` | With a small mark: `PLUS` `MINUS` `CLOSE` `CHECK` `UPLOAD` `DOWNLOAD` `SHARE` `ALERT` `CLOCK` `SEARCH` `HEART` `STAR` `EDIT` `LOCK` `GEAR` `USER` `LINK` `REFRESH` `HELP` `BOLT` `SPARKLE` |
| `BELL_OFF` | Crossed out |

`BELL.weight(0.7)` has thinner lines, and `BELL.weight(1.3)` thicker ones, to go with light or bold text.

The icons of `alovira::Icon` are here as well, such as `SAVE` for `Icon::Save`. `ALL` is a list of
everything with the names, for a program in which the user picks one. Such a program is about 0.6 MB larger.

![All icons with their names](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/all-icons.png)

## Change or add one

The drawings are SVG files in [`svg`](https://github.com/thirawat27/Alovira/tree/main/crates/alovira-icons/svg), which
browsers and drawing programs open. This turns them into `src/list.rs`:

```sh
python crates/alovira-icons/convert.py
```

A file has a `<title>` for screen readers and `<path>` elements on a grid of 24 by 24. Programs that
use the icons do not read any SVG.

## The other crates

| Crate | |
|---|---|
| [`alovira`](https://crates.io/crates/alovira) | What programs depend on |
| [`alovira-core`](https://crates.io/crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-widgets`](https://crates.io/crates/alovira-widgets) | The widgets |
| [`alovira-wgpu`](https://crates.io/crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-shell`](https://crates.io/crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |

Rust 1.92 or newer. Licensed under [Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE).
