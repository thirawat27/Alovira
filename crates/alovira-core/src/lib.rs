//! Core of the Alovira UI framework: geometry, color, motion, input and text.
//!
//! Nothing in this crate knows about a GPU or a window, so every rule in it can be tested
//! without either.

pub mod access;
pub mod backdrop;
pub mod color;
pub mod context;
pub mod finish;
pub mod geometry;
mod history;
pub mod icon;
pub mod id;
pub mod input;
pub mod material;
pub mod paint;
pub mod spring;
mod task;
pub mod text;
pub mod theme;
pub mod track;
pub mod transform;
pub mod ui;
pub mod words;

pub use access::{AccessNode, Role};
pub use color::Color;
#[cfg(feature = "clipboard-images")]
pub use context::ClipboardImage;
pub use context::{Context, Cursor, NewWindow, Order, Response, Sense};
#[cfg(feature = "dialogs")]
pub use context::{FileChoice, FileDialog};
pub use finish::{Finish, Shadow};
pub use geometry::{CornerShape, Corners, Insets, Rect, Vec2, rect, vec2};
pub use history::History;
pub use icon::{Icon, Layer, OwnIcon};
pub use id::Id;
pub use material::Material;
pub use paint::{Glass, ImageId, Mask, Outline, Paint, Painter};
pub use spring::{Motion, Spring, SpringRect, SpringVec2};
pub use task::Task;
pub use text::{
    Font, FontFeature, Mark, Span, TextAlign, TextEngine, TextLayout, TextStyle, Weight,
};
pub use theme::{
    FieldForm, Own, OwnColor, OwnNumber, Part, PartLook, Parts, Style, Surface, Theme, ThemeProblem,
};
#[cfg(feature = "theme-files")]
pub use theme::{ThemeError, ThemeFile};
pub use track::{Blend, Easing, Track};
pub use transform::Transform;
pub use ui::{Align, Breakpoints, Length, Placed, Room, Ui, Widget};
pub use words::{CalendarNames, Words};

/// The examples of the README, compiled by the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
