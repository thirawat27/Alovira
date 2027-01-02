# Upgrading

What to change in a program when it moves to a new version. The
[changelog](../CHANGELOG.md) tells everything else that is new.

| From | What to do |
|---|---|
| [0.14](#from-014-to-015) | Nothing. Arrow keys go where they point in Arabic and Hebrew |
| [0.13](#from-013-to-014) | Nothing. A finger that rests on a field opens a menu |
| [0.12](#from-012-to-013) | Nothing. Some texts have more contrast, and a narrow `TabBar` shows icons |
| [0.11](#from-011-to-012) | Nothing. Thai wraps between words, and two fingers zoom |
| [0.10](#from-010-to-011) | Nothing. A few keys and presses do something else |
| [0.9](#from-09-to-010) | Add `.changed()` or `.clicked()` to some widgets, and follow a few new names |
| [0.8](#from-08-to-09) | Change how themes, words and materials are written |

Go one version at a time, from the bottom of the table to the top. The compiler points at every place, and
where a name is only deprecated, its warning tells the new one.

## From 0.14 to 0.15

```sh
cargo add alovira@0.15
```

No code has to change. Look at these once:

- The left and right arrow keys go where they point in a field with Arabic or Hebrew. They went the other way.
- Screen readers say more: how tables and trees are built, which one of how many something is, and the text of a
  tooltip. Tests that compare all of `AccessNode` may see new fields.
- `Words` has `screen_reader`, the button that turns on screen readers in a browser. In a language of your own it stays
  English until you write it.

To go back, ask for the old version with `cargo add alovira@0.14`. Nothing that a program saves has changed. What
`Store` keeps is a file of its own, which the old version does not read.

## From 0.13 to 0.14

```sh
cargo add alovira@0.14
```

No code has to change. Look at these once:

- A finger that rests on a `TextField` opens a menu to cut, copy, paste and select everything. If the program gives
  the field a `context_menu`, only that one opens, as before.
- `Words` has `cut`, `paste` and `select_all`. In a language of your own they stay English until you write them.
- When the keyboard of a phone comes up, a `Scroll` moves to the field that is written into.

To go back, ask for the old version with `cargo add alovira@0.13`. Nothing that a program saves has changed.

## From 0.12 to 0.13

```sh
cargo add alovira@0.13
```

No code has to change. Look at these once:

- Hints in fields, options that are not chosen, and letters on colored buttons have more contrast. Pictures that
  your tests compare come out a little different.
- A `TabBar` with too little room for its names shows only the icons, and a tip tells the name.
- With `controls` in a theme file, what is held is made of the same as in a `Style`. On a flat style it may be glass
  now.
- `FilterTest::Is` only compares numbers when the whole text is one, and `>1,000` is a number too.
- A `ColorPicker` without `alpha` keeps the opacity of the color. It took that of a color of the palette before.

To go back, ask for the old version with `cargo add alovira@0.12`. Nothing that a program saves has changed.

## From 0.11 to 0.12

```sh
cargo add alovira@0.12
```

No code has to change, and a theme that you made looks as before. Look at these once:

- Thai, Lao, Khmer and Burmese wrap between words. A text may have more or fewer lines than before. Ctrl with an
  arrow key and a double click take one word, and not all up to the next space.
- Ctrl with the wheel, and two fingers, no longer scroll what is below when the widget there zooms. Only the new
  canvases, maps and pages, and charts with `zooms`, do that.
- A program gets about 370 KB larger, mostly from what is needed to find words.

To go back, ask for the old version with `cargo add alovira@0.11`. Nothing that a program saves has changed.

## From 0.10 to 0.11

```sh
cargo add alovira@0.11
```

No code has to change. If your program relies on one of these, look at it once:

- On Windows and Linux, Alt with a letter no longer types into a text field. It belongs to menus and shortcuts.
- A key that was already held when the window got the focus is not taken as pressed.
- A press that begins inside of an open menu, but not on an item, no longer chooses the item it ends on.

On Linux, screen readers and the tray use zbus 6. A program that uses zbus itself shares it if it asks for
version 6 as well.

## From 0.9 to 0.10

Programs look and work the same. This version puts right what could not be changed any more after 1.0: names,
what widgets return, and where they take their state.

```sh
cargo add alovira@0.10
```

### Widgets return a `Response`

Every widget that has a value returns a `Response` now, and not only some of them. So all of them tell
where they are, and those with a button, such as `ui.combo` and `DatePicker`, can have a tooltip.

Before:

```rust,ignore
if ui.combo("Size", &mut size, &sizes) {
    save();
}
if ui.item("New file") {
    new_file();
}
```

After:

```rust
# use alovira::prelude::*;
# fn save() {}
# fn new_file() {}
# fn page(ui: &mut Ui, mut size: usize, sizes: &[&str]) {
if ui.combo("Size", &mut size, &sizes).changed() {
    save();
}
if ui.item("New file").clicked() {
    new_file();
}
# }
```

| Add | To |
|---|---|
| `.changed()` | `ui.combo`, `combo_sized`, `nav_list`, `tab_bar`, `pagination` and `reorder`, and `show` of `ComboBox`, `MultiSelect`, `DatePicker`, `DateRangePicker`, `TimePicker`, `Accordion`, `Carousel` and `Split` |
| `.clicked()` | `ui.item`, and `show` of `Banner` |

### What is open

`CommandPalette` and `Island` take `open` where `Drawer` does, in `new`.

Before:

```rust,ignore
CommandPalette::new("Search commands").show(ui, &mut open, &items);
Island::new("Player").show(ui, &mut open, |ui, stage| match stage {
    Stage::Compact => small(ui),
    Stage::Expanded => large(ui),
});
```

After:

```rust
# use alovira::prelude::*;
# fn small(ui: &mut Ui) {}
# fn large(ui: &mut Ui) {}
# fn page(ui: &mut Ui, mut open: bool, items: &[PaletteItem]) {
CommandPalette::new("Search commands", &mut open).show(ui, &items);
Island::new("Player", &mut open).show(ui, |ui, stage| match stage {
    Stage::Expanded => large(ui),
    _ => small(ui),
});
# }
```

Because they hold `open` now, neither of them can be cloned. A `TextField` cannot go to another thread any
more, because it holds the closure of `accept`.

### More structs that may grow

`Nesting`, `Sort`, `Surface`, `Mask`, `Outline`, `Transform`, `Viewport`, `NumericValue`, `Limits`, `Placed`
and `Picture` cannot be written with braces any more. Those that programs make have functions for it. A
`match` on `Stage` or `Dock` needs a last arm.

Before:

```rust,ignore
let shelf = Nesting { depth: 0, open: Some(true) };
let book = Nesting { depth: 1, open: None };
let sort = Sort { column: 2, descending: true };
let mask = Mask { outline, feather: Insets::all(6.0), outside: false };
let view = Viewport { size: vec2(800.0, 600.0), pixels_per_point: 1.0 };
```

After:

```rust
use alovira::context::Viewport;
use alovira::paint::{Mask, Outline};
use alovira::prelude::*;

# let outline = Outline::new(rect(0.0, 0.0, 9.0, 9.0), 2.0);
let shelf = Nesting::branch(0, true);
let book = Nesting::leaf(1);
let sort = Sort::new(2, true);
let mask = Mask::inside(outline).feather(Insets::all(6.0));
let view = Viewport::new(vec2(800.0, 600.0), 1.0);
```

`Surface::solid` is new beside `Surface::glass`, and `Outline::turned` sets the angle. `Color`, `Vec2`,
`Rect`, `Insets`, `Motion`, `Modifiers`, `Span` and `GridCell` are written as before.

### Names

The old names still work and warn. They go before 1.0.

| Before | After |
|---|---|
| `Button::tinted` `Bubble::tinted` | `tint` |
| `Chart::color` `Breakdown::color` `Island::color` | `tint` |
| `ui.link(text)` | `ui.text_button(text)`. `ui.hyperlink(text, url)` opens a web address, as before. |
| `ui.ctx.reveal()` | `ui.ctx.scroll_target()`. `ui.reveal(…)` shows and hides a part, as before. |

### Traits

`Widgets`, `ResponseExt` and `Number` belong to Alovira alone, so that they can get more methods. Make a widget
of your own with `Widget`, and a trait of your own for more methods of `Ui`.

## From 0.8 to 0.9

Programs look and work the same. What changes is how some code is written, so that later versions can
add things without breaking it. A program that only uses `run`, `App` and widgets most likely needs
nothing but the new number:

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
`Mark::BOLD.and(Mark::color(Color::RED))`. `Vec2`, `Rect`, `Color` and `Motion` are written as before.
`Surface`, `Mask` and `Outline` are too, but [only until 0.10](#more-structs-that-may-grow).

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
`Paint`, `Length`, `Weight`, `Power` and `Quality`. `Stage` and `Dock` follow in 0.10.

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
