//! Widgets for Alovira.
//!
//! Everything starts from a [`Ui`](alovira_core::Ui): the methods of [`Widgets`] cover what most programs need,
//! and the builders, such as [`Button`], have the rest.
//!
//! ```
//! use alovira_core::Ui;
//! use alovira_widgets::{Button, Widgets};
//!
//! fn player(ui: &mut Ui, volume: &mut f32, muted: &mut bool) {
//!     ui.heading("Now playing");
//!     ui.slider("Volume", volume, 0.0..=1.0);
//!     ui.toggle("Muted", muted);
//!     if ui.add(Button::new("Next").prominent()).clicked() {
//!         *volume = 0.5;
//!     }
//! }
//! ```

mod bars;
mod blend;
mod board;
mod button;
mod canvas;
mod card;
mod cards;
mod cells;
mod chart;
mod chat;
mod choice;
mod code;
mod codes;
mod color;
mod combo;
mod compare;
mod crop;
mod dashboard;
mod date;
mod dial;
mod dialog;
mod dock;
mod drag;
mod drawer;
mod editor;
mod emoji;
mod entry;
mod exchange;
mod field;
mod figures;
mod filters;
mod float;
mod fold;
mod form;
mod gallery;
mod gantt;
mod grid;
mod heights;
mod hex;
mod hover;
mod inspect;
mod island;
mod json;
mod lists;
mod loader;
mod map;
mod markdown;
mod masonry;
mod moving;
mod navigate;
mod numbers;
mod pages;
mod palette;
mod paper;
#[cfg(feature = "pdf")]
mod pdf;
mod pick;
mod player;
mod popup;
mod press;
mod property;
mod questions;
mod rewind;
mod rich;
mod rows;
mod scroll;
mod search;
mod seats;
mod select;
mod show;
mod signature;
mod split;
mod spreadsheet;
mod status;
mod styled;
mod swipe;
mod tabs;
mod terminal;
mod thumb;
mod toast;
mod tooltip;
mod tour;
mod transfer;
mod tree;
mod util;
mod watermark;
mod week;
mod wheel;
mod widgets;
mod window;

pub use alovira_core::CalendarNames;
pub use bars::{Ribbon, StatusBar, Toolbar};
pub use blend::{CurveEditor, GradientEditor};
pub use board::Board;
pub use button::{Button, tinted_glass};
pub use canvas::{Canvas, CanvasView, Link, Node, NodeEditor, NodeEvent, Nodes, Sheet};
pub use cards::{ChoiceCards, PriceCard, ToggleGroup};
pub use cells::{CellError, CellValue, Cells};
pub use chart::{BoxPlot, Candle, Chart, Histogram, Scatter};
pub use chat::{Approval, ChatEvent, ChatInput, ChatList, Sources, Trace, TraceState, TraceStep};
pub use choice::{Segmented, Toggle};
pub use code::{CodeBlock, CodeEditor, DiffView, Syntax};
pub use codes::{Barcode, QrCode, QrLevel};
pub use color::ColorPicker;
pub use combo::{Autocomplete, Cascade, ComboBox, MentionField, MultiSelect, TreeSelect};
pub use compare::Compare;
pub use crop::Crop;
pub use dashboard::{Dashboard, Tile};
pub use date::{Date, DatePicker, DateRangePicker, MonthView, QuarterPicker, WeekPicker};
pub use dial::SpeedDial;
pub use dock::{Dock, DockArea};
pub use drawer::Drawer;
pub use emoji::EmojiPicker;
pub use entry::{
    CodeField, KeyLayout, MaskField, NumberField, NumberPad, ScreenKeyboard, Shortcut,
    ShortcutField, StrengthMeter,
};
pub use exchange::FileDrop;
pub use field::TextField;
pub use figures::{
    Breakdown, Bullet, Funnel, Heatmap, OrgChart, Pivot, Radar, Rings, Sankey, Sparkline, Stat,
    Sunburst, Treemap, Waveform,
};
pub use filters::{FilterField, FilterRule, FilterSet, FilterTest, Filters};
pub use float::{Bubble, TitleBar};
pub use fold::Accordion;
pub use form::{Fields, Form, Rule};
pub use gallery::Gallery;
pub use gantt::Gantt;
pub use grid::{Column, DataGrid, GridCell, GridEvent, GridRange, Nesting, Sort};
pub use hex::HexView;
pub use island::{Island, Stage};
pub use json::JsonView;
pub use lists::{Checklist, LogLevel, LogView, Poll};
pub use map::{Map, MapPlace, MapTile, MapTiles, MapView, OnMap};
pub use markdown::Markdown;
pub use masonry::Masonry;
pub use moving::{Animation, Film};
pub use navigate::{NavFrame, NavStyle, TagField};
pub use numbers::{DragValue, Knob, Number, RangeSlider, Slider, Stepper};
pub use pages::{Carousel, PageHeader, Tabs};
pub use palette::{CommandPalette, PaletteItem};
pub use paper::{PageView, Pages};
#[cfg(feature = "pdf")]
pub use pdf::{PdfFile, PdfProblem};
pub use pick::{FontPicker, IconPicker};
pub use player::{PlayerBar, PlayerEvent};
pub use popup::{MenuButton, MenuItem, popup};
pub use press::{Press, press, rubber};
pub use property::{Properties, PropertyGrid};
pub use questions::{Answer, Question, Questionnaire};
pub use rewind::Rewind;
pub use rich::RichText;
pub use rows::{AvatarGroup, ChatBubble, EmptyState, ListRow, Timeline};
pub use scroll::Scroll;
pub use seats::SeatMap;
pub use show::{Countdown, Gauge, Marquee, Progress, RollingNumber, Setting, Spinner};
pub use signature::SignaturePad;
pub use split::{Pane, Split};
pub use spreadsheet::Spreadsheet;
pub use status::{Avatar, Badge, Banner, Chip, Rating};
pub use styled::StyledText;
pub use swipe::Swipe;
pub use tabs::TabBar;
pub use terminal::{Terminal, TerminalView};
pub use toast::toast;
pub use tour::Tour;
pub use transfer::TransferList;
pub use tree::{Tree, TreeRows};
pub use util::Text;
pub use watermark::Watermark;
pub use week::{WeekClick, WeekView};
pub use wheel::{Time, TimePicker, Wheel};
pub use widgets::{ResponseExt, Widgets, run};
pub use window::{Panel, Window};

/// The examples of the README, compiled by the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
