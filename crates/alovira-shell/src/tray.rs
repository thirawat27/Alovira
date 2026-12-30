//! An icon in the tray next to the clock, with a menu.

#![cfg_attr(
    any(target_os = "ios", target_os = "android", target_family = "wasm"),
    expect(dead_code, reason = "phones and browsers have no tray")
)]

#[cfg(any(windows, target_os = "macos"))]
#[path = "tray/native.rs"]
mod system;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
#[path = "tray/linux.rs"]
mod system;

#[cfg(any(target_os = "ios", target_os = "android", target_family = "wasm"))]
mod system {
    use super::{Pixels, Tray, Wish};

    /// Phones and browsers have no tray.
    pub enum Installed {}

    impl Installed {
        pub fn new(_: &Tray, _: Pixels, _: impl Fn(Wish)) -> Option<Self> {
            None
        }
    }
}

pub(crate) use self::system::Installed;

/// 8 bit RGBA, row by row, after the width and the height.
type Pixels = (u32, u32, Vec<u8>);

/// An icon in the tray, which is the menu bar on macOS. Give it to [`App::tray`](crate::App::tray).
///
/// ```
/// use alovira_shell::Tray;
///
/// let tray = Tray::new("Player")
///     .show("Open the player")
///     .item("pause", "Pause")
///     .separator()
///     .quit("Quit")
///     .keep_running();
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `App::tray`"]
pub struct Tray {
    tooltip: String,
    icon: Option<Pixels>,
    entries: Vec<Entry>,
    keeps_running: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Item { name: String, label: String },
    Show(String),
    Quit(String),
    Separator,
}

/// What the user wants of the tray.
#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    /// See the window.
    Show,
    /// End the program.
    Quit,
    /// An item of the program.
    Item(String),
    /// Something of the menus at the top of the screen.
    #[cfg(target_os = "macos")]
    Menu(crate::menu::Choice),
}

impl Tray {
    /// An icon with the name of the program, which shows when the pointer rests on it. A click
    /// on the icon shows the window, except on macOS, where it opens the menu.
    pub fn new(tooltip: impl Into<String>) -> Self {
        Self { tooltip: tooltip.into(), icon: None, entries: Vec::new(), keeps_running: false }
    }

    /// Another icon than the one of the window: 8 bit RGBA, row by row.
    pub fn icon(mut self, width: u32, height: u32, rgba: Vec<u8>) -> Self {
        self.icon = Some((width, height, rgba));
        self
    }

    /// Adds an item to the menu.
    /// [`Context::tray_item_clicked`](alovira_core::Context::tray_item_clicked) tells the first
    /// window when the user chooses the one with this name, also while the window is hidden.
    pub fn item(mut self, name: impl Into<String>, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Item { name: name.into(), label: label.into() });
        self
    }

    /// Adds an item that shows the window.
    pub fn show(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Show(label.into()));
        self
    }

    /// Adds an item that ends the program, unless
    /// [`Program::close_requested`](crate::Program::close_requested) refuses, which shows the
    /// window.
    pub fn quit(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Quit(label.into()));
        self
    }

    /// Adds a line between two items.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Hides the first window when the user closes it, and goes on. Add [`Tray::quit`], or nobody
    /// can end the program. On Linux, where some desktops have no tray, the window goes to the
    /// task bar instead.
    pub fn keep_running(mut self) -> Self {
        self.keeps_running = true;
        self
    }

    pub(crate) fn keeps_running(&self) -> bool {
        self.keeps_running
    }

    fn wish(&self, id: &str) -> Option<Wish> {
        // The menus at the top of the screen tell the same handler.
        #[cfg(target_os = "macos")]
        if let Some(choice) = crate::menu::choice(id) {
            return Some(Wish::Menu(choice));
        }
        Some(match self.entries.get(id.parse::<usize>().ok()?)? {
            Entry::Item { name, .. } => Wish::Item(name.clone()),
            Entry::Show(_) => Wish::Show,
            Entry::Quit(_) => Wish::Quit,
            Entry::Separator => return None,
        })
    }

    /// Puts the icon into the tray, where it stays as long as the result. `None` when the system
    /// does not take it. `tell` gets what the user wants.
    pub(crate) fn install(
        &self,
        window_icon: Option<&Pixels>,
        tell: impl Fn(Wish) + Clone + Send + Sync + 'static,
    ) -> Option<Installed> {
        let icon = self.icon.as_ref().or(window_icon).cloned();
        let icon = icon.unwrap_or_else(|| (32, 32, include_bytes!("../icon/32.rgba").to_vec()));
        Installed::new(self, icon, tell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_of_the_menu_tell_what_they_do() {
        let tray = Tray::new("Player").show("Open").separator().item("pause", "Pause").quit("Quit");
        let wishes = ["0", "1", "2", "3", "4", "", "x"].map(|id| tray.wish(id));
        let item = Some(Wish::Item("pause".into()));
        assert_eq!(wishes, [Some(Wish::Show), None, item, Some(Wish::Quit), None, None, None]);
    }
}
