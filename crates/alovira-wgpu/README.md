# alovira-wgpu

[![crates.io](https://img.shields.io/crates/v/alovira-wgpu.svg)](https://crates.io/crates/alovira-wgpu)
[![docs.rs](https://img.shields.io/docsrs/alovira-wgpu)](https://docs.rs/alovira-wgpu)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0f9a6c)](https://github.com/thirawat27/Alovira/blob/main/LICENSE)

Draws the interfaces of the [Alovira](https://github.com/thirawat27/Alovira) UI framework with
[`wgpu`](https://crates.io/crates/wgpu), with glass that bends, blurs and tints what lies behind it.

> **Making an app? Use [`alovira`](https://crates.io/crates/alovira) instead.** To draw Alovira inside of a
> game, its `Embedded` does all of this for you, and takes the input as well.
>
> This crate may change in every version, because wgpu does.
>
> This crate is for you if your program has its own `wgpu` and its own input, and you want to decide
> yourself when and where Alovira is drawn.

```sh
cargo add alovira-wgpu alovira-core
```

`Renderer` works with any device and draws into any texture. Hand it what `Context::run` returned:

```rust,no_run
use alovira_core::Context;
use alovira_core::context::{FrameOutput, Viewport};
use alovira_wgpu::{Renderer, wgpu};

fn renderer(device: &wgpu::Device, queue: &wgpu::Queue) -> Renderer {
    Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm)
}

fn paint(
    renderer: &mut Renderer,
    target: &wgpu::TextureView,
    viewport: Viewport,
    ctx: &mut Context,
    output: &FrameOutput,
) {
    // Images come and go with these.
    output.commands.iter().for_each(|c| renderer.apply(c));
    renderer.render(target, viewport, output, &mut ctx.text);
}
```

- `Renderer::prepare` tells whether the picture has changed. When it has not, skip `Renderer::draw`.
- `Renderer::take_measurements` tells what lies below glass, for `Context::set_measurement`. Draw again when
  `Renderer::needs_another_frame` says that the card was too busy to measure it.
- `Renderer::see_through` is for windows and pictures that are transparent where nothing is drawn.
- `Renderer::set_texture` shows a texture of your own, such as the scene of a game.
- `Quality` says how much work glass may be, and `Stats` what a frame took.
- `Gpu` opens a device for programs that do not have one, and `read_pixels` reads a texture back.

Alovira needs a card with Vulkan, Metal or DirectX 12. This crate exports the `wgpu` that it uses, so
that yours has the same version.

![Glass drops bend what lies behind them](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/drops.webp)

## The other crates

| Crate | |
|---|---|
| [`alovira`](https://crates.io/crates/alovira) | Everything below, and what programs depend on |
| [`alovira-core`](https://crates.io/crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-widgets`](https://crates.io/crates/alovira-widgets) | The widgets |
| [`alovira-shell`](https://crates.io/crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |
| [`alovira-icons`](https://crates.io/crates/alovira-icons) | More than 2,500 icons |

All of them have the same version, and are made to be used together. The [guide](https://github.com/thirawat27/Alovira/blob/main/docs/guide/README.md) shows
everything with examples, and the [changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) tells what is new.

Rust 1.92 or newer. Licensed under [Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE).
