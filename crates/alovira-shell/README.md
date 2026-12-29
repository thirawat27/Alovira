# alovira-shell

[![crates.io](https://img.shields.io/crates/v/alovira-shell.svg)](https://crates.io/crates/alovira-shell)
[![docs.rs](https://img.shields.io/docsrs/alovira-shell)](https://docs.rs/alovira-shell)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0f9a6c)](https://github.com/thirawat27/Alovira/blob/main/LICENSE)

Runs programs made with the [Alovira](https://github.com/thirawat27/Alovira) UI framework: in a window, inside of another program,
or without any window for tests and pictures.

> **Making an app? Use [`alovira`](https://crates.io/crates/alovira) instead.** It has all of this in it.
>
> This crate is a part of `alovira`, and there is little reason to use it alone. It has a page here
> because crates.io needs every part.

| | |
|---|---|
| `App` | A window with its size, icon and theme. It sleeps while nothing moves |
| `Embedded` | Draws into the window of another program, such as a game with its own `wgpu`. Needs the feature `unstable` |
| `Headless` | The same program with a simulated clock and real pictures, but no window |
| `Program` | The trait of a program that keeps its state in a struct. A function is one as well |
| `MenuBar` | Menus at the top of the window, or of the screen on macOS |

The manual shows how to use them: [a first program](https://github.com/thirawat27/Alovira#first-program),
[inside of a game](https://github.com/thirawat27/Alovira/blob/main/docs/guide/pictures.md#inside-of-a-game),
[menus](https://github.com/thirawat27/Alovira/blob/main/docs/guide/desktop.md#menus) and
[testing](https://github.com/thirawat27/Alovira/blob/main/docs/guide/own.md#testing). The features `dialogs`, `tray`,
`notifications` and `unstable` are those of `alovira`.

## The other crates

| Crate | |
|---|---|
| [`alovira`](https://crates.io/crates/alovira) | Everything below, and what programs depend on |
| [`alovira-core`](https://crates.io/crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-widgets`](https://crates.io/crates/alovira-widgets) | The widgets |
| [`alovira-wgpu`](https://crates.io/crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-icons`](https://crates.io/crates/alovira-icons) | More than 2,500 icons |

All of them have the same version, and are made to be used together. The [guide](https://github.com/thirawat27/Alovira/blob/main/docs/guide/README.md) shows
everything with examples, and the [changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) tells what is new.

Rust 1.92 or newer. Licensed under [Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE).
