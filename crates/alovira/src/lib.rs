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
#[cfg(feature = "clipboard-images")]
pub use alovira_core::ClipboardImage;
pub use alovira_core::{
    AccessNode, Align, Blend, Breakpoints, CalendarNames, Color, Context, CornerShape, Corners,
    Cursor, Easing, FieldForm, Finish, Font, FontFeature, Glass, History, Icon, Id, ImageId,
    Insets, Layer, Length, Mark, Mask, Material, Motion, NewWindow, Order, Outline, Own, OwnColor,
    OwnIcon, OwnNumber, Paint, Painter, Part, PartLook, Parts, Placed, Rect, Response, Role, Room,
    Sense, Shadow, Span, Spring, SpringRect, SpringVec2, Style, Surface, Task, TextAlign,
    TextEngine, TextLayout, TextStyle, Theme, ThemeProblem, Track, Transform, Ui, Vec2, Weight,
    Widget, Words, rect, vec2,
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
    #[cfg(feature = "clipboard-images")]
    pub use alovira_core::context::ClipboardImage;
    pub use alovira_core::context::{
        Command, Context, Cursor, FrameOutput, Look, NewWindow, Order, Performance, Repaint,
        Response, Sense, Viewport, Waker, WindowState,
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
    pub use alovira_core::input::{Event, Input, Key, Modifiers, Pinch, Touch};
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

/// What [`android_main!`] writes into a program.
#[cfg(all(target_os = "android", feature = "android"))]
#[doc(hidden)]
pub use alovira_shell::android as __android;

/// Starts a program on Android, which loads a library instead of running `main`. Name the function that
/// opens the window. It needs the feature `android`, and does nothing on other systems.
///
/// ```no_run
/// use alovira::prelude::*;
///
/// pub fn main() -> Result<(), Error> {
///     alovira::run("Hello", |ui| {
///         ui.heading("Hello");
///     })
/// }
///
/// alovira::android_main!(main);
/// ```
#[macro_export]
macro_rules! android_main {
    ($main:path) => {
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        fn android_main(app: $crate::__android::AndroidApp) {
            $crate::__android::start(app, $main);
        }
    };
}

/// Everything most programs need.
pub mod prelude {
    pub use alovira_core::{
        Align, Color, Context, CornerShape, Corners, Cursor, Easing, FieldForm, Finish, Font, Icon,
        Id, ImageId, Insets, Length, Mark, Material, Motion, NewWindow, OwnColor, OwnNumber, Paint,
        Part, PartLook, Parts, Rect, Response, Room, Sense, Span, Style, TextAlign, TextStyle,
        Theme, Track, Transform, Ui, Vec2, Weight, Widget, Words, rect, vec2,
    };
    pub use alovira_shell::{App, Error, Program};
    pub use alovira_widgets::{
        Accordion, Animation, Answer, Approval, Autocomplete, Avatar, AvatarGroup, Badge, Banner,
        Barcode, Board, BoxPlot, Breakdown, Bubble, Bullet, Button, CalendarNames, Candle, Canvas,
        CanvasView, Carousel, Cascade, CellError, CellValue, Cells, Chart, ChatBubble, ChatEvent,
        ChatInput, ChatList, Checklist, Chip, ChoiceCards, CodeBlock, CodeEditor, CodeField,
        ColorPicker, Column, ComboBox, CommandPalette, Compare, Countdown, Crop, CurveEditor,
        Dashboard, DataGrid, Date, DatePicker, DateRangePicker, DiffView, Dock, DockArea,
        DragValue, Drawer, EmojiPicker, EmptyState, Fields, FileDrop, Film, FilterField,
        FilterRule, FilterSet, FilterTest, Filters, FontPicker, Form, Funnel, Gallery, Gantt,
        Gauge, GradientEditor, GridCell, GridEvent, GridRange, Heatmap, HexView, Histogram,
        IconPicker, Island, JsonView, KeyLayout, Knob, Link, ListRow, LogLevel, LogView, Map,
        MapPlace, MapTiles, MapView, Markdown, Marquee, MaskField, Masonry, MentionField,
        MenuButton, MenuItem, MonthView, MultiSelect, NavFrame, NavStyle, Nesting, Node,
        NodeEditor, NodeEvent, NumberField, NumberPad, OrgChart, PageHeader, PageView, Pages,
        PaletteItem, Pane, Panel, Pivot, PlayerBar, PlayerEvent, Poll, PriceCard, Progress,
        Properties, PropertyGrid, QrCode, QrLevel, QuarterPicker, Question, Questionnaire, Radar,
        RangeSlider, Rating, ResponseExt, Rewind, Ribbon, RichText, Rings, RollingNumber, Rule,
        Sankey, Scatter, ScreenKeyboard, Scroll, SeatMap, Segmented, Setting, Shortcut,
        ShortcutField, SignaturePad, Slider, Sort, Sources, Sparkline, SpeedDial, Spinner, Split,
        Spreadsheet, Stage, Stat, StatusBar, Stepper, StrengthMeter, StyledText, Sunburst, Swipe,
        Syntax, TabBar, Tabs, TagField, Terminal, TerminalView, TextField, Tile, Time, TimePicker,
        Timeline, TitleBar, Toggle, ToggleGroup, Toolbar, Tour, Trace, TraceState, TraceStep,
        TransferList, Tree, TreeSelect, Treemap, Watermark, Waveform, WeekClick, WeekPicker,
        WeekView, Wheel, Widgets, Window,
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

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/basics.md")]
struct GuideBasics;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/widgets.md")]
struct GuideWidgets;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/dialogs.md")]
struct GuideDialogs;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/motion.md")]
struct GuideMotion;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/theme.md")]
struct GuideTheme;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/pictures.md")]
struct GuidePictures;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/input.md")]
struct GuideInput;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/desktop.md")]
struct GuideDesktop;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/phones.md")]
struct GuidePhones;

/// The examples of the guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/guide/own.md")]
struct GuideOwn;

/// The examples of the upgrade guide.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/upgrading.md")]
struct Upgrading;
