//! Runs Alovira programs in a window, or without one for tests and pictures.

mod access;
mod clipboard;
mod display;
mod embedded;
mod events;
mod headless;
mod host;
mod performance;

use std::path::PathBuf;

use alovira_core::context::Viewport;
use alovira_core::{Color, Context, Theme, Ui, vec2};
pub use alovira_wgpu::{Power, Quality};
pub use embedded::{Embedded, Painted};
pub use events::cursor_icon;
pub use headless::{Headless, Picture};
pub use host::{App, Error};
pub use winit;

/// A program with a user interface.
///
/// Any function that takes a [`Ui`] is one. Implement the trait yourself to keep the state in a
/// struct or to take part in how the window starts and ends.
pub trait Program {
    /// Describes the whole window. Runs for every frame.
    fn ui(&mut self, ui: &mut Ui);

    /// Runs once before the first frame, for example to upload images.
    fn setup(&mut self, _ctx: &mut Context) {}

    /// The graphics card was gone and is back, for example because its driver was updated or it
    /// had to be started anew. Images lost their pixels with it. Give them new ones with
    /// [`Context::update_image`], which keeps their ids.
    fn images_lost(&mut self, _ctx: &mut Context) {}

    /// The user wants to close the window. Return `false` to keep it open.
    fn close_requested(&mut self, _ctx: &mut Context) -> bool {
        true
    }

    /// The window exists and is still hidden, for calls that only the system offers.
    fn window_created(&mut self, _window: &winit::window::Window) {}
}

impl<F: FnMut(&mut Ui)> Program for F {
    fn ui(&mut self, ui: &mut Ui) {
        self(ui);
    }
}

/// What a window of this size in pixels shows.
fn viewport((width, height): (u32, u32), scale: f32) -> Viewport {
    Viewport { size: vec2(width as f32, height as f32) / scale, pixels_per_point: scale }
}

/// Colors of the title bar for light and dark windows, where the system can change them.
pub type TitleBarColors = [Color; 2];

/// Where a window opens.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Place {
    /// In the middle, a little above the center.
    Center,
    /// Distance in points from the top left, or from the other side when negative.
    Corner(f32, f32),
    /// In the middle of the upper edge, with a distance in points.
    Top(f32),
}

/// Options of a window.
#[derive(Clone, Debug)]
pub(crate) struct Options {
    pub title: String,
    pub size: (f32, f32),
    pub min_size: (f32, f32),
    pub theme: Theme,
    pub vsync: bool,
    pub power: Power,
    pub quality: Quality,
    pub visible: bool,
    pub position: Place,
    pub remember: Option<PathBuf>,
    pub gaps: bool,
    pub resizable: bool,
    pub frameless: bool,
    pub see_through: bool,
    pub frosted: bool,
    pub on_top: bool,
    pub in_task_bar: bool,
    pub icon: Option<(u32, u32, Vec<u8>)>,
    pub title_bar: Option<TitleBarColors>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            title: "Alovira".into(),
            size: (1180.0, 780.0),
            min_size: (480.0, 360.0),
            theme: Theme::default(),
            vsync: true,
            power: Power::default(),
            quality: Quality::Auto,
            visible: true,
            position: Place::Center,
            remember: None,
            gaps: false,
            resizable: true,
            frameless: false,
            see_through: false,
            frosted: false,
            on_top: false,
            in_task_bar: true,
            icon: None,
            title_bar: None,
        }
    }
}
