# Changelog

## 0.2.1

Changed:

- Programs are smaller. Alovira no longer asks wgpu for OpenGL, which it never used by itself.
  `WGPU_BACKEND=gl` therefore finds no graphics card. With the settings for `Cargo.toml` from the
  README, the showcase is almost a quarter smaller than before.
- On Windows a window appears at once, in the color of its theme, instead of after most of a second.
  Its first frame follows when the graphics card is ready, about a tenth of a second sooner than
  before. What you type or click until then is kept. See-through and hidden windows open as before.
- A key typed into a long text takes a fraction of the time, because only its own paragraph is laid
  out and drawn again.
- A picture of a film reaches the graphics card about four times as fast.
- Long lists, tables and pages with much text take less time for each frame.
- `TextLine::glyphs` tells which glyphs belong to a line.
- `Context::follow_theme` turns the color behind everything light or dark before the first frame, and
  `Gpu::for_surface` opens a graphics card for a surface that exists. Both are for programs with a
  window of their own.
- The example `greenhouse` has a new look, with pictures that it draws itself.

Fixed:

- Typing into a long text kept a layout for every key for half a minute, hundreds of megabytes for
  a text of 40 KB.
- The window is dark behind everything when the theme is. It stayed light gray, which made text
  hard to read in a dark window without a wallpaper. A color set with `Context::clear` stays.

## 0.2.0

Released on 2026-12-20.

Alovira can now be put inside of a game, sit on the desktop as an island, and play films. It has
materials other than glass, charts, and the widgets that larger apps need.

Added for programs with their own graphics:

- `Embedded` draws an interface inside of a program that has its own window and its own wgpu 31.
  Glass bends the picture of that program, and every event tells whom it was meant for.
- `Renderer::set_texture` shows other textures of that program. `Context::new_image` gives them a
  name.
- `Context::wants_pointer`, `wants_keyboard` and `is_widget_at`, and `cursor_icon` for winit.

Added for the desktop:

- `App`: `frameless`, `transparent`, `frosted`, `always_on_top`, `skip_task_bar`, `floating`,
  `fixed_size`, `position` and `top_center`.
- `App::click_through_gaps` hands clicks beside the widgets to the programs below. Only on Windows.
- `Command`: `KeepOnTop`, `ClickThrough`, `Minimize`, `ToggleMaximized` and `DragWindow`.
- `Island`, a small piece at the upper edge that grows when it is clicked.
- `TitleBar` and `Widgets::window_handle`, for windows without a frame.

Added widgets:

- `Chart` with lines, areas and bars, and the numbers below the pointer.
- `Split`, two panes with a line to drag between them.
- `Swipe`, a row that is pulled aside to reach its actions.
- `DatePicker` with `Date`, `TimePicker` with `Time`, and `Wheel`.
- `CommandPalette` and `Bubble`.
- `ResponseExt::popover` and `Widgets::close_popover`.
- `Window`: `resizable`, `snaps`, `height`, `material` and `place`.

Added for looks and pictures:

- Materials other than glass: `Finish`, `Material::made_of`, `Theme::made_of` and `Ui::made_of`.
- `Context::update_image` gives an image new pixels, for a film or a camera. Only the places that
  show it are drawn again.
- The icons `Maximize` and `Pin`.

Added for development:

- The examples `greenhouse`, `island`, `live_image` and `embed`.
- `Headless::transparent`, and `--float`, `--film` and `--bench` for the showcase.
- `Context::take_press`, for widgets that are pulled by what lies in them.

Changed:

- Windows open faster, need less memory, and stay asleep while nothing moves or while the
  pointer passes over things that do not react.
- Less is copied for glass, and less memory is reserved on the graphics card.
- `Power::Screen` is new and the default: the graphics card that drives the screen.

Fixed:

- A window smaller than 480 by 360 points now opens in the size that `App::size` asks for.

Coming from 0.1.0:

- Most programs need no change. Set the version to `0.2`.
- `Material` has the new field `finish`. Add it, or end the list of fields with
  `..Material::REGULAR`.
- `Cursor`, `Icon`, `Power` and `GpuError` have new variants. A `match` that lists them all needs
  the new ones, or a `_` arm.
- For the card that was used before, set `App::power(Power::Low)`.
- The prelude has new names, such as `Chart`, `Date`, `Split` and `Time`. Where one of them
  clashes with a name from another `*` import, import yours by name.
- To go back, set the version to `=0.1.0`. Alovira stores nothing on the disk.

## 0.1.0

Released on 2026-12-20.

First release: the core with layout, text and springs, the glass renderer on wgpu, the widgets,
the window for desktop programs, and a headless host for tests and pictures.
