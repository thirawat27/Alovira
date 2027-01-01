//! What the window does for the program after a frame, and what is chosen in its menus.

use super::Context;
use super::frame::Command;
use super::response::Cursor;
use crate::geometry::Rect;

impl Context {
    /// Asks the window to do something after this frame.
    pub fn command(&mut self, c: Command) {
        self.commands.push(c);
    }

    /// Sets the pointer shape for this frame.
    pub fn set_cursor(&mut self, c: Cursor) {
        self.cursor = match c {
            Cursor::ResizeDiagonal if self.is_mirrored() => Cursor::ResizeAntiDiagonal,
            Cursor::ResizeAntiDiagonal if self.is_mirrored() => Cursor::ResizeDiagonal,
            c => c,
        };
    }

    /// Reports where the caret of the focused text field is.
    pub fn set_text_caret(&mut self, caret: Rect) {
        self.text_caret = Some(self.in_window(caret));
    }

    /// Puts text on the clipboard.
    pub fn copy_text(&mut self, text: impl Into<String>) {
        self.commands.push(Command::Copy(text.into()));
    }

    /// Opens a web address in the browser.
    pub fn open_url(&mut self, url: impl Into<String>) {
        self.commands.push(Command::OpenUrl(url.into()));
    }

    /// Shows a message of the system, which the user sees while other programs are in front. Where
    /// the user turned those off, nothing happens.
    #[cfg(feature = "notifications")]
    pub fn notify(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.commands.push(Command::Notify { title: title.into(), body: body.into() });
    }

    /// Whether the user just chose this item of the menus of the program.
    pub fn menu_item_clicked(&self, name: &str) -> bool {
        self.pass == 0 && self.menu_clicks.iter().any(|n| n == name)
    }

    /// Chooses an item of the menus of the program, for the next frame. Windows do this,
    /// and tests that play the user.
    pub fn click_menu_item(&mut self, name: impl Into<String>) {
        self.menu_clicks.push(name.into());
        self.request_repaint();
    }

    /// Whether the user just chose this item of the menu in the tray.
    #[cfg(feature = "tray")]
    pub fn tray_item_clicked(&self, name: &str) -> bool {
        self.pass == 0 && self.tray_clicks.iter().any(|n| n == name)
    }

    /// Chooses an item of the menu in the tray, for the next frame. Windows do this, and tests
    /// that play the user.
    #[cfg(feature = "tray")]
    pub fn click_tray_item(&mut self, name: impl Into<String>) {
        self.tray_clicks.push(name.into());
        self.request_repaint();
    }
}
