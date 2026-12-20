# Changelog

## Unreleased

Added:

- Materials other than glass: `Finish`, `Material::made_of`, `Theme::made_of` and `Ui::made_of`.
- `Window`: `resizable`, `snaps`, `height`, `material` and `place`.
- `Bubble`, `TitleBar`, `CommandPalette`, `DatePicker` with `Date`, and `Widgets::window_handle`.
- `App`: `frameless`, `transparent`, `frosted`, `always_on_top`, `skip_task_bar`, `floating`,
  `position` and `fixed_size`, and commands for the window.
- `Headless::transparent`, and `--float`, `--film` and `--bench` for the showcase.

Changed:

- Windows open faster, need less memory, and stay asleep while nothing moves or while the
  pointer passes over things that do not react.
- Less is copied for glass, and less memory is reserved on the graphics card.
- `Power::Screen` is new and the default: the graphics card that drives the screen.
- `Material` and `Options` have new public fields, and `Cursor`, `Command`, `Icon` and `Power`
  new variants. Code that lists all fields, or matches all variants, has to add them.

Fixed:

- A window smaller than 480 by 360 points now opens in the size that `App::size` asks for.

## 0.1.0

First release: the core with layout, text and springs, the glass renderer on wgpu, the widgets,
the window for desktop programs, and a headless host for tests and pictures.
