//! Alovira is a user interface framework for programs that look and move like they are made of
//! glass.
//!
//! A program is a function that describes its window. It runs again for every frame, and every
//! widget returns what happened to it:
//!
//! ```no_run
//! use alovira::prelude::*;
//!
//! fn main() -> Result<(), Error> {
//!     let mut name = String::new();
//!     let mut volume = 0.6;
//!     alovira::run("Hello", move |ui| {
//!         ui.padded(24.0, |ui| {
//!             ui.heading("Hello");
//!             ui.text_field("Your name", &mut name);
//!             ui.slider("Volume", &mut volume, 0.0..=1.0);
//!             if ui.button("Greet").clicked() {
//!                 ui.toast(format!("Nice to meet you, {name}"));
//!             }
//!         });
//!     })
//! }
//! ```
//!
//! The window sleeps while nothing moves. [`App`] sets its size and theme, and [`Headless`]
//! runs the same program without a window, for tests and pictures.
//!
//! [`Embedded`] draws Alovira inside of another program, such as a game.

pub use alovira_core::*;
#[cfg(feature = "icons")]
pub use alovira_icons as icons;
pub use alovira_shell::*;
pub use alovira_wgpu as wgpu;
pub use alovira_widgets::*;

/// Everything most programs need.
pub mod prelude {
    pub use alovira_core::{
        Align, Color, Context, Corners, Cursor, Easing, Finish, Icon, Id, ImageId, Insets, Length,
        Mark, Material, Motion, NewWindow, Paint, Rect, Response, Sense, Span, TextStyle, Theme,
        Track, Transform, Ui, Vec2, Weight, Widget, Words, rect, vec2,
    };
    pub use alovira_shell::{App, Error, Program};
    pub use alovira_widgets::{
        Accordion, Autocomplete, Avatar, AvatarGroup, Badge, Banner, Breakdown, Bubble, Button,
        CalendarNames, Carousel, Chart, ChatBubble, Chip, ChoiceCards, CodeField, ColorPicker,
        Column, ComboBox, CommandPalette, DataGrid, Date, DatePicker, DateRangePicker, Dock,
        DockArea, DragValue, Drawer, EmptyState, FileDrop, Gauge, GridCell, GridEvent, Heatmap,
        Island, ListRow, Markdown, MenuButton, MenuItem, MultiSelect, Nesting, NumberField,
        PageHeader, PaletteItem, Pane, Panel, PriceCard, Progress, RangeSlider, Rating,
        ResponseExt, RichText, Scroll, Segmented, Setting, Slider, Sort, Spinner, Split, Stage,
        Stat, Stepper, StyledText, Swipe, TabBar, Tabs, TagField, TextField, Time, TimePicker,
        Timeline, TitleBar, Toggle, ToggleGroup, Tree, Wheel, Widgets, Window,
    };
}

/// Opens a window with a title and describes it with `ui` until it is closed.
pub fn run(title: &str, ui: impl FnMut(&mut Ui)) -> Result<(), Error> {
    App::new(title).run(ui)
}

/// The examples of the README, compiled by the tests.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;
