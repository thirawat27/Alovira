//! Runs Alovira programs in a window, or without one for tests and pictures.

mod access;
#[cfg(all(target_os = "android", feature = "android"))]
#[doc(hidden)]
pub mod android;
mod check;
mod clipboard;
#[cfg(feature = "dialogs")]
mod dialogs;
mod display;
#[cfg(all(feature = "drag-files", any(windows, target_os = "macos")))]
mod drag_files;
#[cfg(feature = "unstable")]
mod embedded;
mod events;
mod headless;
mod host;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(feature = "mcp")]
mod mcp;
mod menu;
mod performance;
#[cfg(feature = "print")]
mod print;
mod store;
mod tester;
#[cfg(feature = "tray")]
mod tray;

#[cfg(all(target_family = "wasm", not(feature = "web")))]
compile_error!("a program for browsers needs the feature `web` of `alovira`");

/// The clock, which browsers keep in a way of their own.
mod time {
    #[cfg(not(target_family = "wasm"))]
    pub use std::time::{Duration, Instant};
    #[cfg(target_family = "wasm")]
    pub use web_time::{Duration, Instant};
}

use std::path::PathBuf;

use alovira_core::context::Viewport;
use alovira_core::{Color, Context, NewWindow, Theme, Ui, vec2};
pub use alovira_wgpu::{Power, Quality, Stats};
pub use check::{Finding, Flaw, ScreenCheck};
#[cfg(feature = "unstable")]
pub use embedded::{Embedded, Painted};
#[cfg(feature = "unstable")]
pub use events::cursor_icon;
pub use headless::{Headless, Picture};
pub use host::{App, Error, ErrorKind};
#[cfg(feature = "mcp")]
pub use mcp::Mcp;
pub use menu::MenuBar;
#[cfg(feature = "print")]
pub use print::{Paper, Print, Printout};
pub use store::Store;
pub use tester::Tester;
#[cfg(feature = "tray")]
pub use tray::Tray;
#[cfg(feature = "unstable")]
pub use winit;

/// A program with a user interface.
///
/// Any function that takes a [`Ui`] is one. Implement the trait yourself to keep the state in a
/// struct or to take part in how the window starts and ends.
pub trait Program {
    /// Describes the whole window. Runs for every frame. With more than one window it runs for
    /// each, and [`Context::window`] tells which one it is.
    fn ui(&mut self, ui: &mut Ui);

    /// Runs once before the first frame, for example to upload images.
    fn setup(&mut self, _ctx: &mut Context) {}

    /// The graphics card was gone and is back, for example because its driver was updated or it
    /// had to be started anew. Images lost their pixels with it. Give them new ones with
    /// [`Context::update_image`], which keeps their ids.
    fn images_lost(&mut self, _ctx: &mut Context) {}

    /// The user wants to close a window. Return `false` to keep it open. [`Context::window`]
    /// tells which one it is.
    ///
    /// On macOS this also asks the first window when the user quits the program from its menu or
    /// with Cmd+Q. Nothing asks when they quit it from the Dock or log out, so save what must not
    /// be lost before that.
    fn close_requested(&mut self, _ctx: &mut Context) -> bool {
        true
    }

    /// A window exists and is still hidden, for calls that only the system offers.
    ///
    /// On macOS the menu of the program is there too. One of your own takes its place, but
    /// [`App::menu_bar`] is simpler.
    ///
    /// The window is one of winit, so this needs the feature `unstable`.
    #[cfg(feature = "unstable")]
    fn window_created(&mut self, _window: &winit::window::Window) {}
}

impl<F: FnMut(&mut Ui)> Program for F {
    fn ui(&mut self, ui: &mut Ui) {
        self(ui);
    }
}

/// A page and a phone have one window, and decide about its place and its size.
pub(crate) const ONE_WINDOW: bool =
    cfg!(any(target_family = "wasm", target_os = "android", target_os = "ios"));

/// What a window of this size in pixels shows.
fn viewport((width, height): (u32, u32), scale: f32) -> Viewport {
    Viewport::new(vec2(width as f32, height as f32) / scale, scale)
}

/// The part of a window or picture that a graphics card can draw, which is at least one pixel. A
/// window over several screens may be larger, and a minimized one has no size at all.
fn drawable(device: &alovira_wgpu::wgpu::Device, (width, height): (u32, u32)) -> (u32, u32) {
    let most = device.limits().max_texture_dimension_2d;
    (width.clamp(1, most), height.clamp(1, most))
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
    pub follow_system: bool,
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
    /// Only the first window has one.
    pub menu_bar: Option<MenuBar>,
    /// Only the first window has one.
    #[cfg(feature = "tray")]
    pub tray: Option<Tray>,
    /// Only the first window has one.
    #[cfg(feature = "mcp")]
    pub mcp: Option<Mcp>,
    /// Name of the program for the system.
    #[cfg(feature = "notifications")]
    pub id: Option<String>,
}

impl Options {
    /// Those of another window that belongs to the same program.
    fn beside(first: &Self, new: &NewWindow) -> Self {
        Self {
            title: new.title.clone(),
            size: (new.size.x, new.size.y),
            min_size: (new.min_size.x, new.min_size.y),
            follow_system: first.follow_system,
            vsync: first.vsync,
            quality: first.quality,
            power: first.power,
            icon: first.icon.clone(),
            title_bar: first.title_bar,
            #[cfg(feature = "notifications")]
            id: first.id.clone(),
            resizable: new.resizable,
            on_top: new.on_top,
            frameless: new.frameless,
            ..Self::default()
        }
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            title: "Alovira".into(),
            size: (1180.0, 780.0),
            min_size: (480.0, 360.0),
            theme: Theme::default(),
            follow_system: false,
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
            menu_bar: None,
            #[cfg(feature = "tray")]
            tray: None,
            #[cfg(feature = "mcp")]
            mcp: None,
            #[cfg(feature = "notifications")]
            id: None,
        }
    }
}
