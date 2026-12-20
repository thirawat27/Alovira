//! Runs Alovira programs in a window, or without one for tests and pictures.

mod access;
mod headless;
mod host;

use alovira_core::{Color, Context, Theme, Ui};
pub use alovira_wgpu::{Power, Quality};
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

/// Colors of the title bar for light and dark windows, where the system can change them.
pub type TitleBarColors = [Color; 2];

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
            power: Power::Low,
            quality: Quality::Auto,
            visible: true,
            icon: None,
            title_bar: None,
        }
    }
}
