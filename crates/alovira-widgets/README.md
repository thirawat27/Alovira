# alovira-widgets

[![crates.io](https://img.shields.io/crates/v/alovira-widgets.svg)](https://crates.io/crates/alovira-widgets)
[![docs.rs](https://img.shields.io/docsrs/alovira-widgets)](https://docs.rs/alovira-widgets)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0f9a6c)](https://github.com/thirawat27/Alovira/blob/main/LICENSE)

The widgets of the [Alovira](https://github.com/thirawat27/Alovira) UI framework: buttons, fields, tables, charts, menus, windows
and more.

> **Making an app? Use [`alovira`](https://crates.io/crates/alovira) instead.** It has all of this in it.
>
> This crate is for you if you write a library of widgets that are made of these.

```sh
cargo add alovira-widgets alovira-core
```

Every widget has a short method on `Ui`, which the trait `Widgets` brings. Where you need more
options, build it and pass it to `ui.add`:

```rust
use alovira_core::{Icon, Ui};
use alovira_widgets::{Button, RangeSlider, Rating, TextField, Widgets};

struct Order {
    name: String,
    price: (u32, u32),
    stars: u32,
    gift: bool,
}

fn order(ui: &mut Ui, o: &mut Order) {
    ui.heading("Your order");
    ui.add(TextField::new("Name", &mut o.name).icon(Icon::User));
    ui.add(RangeSlider::new("Price", &mut o.price, 0..=1500).step(50));
    ui.add(Rating::new("Last order", &mut o.stars));
    ui.toggle("Wrap it as a gift", &mut o.gift);
    if ui.add(Button::new("Send").prominent()).clicked() {
        ui.toast("It is on its way");
    }
}
```

| | |
|---|---|
| ![A table is sorted, and a name in it is written anew](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/table.webp) | ![A form that finds places and suggests words](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/form.webp) |
| ![Words turn bold, and a line of code is added](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/writing.webp) | ![Panes are dragged to other places](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/panes.webp) |

## What is in it

| | |
|---|---|
| Choices | `Button` `Toggle` `Segmented` `Slider` `RangeSlider` `ComboBox` `MultiSelect` `ColorPicker` `Rating` `Chip` `ChoiceCards` `ToggleGroup` `TransferList` `Checklist` `Poll` `FontPicker` `IconPicker` `GradientEditor` `CurveEditor` |
| Text | `TextField` `CodeField` `Autocomplete` `TagField` `RichText` `StyledText` `Markdown` `CodeBlock` `DiffView` `LogView` `Marquee` `SignaturePad` `ShortcutField` `StrengthMeter` |
| Numbers and dates | `NumberField` `NumberPad` `RollingNumber` `DragValue` `Stepper` `Knob` `DatePicker` `DateRangePicker` `TimePicker` `Wheel` `MonthView` `WeekView` `Countdown` |
| Data | `DataGrid` `Tree` `Chart` `Heatmap` `Breakdown` `Stat` `Gauge` `Progress` `Timeline` `Gantt` `Waveform` `Rings` `Radar` `Funnel` `Treemap` |
| People and things | `ListRow` `Avatar` `AvatarGroup` `ChatBubble` `Badge` `PriceCard` `EmptyState` `FileDrop` `Board` `Gallery` `PlayerBar` |
| Places | `NavFrame` `Scroll` `Split` `DockArea` `TabBar` `Tabs` `PageHeader` `Accordion` `Carousel` `Compare` `Swipe` `Window` `Panel` `Island` |
| Above the rest | `MenuButton` `CommandPalette` `Drawer` `Banner` `Tour` `SpeedDial`, and the sheets, alerts and toasts of `Widgets` |

Screen readers see the widgets, and the Tab key reaches them.

## The other crates

| Crate | |
|---|---|
| [`alovira`](https://crates.io/crates/alovira) | Everything below, and what programs depend on |
| [`alovira-core`](https://crates.io/crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-wgpu`](https://crates.io/crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-shell`](https://crates.io/crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |
| [`alovira-icons`](https://crates.io/crates/alovira-icons) | More than 2,500 icons |

All of them have the same version, and are made to be used together. The [guide](https://github.com/thirawat27/Alovira/blob/main/docs/guide/README.md) shows
everything with examples, and the [changelog](https://github.com/thirawat27/Alovira/blob/main/CHANGELOG.md) tells what is new.

Rust 1.92 or newer. Licensed under [Apache-2.0](https://github.com/thirawat27/Alovira/blob/main/LICENSE).
