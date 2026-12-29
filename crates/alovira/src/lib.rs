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
//! With the feature `unstable`, `Embedded` draws Alovira inside of another program, such as a game.
//! What that feature adds may change in every version, because it belongs to wgpu and winit.

// What is named here stays as it is until the next major version. The parts behind `unstable` do
// not, and neither does what the other crates have besides.
#[cfg(feature = "unstable")]
pub use alovira_core as internals;
pub use alovira_core::{
    AccessNode, Align, Blend, Breakpoints, CalendarNames, Color, Context, Corners, Cursor, Easing,
    FieldForm, Finish, Font, FontFeature, Glass, Icon, Id, ImageId, Insets, Layer, Length, Mark,
    Mask, Material, Motion, NewWindow, Order, Outline, Own, OwnColor, OwnIcon, OwnNumber, Paint,
    Painter, Part, PartLook, Parts, Placed, Rect, Response, Role, Room, Sense, Shadow, Span,
    Spring, SpringRect, SpringVec2, Style, Surface, TextAlign, TextEngine, TextLayout, TextStyle,
    Theme, ThemeProblem, Track, Transform, Ui, Vec2, Weight, Widget, Words, rect, vec2,
};
#[cfg(feature = "dialogs")]
pub use alovira_core::{FileChoice, FileDialog};
#[cfg(feature = "theme-files")]
pub use alovira_core::{ThemeError, ThemeFile};
#[cfg(feature = "icons")]
pub use alovira_icons as icons;
pub use alovira_shell::*;
#[cfg(feature = "unstable")]
pub use alovira_wgpu as wgpu;
pub use alovira_widgets::*;

/// What screen readers and other assistive technology see.
pub mod access {
    pub use alovira_core::access::{AccessNode, AccessRequest, NumericValue, Role};
}

/// State of the interface, and what goes in and out of a frame.
pub mod context {
    pub use alovira_core::context::{
        Command, Context, Cursor, FrameOutput, Look, NewWindow, Order, Performance, Repaint,
        Response, Sense, Viewport, Waker,
    };
    #[cfg(feature = "dialogs")]
    pub use alovira_core::context::{FileChoice, FileDialog};
}

/// Distances of shapes, for widgets that paint and measure.
pub mod geometry {
    pub use alovira_core::geometry::{Corners, Insets, Rect, Vec2, rect, rounded_distance, vec2};
}

/// What the user did since the last frame.
pub mod input {
    pub use alovira_core::input::{Event, Input, Key, Modifiers, Touch};
}

/// What widgets paint with.
pub mod paint {
    pub use alovira_core::paint::{Glass, ImageId, Limits, Mask, Outline, Paint, Painter};
}

/// Text that is shaped, wrapped and measured.
pub mod text {
    pub use alovira_core::text::{
        Font, FontFeature, Mark, Span, TextAlign, TextEngine, TextLayout, TextLine, TextStyle,
        Weight,
    };
}

/// Everything most programs need.
pub mod prelude {
    pub use alovira_core::{
        Align, Color, Context, Corners, Cursor, Easing, FieldForm, Finish, Font, Icon, Id, ImageId,
        Insets, Length, Mark, Material, Motion, NewWindow, OwnColor, OwnNumber, Paint, Part,
        PartLook, Parts, Rect, Response, Room, Sense, Span, Style, TextAlign, TextStyle, Theme,
        Track, Transform, Ui, Vec2, Weight, Widget, Words, rect, vec2,
    };
    pub use alovira_shell::{App, Error, Program};
    pub use alovira_widgets::{
        Accordion, Autocomplete, Avatar, AvatarGroup, Badge, Banner, Board, Breakdown, Bubble,
        Button, CalendarNames, Carousel, Chart, ChatBubble, Checklist, Chip, ChoiceCards,
        CodeBlock, CodeField, ColorPicker, Column, ComboBox, CommandPalette, Compare, Countdown,
        CurveEditor, DataGrid, Date, DatePicker, DateRangePicker, DiffView, Dock, DockArea,
        DragValue, Drawer, EmptyState, FileDrop, FontPicker, Funnel, Gallery, Gantt, Gauge,
        GradientEditor, GridCell, GridEvent, Heatmap, IconPicker, Island, Knob, ListRow, LogLevel,
        LogView, Markdown, Marquee, MenuButton, MenuItem, MonthView, MultiSelect, NavFrame,
        NavStyle, Nesting, NumberField, NumberPad, PageHeader, PaletteItem, Pane, Panel, PlayerBar,
        PlayerEvent, Poll, PriceCard, Progress, Radar, RangeSlider, Rating, ResponseExt, RichText,
        Rings, RollingNumber, Scroll, Segmented, Setting, Shortcut, ShortcutField, SignaturePad,
        Slider, Sort, SpeedDial, Spinner, Split, Stage, Stat, Stepper, StrengthMeter, StyledText,
        Swipe, TabBar, Tabs, TagField, TextField, Time, TimePicker, Timeline, TitleBar, Toggle,
        ToggleGroup, Tour, TransferList, Tree, Treemap, Waveform, WeekClick, WeekView, Wheel,
        Widgets, Window,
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

/// The examples of the upgrade guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/upgrading.md")]
struct Upgrading;
