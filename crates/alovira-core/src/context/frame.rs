//! What a frame is made with, and what comes out of it.

use std::sync::Arc;
use std::time::Duration;

#[cfg(feature = "clipboard-images")]
use super::ClipboardImage;
#[cfg(feature = "dialogs")]
use super::files::FileDialog;
use super::response::Cursor;
use super::windows::NewWindow;
use crate::access::AccessNode;
use crate::color::Color;
use crate::geometry::{Insets, Rect, Vec2, vec2};
use crate::id::Id;
use crate::paint::{DrawList, ImageId};

/// Something the window has to do after the frame.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Command {
    /// Put text on the clipboard.
    Copy(String),
    /// Ask for the text on the clipboard. It arrives as
    /// [`Event::Paste`](crate::input::Event::Paste).
    Paste,
    /// Put a picture on the clipboard. See [`Context::copy_image`](crate::Context::copy_image).
    #[cfg(feature = "clipboard-images")]
    CopyImage(ClipboardImage),
    /// Open an address in the browser.
    OpenUrl(String),
    /// Close the window.
    Close,
    /// Hide the window and keep running.
    HideWindow,
    /// Show the window again.
    ShowWindow,
    /// Let the window follow the pointer until the button is let go. For windows without a
    /// title bar of the system.
    DragWindow,
    /// Put the window into the task bar.
    Minimize,
    /// Let the window fill the screen, or go back to the size it had before.
    ToggleMaximized,
    /// Let the window fill the whole screen, without its title bar and the bars of the system, or not any more.
    /// Browsers only allow it right after a click or a key.
    FullScreen(bool),
    /// Ask the user to look at the window, for example with its button in the task bar. It does nothing while the
    /// window has the focus.
    RequestAttention,
    /// Change the size of the content, in points. The system may not allow all of it.
    SetSize(Vec2),
    /// Move the upper left corner of the window, in pixels of the whole desktop. Wayland, browsers and phones
    /// decide themselves.
    SetPosition(i32, i32),
    /// Keep the content out of pictures and recordings of the screen, where the system can, which are Windows and
    /// macOS.
    HideFromCapture(bool),
    /// Keep the window above all others, or let it go below them again.
    KeepOnTop(bool),
    /// Let clicks go through to whatever lies below the window. Nothing in it can be clicked
    /// until that is taken back, for example with a shortcut or after some time.
    ClickThrough(bool),
    /// Change the window title.
    SetTitle(String),
    /// Open another window, or bring it to the front. See
    /// [`Context::open_window`](crate::Context::open_window).
    OpenWindow(NewWindow),
    /// Close the window with this name.
    CloseWindow(String),
    /// Let the user pick files, and answer with
    /// [`Context::give_files`](crate::Context::give_files).
    #[cfg(feature = "dialogs")]
    ChooseFiles(FileDialog),
    /// Let the user pull these files out of the window. See
    /// [`Context::drag_files`](crate::Context::drag_files).
    #[cfg(feature = "drag-files")]
    DragFiles(Vec<std::path::PathBuf>),
    /// Show a message of the system. See [`Context::notify`](crate::Context::notify).
    #[cfg(feature = "notifications")]
    Notify {
        /// The first line.
        title: String,
        /// The rest of it.
        body: String,
    },
    /// Send an image to the renderer: 8 bit RGBA, not premultiplied. It replaces the one that
    /// had this name before.
    UploadImage {
        /// Its name from now on.
        id: ImageId,
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
        /// Pixels, row by row.
        rgba: Vec<u8>,
    },
    /// Free an image.
    RemoveImage(ImageId),
}

/// When the next frame is needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repaint {
    /// Not before something happens.
    Wait,
    /// After some time.
    After(Duration),
    /// As soon as possible.
    Now,
}

/// Window the frame is made for.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Viewport {
    /// Size in points.
    pub size: Vec2,
    /// Physical pixels per point.
    pub pixels_per_point: f32,
    /// What the bars, the camera and the keyboard of a phone cover at the edges, in points.
    pub insets: Insets,
}

impl Viewport {
    /// A window with a size in points.
    pub const fn new(size: Vec2, pixels_per_point: f32) -> Self {
        Self { size, pixels_per_point, insets: Insets::all(0.0) }
    }

    /// Leaves out what the system covers at the edges.
    pub const fn with_insets(mut self, insets: Insets) -> Self {
        self.insets = insets;
        self
    }

    /// The same window with everything in it this many times as large, so that less fits into it. See
    /// [`Context::set_zoom`](crate::Context::set_zoom).
    pub fn zoomed(mut self, zoom: f32) -> Self {
        if zoom.is_finite() && zoom > 0.0 && zoom != 1.0 {
            let i = &mut self.insets;
            for side in [&mut i.left, &mut i.top, &mut i.right, &mut i.bottom] {
                *side /= zoom;
            }
            self.size = self.size / zoom;
            self.pixels_per_point *= zoom;
        }
        self
    }

    /// One that can be laid out, also when the window has no size or scale yet.
    pub(super) fn usable(self) -> Self {
        let side = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
        let scale = self.pixels_per_point;
        let size = vec2(side(self.size.x), side(self.size.y));
        let i = self.insets;
        let (left, top) = (side(i.left).min(size.x), side(i.top).min(size.y));
        let right = side(i.right).min(size.x - left);
        let bottom = side(i.bottom).min(size.y - top);
        Self {
            size,
            insets: Insets { left, top, right, bottom },
            pixels_per_point: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
        }
    }
}

/// How the system shows the window now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowState {
    /// It is as large as the system lets a usual window be.
    pub maximized: bool,
    /// It fills the whole screen, see [`Command::FullScreen`].
    pub full_screen: bool,
    /// It is in the task bar.
    pub minimized: bool,
}

impl WindowState {
    /// A window of this kind, for hosts and tests.
    pub const fn new(maximized: bool, full_screen: bool, minimized: bool) -> Self {
        Self { maximized, full_screen, minimized }
    }
}

/// Settings of a frame that apply to the whole window.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Look {
    /// Color behind everything.
    pub clear: Color,
    /// Direction the light on glass comes from, in radians. 0 is the top.
    pub light_angle: f32,
    /// See [`Theme::glass_tint`](crate::Theme::glass_tint).
    pub glass_tint: f32,
    /// See [`Theme::reduce_transparency`](crate::Theme::reduce_transparency).
    pub reduce_transparency: bool,
    /// See [`Theme::increase_contrast`](crate::Theme::increase_contrast).
    pub increase_contrast: bool,
}

/// Wakes the window from another thread, so it draws a frame.
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    /// A waker that calls a function.
    pub fn new(f: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }

    /// Asks for a frame.
    pub fn wake(&self) {
        (self.0)();
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

/// What the last frames took. Filled in by the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Performance {
    /// Milliseconds of the interface code.
    pub ui_ms: f32,
    /// Milliseconds to hand the frame to the graphics card.
    pub encode_ms: f32,
    /// Milliseconds the graphics card needed, when it can tell.
    pub gpu_ms: Option<f32>,
    /// Milliseconds between frames while something moves, otherwise 0.
    pub interval_ms: f32,
    /// Times the window was drawn over, one more than the deepest stack of glass.
    pub passes: u32,
    /// Shapes, letters and images.
    pub shapes: u32,
    /// Pieces of glass.
    pub glass: u32,
    /// Pixels that were drawn again.
    pub redrawn: u64,
    /// Steps of quality that were left out to keep up, 0 to 2.
    pub thrift: u32,
}

/// Result of a frame.
#[derive(Debug)]
#[non_exhaustive]
pub struct FrameOutput {
    /// What to draw, from back to front.
    #[doc(hidden)]
    pub draws: DrawList,
    /// Settings for the whole window.
    pub look: Look,
    /// What the window has to do.
    pub commands: Vec<Command>,
    /// When the next frame is needed.
    pub repaint: Repaint,
    /// Shape of the pointer.
    pub cursor: Cursor,
    /// Caret of the focused text field, for the window of the input method.
    pub text_caret: Option<Rect>,
    /// Description for screen readers, when it was asked for.
    pub access: Option<Vec<AccessNode>>,
    /// Widget with the keyboard focus.
    pub focus: Option<Id>,
}
