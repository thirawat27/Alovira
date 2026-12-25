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

mod button;
mod card;
mod cards;
mod chart;
mod choice;
mod color;
mod combo;
mod date;
mod dialog;
mod dock;
mod drag;
mod drawer;
mod editor;
mod entry;
mod exchange;
mod field;
mod figures;
mod float;
mod fold;
mod grid;
mod heights;
mod inspect;
mod island;
mod markdown;
mod navigate;
mod numbers;
mod pages;
mod palette;
mod popup;
mod press;
mod rich;
mod rows;
mod scroll;
mod search;
mod show;
mod split;
mod status;
mod styled;
mod swipe;
mod tabs;
mod thumb;
mod toast;
mod tooltip;
mod tree;
mod util;
mod wheel;
mod widgets;
mod window;

pub use alovira_core::CalendarNames;
pub use button::{Button, tinted_glass};
pub use cards::{ChoiceCards, PriceCard, ToggleGroup};
pub use chart::Chart;
pub use choice::{Segmented, Toggle};
pub use color::ColorPicker;
pub use combo::{Autocomplete, ComboBox, MultiSelect};
pub use date::{Date, DatePicker, DateRangePicker};
pub use dock::{Dock, DockArea};
pub use drawer::Drawer;
pub use entry::{CodeField, NumberField};
pub use exchange::FileDrop;
pub use field::TextField;
pub use figures::{Breakdown, Heatmap, Stat};
pub use float::{Bubble, TitleBar};
pub use fold::Accordion;
pub use grid::{Column, DataGrid, GridCell, GridEvent, Nesting, Sort};
pub use island::{Island, Stage};
pub use markdown::Markdown;
pub use navigate::TagField;
pub use numbers::{DragValue, Number, RangeSlider, Slider, Stepper};
pub use pages::{Carousel, PageHeader, Tabs};
pub use palette::{CommandPalette, PaletteItem};
pub use popup::{MenuButton, MenuItem, popup};
pub use press::{Press, press, rubber};
pub use rich::RichText;
pub use rows::{AvatarGroup, ChatBubble, EmptyState, ListRow, Timeline};
pub use scroll::Scroll;
pub use show::{Gauge, Progress, Setting, Spinner};
pub use split::{Pane, Split};
pub use status::{Avatar, Badge, Banner, Chip, Rating};
pub use styled::StyledText;
pub use swipe::Swipe;
pub use tabs::TabBar;
pub use toast::toast;
pub use tree::{Tree, TreeRows};
pub use util::Text;
pub use wheel::{Time, TimePicker, Wheel};
pub use widgets::{ResponseExt, Widgets, run};
pub use window::{Panel, Window};

/// The examples of the README, compiled by the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
