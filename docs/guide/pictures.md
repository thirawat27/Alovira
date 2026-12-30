# Icons, images and games

[The guide](README.md) ·
[Icons](#icons) ·
[Images](#images) ·
[Inside of a game](#inside-of-a-game)

## Icons

`Icon` has 108 icons, which stay sharp in every size and take the color of the text around them:

![All built in icons with their names](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/icons.png)

Make your own with `Icon::line` or `Icon::solid`. They go everywhere the built in ones go:

```rust
use alovira::prelude::*;

const TENT: Icon = Icon::line("Camping", "M12 4.5L21 19.5H3ZM8.5 19.5L12 13L15.5 19.5");

fn trip(ui: &mut Ui) {
    ui.add(Button::new("Plan a trip").icon(TENT));
}
```

- The path is what stands in the `d` of an SVG `<path>`, on a grid of 24 by 24. If a file has several,
  put them behind each other.
- Screen readers say the first text where a button has no other name.
- A mistake in a path panics in a debug build, so you see it the first time the icon is drawn.
- For a picture with colors of its own, use an image.
- `Icon::layers` puts several shapes on top of each other, and can cut holes into those below.
- `icon.weight(0.7)` has thinner lines, and `icon.weight(1.3)` thicker ones. It works for every icon.

### More icons

There are 2,620 of them in a crate of their own, which costs nothing until you ask for it:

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

The program only holds the icons it uses. [All of them with their names](../../crates/alovira-icons#readme)
are in the README of the crate, next to the SVG files they are made from. The files of the
[showcase](showcase.md#showcase) have a page that finds them by their name. A click copies `icons::BELL_OFF`.

## Images

Upload the pixels once, 8 bit RGBA and row by row, and keep the `ImageId`. Any library can
decode the file. `Program::setup` runs before the first frame and is the right place:

```rust
use alovira::Context;
use alovira::prelude::*;

#[derive(Default)]
struct Gallery {
    picture: Option<ImageId>,
}

impl Program for Gallery {
    fn setup(&mut self, ctx: &mut Context) {
        let pixels = [15, 154, 108, 255].repeat(64 * 64);
        self.picture = ctx.add_image(64, 64, pixels);
    }

    fn ui(&mut self, ui: &mut Ui) {
        if let Some(picture) = self.picture {
            ui.wallpaper(picture, (64.0, 64.0));
            ui.image(picture, (200.0, 200.0), 16.0);
        }
    }
}
```

Glass needs something behind it to look like glass, so a wallpaper or a photo makes a big
difference. `ctx.remove_image` frees an image.

`ui.ctx.update_image(picture, width, height, pixels)` gives an image new pixels, for a film, a
camera or a drawing. Only the places that show it are drawn again. The example `live_image` fills
a whole window like this.

With the feature `webp`, `Animation::webp(bytes)` reads WebP files. A `Film` shows them, also when nothing in
them moves, and `pixels` hands out what `add_image` takes. Pictures of other formats come from a crate that
reads them, such as `image`.

Files that were dropped on the window are in `ui.ctx.input.files`.

## Inside of a game

A program that already draws with wgpu can put Alovira on top. `Embedded` takes the events, the
picture of the program and a place to draw, and leaves the window to you. It needs the feature
`unstable`, see [Versions](../../README.md#versions):

![A menu of glass that bends the hills behind it](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/embed.png)

```rust,no_run
use alovira::Embedded;
use alovira::prelude::*;
use alovira::wgpu::wgpu;
use alovira::winit::event::WindowEvent;

/// Once, at the start: `Embedded::new(&device, &queue, format)`.
fn on_event(ui: &mut Embedded, e: &WindowEvent, scale: f64) {
    if ui.window_event(e, scale) {
        return; // It was meant for the menu.
    }
    // Your game reacts here.
}

fn draw(ui: &mut Embedded, game: &wgpu::TextureView, screen: &wgpu::TextureView) {
    ui.set_backdrop(Some(game));
    let painted = ui.draw(screen, (1280, 720), 1.0, &mut |ui: &mut Ui| {
        ui.padded(20.0, |ui| ui.button("Resume"));
    });
    // `painted` has the shape of the pointer, and when the next frame is needed.
    _ = painted.cursor;
}
```

- It needs the same version of wgpu as Alovira, which is 31. `alovira::wgpu::wgpu` is that one.
- Draw the game into a texture with `TEXTURE_BINDING`, in a format that is not sRGB.
- Other windows than those of winit hand in `Event`s with `ui.event(…)`.
- `ui.renderer.set_texture(image, &view)` shows any other texture of yours in a widget. The name
  comes from `ui.ctx.new_image()`.

`cargo run --release -p alovira --example embed --features unstable` is a whole program with its own window.
