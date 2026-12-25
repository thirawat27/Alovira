# Upgrading

What to change in a program when it moves to a new version. The
[changelog](../CHANGELOG.md) tells everything else that is new.

## From 0.8 to 0.9

Programs look and work the same. What changes is how some code is written, so that later versions can
add things without breaking it. The compiler points at every place. A program that only uses `run`,
`App` and widgets most likely needs nothing but the new number:

```sh
cargo add alovira@0.9
```

### Words of another language

Before:

```rust,ignore
static GERMAN: Words = Words { search: "Suchen", close: "Schließen", ..Words::ENGLISH };
```

After:

```rust
use alovira::prelude::*;

static GERMAN: Words = {
    let mut words = Words::ENGLISH;
    words.search = "Suchen";
    words.close = "Schließen";
    words
};
```

### Themes, materials and other structs

Before:

```rust,ignore
let theme = Theme { accent: Color::ORANGE, roundness: 0.5, ..Theme::dark() };
const ICE: Material = Material { blur: 1.5, refraction: 30.0, ..Material::CLEAR };
```

After:

```rust
use alovira::prelude::*;

let mut theme = Theme::dark();
theme.accent = Color::ORANGE;
theme.roundness = 0.5;

const ICE: Material = {
    let mut ice = Material::CLEAR;
    ice.blur = 1.5;
    ice.refraction = 30.0;
    ice
};
```

The same goes for `Finish`, `Glass`, `Mark`, `TextStyle`, `CalendarNames`, `Response` and `AccessNode`.
`Mark`, `TextStyle` and `AccessNode` have methods for most of it, such as
`Mark::BOLD.and(Mark::color(Color::RED))`. `Vec2`, `Rect`, `Color`, `Motion`, `Surface`, `Mask`
and `Outline` are written as before.

### `match`

An enum that may get more values needs a last arm.

Before:

```rust,ignore
match event {
    GridEvent::Sorted(sort) => println!("{sort:?}"),
    GridEvent::Opened(row) | GridEvent::Turned(row) => println!("{row}"),
    GridEvent::Edited(cell, text) => println!("{cell:?} {text}"),
}
```

After:

```rust
# use alovira::prelude::*;
# fn react(event: GridEvent) {
match event {
    GridEvent::Sorted(sort) => println!("{sort:?}"),
    GridEvent::Opened(row) | GridEvent::Turned(row) => println!("{row}"),
    GridEvent::Edited(cell, text) => println!("{cell:?} {text}"),
    _ => {}
}
# }
```

These are `GridEvent`, `Key`, `Event`, `Role`, `AccessRequest`, `Cursor`, `Sense`, `Order`, `Corners`,
`Paint`, `Length`, `Weight`, `Power` and `Quality`.

### wgpu and winit

`Embedded`, `Painted`, `cursor_icon`, `Program::window_created`, `alovira::wgpu` and `alovira::winit`
need a feature now, because they change whenever wgpu or winit do.

Before:

```toml
alovira = "0.8"
```

After:

```toml
alovira = { version = "0.9", features = ["unstable"] }
```

`Headless::renderer` is a method now and needs the same feature: `window.renderer().full_redraw = true`.

### Errors

`Headless::new` returns the `Error` that `run` returns, and it tells what went wrong. `?` works as before.

Before:

```rust,ignore
if let Err(e) = alovira::run("Player", ui) {
    // Only a text.
    eprintln!("{e}");
}
```

After:

```rust,no_run
use alovira::ErrorKind;

if let Err(e) = alovira::run("Player", |ui| ()) {
    match e.kind() {
        ErrorKind::GraphicsCard => eprintln!("Please update the driver of your graphics card. {e}"),
        _ => eprintln!("{e}"),
    }
}
```

### Insides

What only Alovira itself needs is no longer in `alovira`: `DrawList`, `Draw`, `Op`, `Glyph`, `GlyphKey`,
`GlyphImage` and `Measurement`, and the modules that had nothing else than what `alovira` has directly,
such as `alovira::theme::Theme`, which is `alovira::Theme`.

Before:

```rust,ignore
use alovira::paint::Op;
use alovira::theme::Theme;
```

After, with the feature `unstable` for the first:

```rust
use alovira::Theme;
# #[cfg(feature = "unstable")]
use alovira::internals::paint::Op;
```

If you need one of them for something that `alovira` cannot do, please open an issue.
