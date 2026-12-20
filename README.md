<p align="center">
  <img src="assets/logo/alovira-mark.svg" width="128" alt="Alovira">
</p>

# Alovira

Alovira is a user interface framework for Rust. Its controls are made of glass that bends,
blurs and reflects what lies behind it, and they move like real things do.

![A music player made with Alovira](assets/pictures/music.png)

```rust
use alovira::prelude::*;

fn main() -> Result<(), Error> {
    let mut name = String::new();
    let mut volume = 0.6;
    alovira::run("Hello", move |ui| {
        ui.padded(24.0, |ui| {
            ui.heading("Hello");
            ui.text_field("Your name", &mut name);
            ui.slider("Volume", &mut volume, 0.0..=1.0);
            if ui.button("Greet").clicked() {
                ui.toast(format!("Nice to meet you, {name}"));
            }
        });
    })
}
```

A program is a function that describes its window. There are no messages, no callbacks and no
widget objects to keep: a widget changes your data and returns what happened to it.

- **Real glass.** Refraction, dispersion, blur, light on the rim and a shadow that takes the
  color of the backdrop. Glass turns light or dark with what is behind it, and labels follow.
- **Springs everywhere.** Every motion can be interrupted and keeps its speed. The setting of
  the system for reduced motion can be passed on with `theme.reduce_motion`.
- **Asleep when nothing moves.** A window that rests draws no frames.
- **Text in every script.** Shaping, emoji, input methods, and shortcuts that work on keyboards
  without Latin letters.
- **Accessible.** Screen readers see all widgets, and the Tab key reaches them.
- **Testable.** `Headless` runs a program without a window, sends it input and takes pictures.
- **No unsafe code** in any of its crates.

## Start

```sh
cargo add alovira
```

To follow the development instead, use
`alovira = { git = "https://github.com/thirawat27/Alovira" }`.

It needs Rust 1.90 or newer. Development and testing happen on Windows 11; the parts below it,
wgpu and winit, also support macOS and Linux, where Alovira has not been tested.

## Showcase

Eight small apps in one window: music, messages, weather, photos, tasks, files, settings and a
studio to play with the glass itself.

```sh
cargo run --release -p showcase
```

Drop a picture on the window to use it as the wallpaper. This saves pictures of every page
without opening a window:

```sh
cargo run --release -p showcase -- --capture captures
```

| | |
|---|---|
| ![Weather](assets/pictures/weather.png) | ![Glass studio](assets/pictures/glass.png) |
| ![Photos](assets/pictures/photos.png) | ![Settings](assets/pictures/settings.png) |

## Widgets

| | |
|---|---|
| Text | `label` `strong` `secondary` `caption` `heading` `subheading` `link` `hyperlink` |
| Buttons | `button` `prominent_button` `icon_button` `button_group` `split_button` `menu` |
| Values | `slider` `stepper` `toggle` `checkbox` `radio` `segmented` `combo` `color_picker` |
| Writing | `text_field` `search_field`, and `TextField` for passwords and several lines |
| Layout | `row` `column` `grid` `padded` `centered` `scroll` `card` `section` `glass_card` |
| Navigation | `nav_list` `tab_bar` `collapsing` `table` `setting` |
| On top | `modal` `alert` `sheet` `toast` `tooltip` `context_menu` `Window` `Panel` |
| Feedback | `progress` `gauge` `spinner` |
| Dragging | `drag_source` `drop_zone` `reorder` |

Each method has a builder with more options, for example
`ui.add(Button::new("Save").icon(Icon::Check).prominent())`.

A program that needs a setup, or a say in closing the window, implements `Program` and starts
with `App::new("Title").size(900.0, 600.0).run_program(program)`. Windows show the Alovira icon
until the program sets its own with `App::icon`.

## Crates

| Crate | |
|---|---|
| `alovira` | Everything below, and what programs depend on |
| `alovira-core` | Layout, input, text, motion and the list of things to draw |
| `alovira-widgets` | The widgets |
| `alovira-wgpu` | Draws the list on the graphics card |
| `alovira-shell` | Opens the window, or runs without one |

`alovira-core` knows nothing about windows or graphics cards, so Alovira can be put into other
programs and frameworks.

## Contributing

Contributions are welcome. Please run these before you open a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests that draw need a graphics card and are skipped without one.

### Releasing

1. Change `version` in `Cargo.toml`, also that of the crates under `workspace.dependencies`,
   and describe the release in `CHANGELOG.md`.
2. Push a tag with the same version, such as `v0.1.0`.

GitHub Actions then runs all checks and publishes the crates on crates.io with the secret
`CARGO_REGISTRY_TOKEN`. If that stops halfway, run the job again: it goes on with the crates
that are missing. A published version cannot be replaced, only withdrawn with `cargo yank`.

## License

[Apache-2.0](LICENSE)
