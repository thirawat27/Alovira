# alovira-core

[![crates.io](https://img.shields.io/crates/v/alovira-core.svg)](https://crates.io/crates/alovira-core)
[![docs.rs](https://img.shields.io/docsrs/alovira-core)](https://docs.rs/alovira-core)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0f9a6c)](https://github.com/thirawat27/Alovira/blob/main/LICENSE)

The part of the [Alovira](https://github.com/thirawat27/Alovira) UI framework that knows nothing about windows or graphics
cards: layout, input, text, motion and the list of things to draw.

> **Making an app? Use [`alovira`](https://crates.io/crates/alovira) instead.** It has all of this in it.
>
> This crate is for you if you write widgets that others can add to their programs, or want to draw
> Alovira with something other than `wgpu`.

```sh
cargo add alovira-core
```

## What is in it

| | |
|---|---|
| `Ui` `Widget` `Response` | Places widgets below and next to each other, and tells what happened to them |
| `Context` | What stays between frames: input, focus, springs, state and the theme |
| `Painter` `Paint` `Glass` | Shapes, lines, icons, text, images, shadows and glass |
| `TextEngine` `TextStyle` `Span` | Text in any script, with styles for parts of it |
| `Theme` `Material` `Finish` | Colors, and what glass is made of |
| `Spring` `Motion` | Motion that can be interrupted and keeps its speed |
| `Track` `Easing` | Motion with a time for each part |
| `Color` `Rect` `Vec2` `Corners` `Insets` | Color and geometry |

## A widget of your own

It takes space, asks what happened there, and paints:

```rust
use alovira_core::{Color, Corners, Motion, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

/// A lamp that is switched with a click, and grows while it is on.
struct Lamp<'a>(&'a mut bool);

impl Widget for Lamp<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name("lamp");
        let r = ui.allocate_response(id, vec2(32.0, 32.0), Sense::Click);
        *self.0 ^= r.clicked;
        let (size, color) = if *self.0 { (28.0, Color::ORANGE) } else { (18.0, Color::GREEN) };
        let size = ui.ctx.animate(id.with("size"), size, Motion::BOUNCY);
        let place = Rect::from_center_size(r.rect.center(), Vec2::splat(size));
        ui.painter().fill(place, Corners::Capsule, color);
        r
    }
}

fn room(ui: &mut Ui, on: &mut bool) {
    ui.add(Lamp(on));
}
```

The window sleeps again by itself once the spring arrives.

## Draw it with something else

`Context::run` takes what the user did and returns a `FrameOutput`: the list of things to draw, when
the next frame is wanted, and what the window should do, such as to change its cursor.
[`alovira-wgpu`](https://crates.io/crates/alovira-wgpu) draws this list, and
[`alovira-shell`](https://crates.io/crates/alovira-shell) carries out the rest.

Nobody has written another renderer yet. If you do, please open an issue when something is in the way.

## Features

`dialogs`, `tray` and `notifications` add the calls of the same name to `Context`. They do nothing
without `alovira-shell`, so turn them on in `alovira`.

## The other crates

| Crate | |
|---|---|
| [`alovira`](https://crates.io/crates/alovira) | Everything below, and what programs depend on |
| [`alovira-widgets`](https://crates.io/crates/alovira-widgets) | The widgets |
| [`alovira-wgpu`](https://crates.io/crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-shell`](https://crates.io/crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |
| [`alovira-icons`](https://crates.io/crates/alovira-icons) | More than 2,500 icons |

All of them have the same version, and are made to be used together. The [guide](https://github.com/thirawat27/Alovira/blob/main/docs/guide/README.md) shows
everything with examples, and the [changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) tells what is new.

Rust 1.92 or newer. Licensed under [Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE).
