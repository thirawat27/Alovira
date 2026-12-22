//! The menus at the top of the screen of macOS.

/// Menus of a program at the top of the screen of macOS, next to the one with its name. Give them
/// to [`App::menu_bar`](crate::App::menu_bar). Other systems have no such place and show nothing.
///
/// ```
/// use alovira_shell::MenuBar;
///
/// let menus = MenuBar::new("File")
///     .item("open", "Open…")
///     .shortcut('o')
///     .separator()
///     .item("export", "Export")
///     .menu("Help")
///     .item("site", "Visit the Website");
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `App::menu_bar`"]
pub struct MenuBar {
    entries: Vec<Entry>,
}

// Only macOS shows them.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Debug)]
enum Entry {
    Menu(String),
    Item { name: String, label: String, key: Option<char> },
    Separator,
}

impl MenuBar {
    /// Begins with a menu, to which the next items belong.
    pub fn new(label: impl Into<String>) -> Self {
        Self { entries: vec![Entry::Menu(label.into())] }
    }

    /// Adds another menu, to which the next items belong.
    pub fn menu(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Menu(label.into()));
        self
    }

    /// Adds an item. [`Context::menu_item_clicked`](alovira_core::Context::menu_item_clicked) tells
    /// the first window when the user chooses the one with this name.
    pub fn item(mut self, name: impl Into<String>, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Item { name: name.into(), label: label.into(), key: None });
        self
    }

    /// The Command key together with a letter or digit chooses the item that was added last. The
    /// menu keeps that key for itself, so take none that text fields need, such as `c` or `v`, and
    /// not `q` or `h`, which quit and hide the program.
    pub fn shortcut(mut self, key: char) -> Self {
        if let Some(Entry::Item { key: k, .. }) = self.entries.last_mut() {
            *k = Some(key);
        }
        self
    }

    /// Adds a line between two items.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
}

#[cfg(all(target_os = "macos", feature = "tray"))]
pub use system::choice;
#[cfg(target_os = "macos")]
pub use system::{Choice, install, listen};

#[cfg(target_os = "macos")]
mod system {
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    use super::{Entry, MenuBar};

    /// Id of the item that ends the program.
    const QUIT: &str = "alovira quit";
    /// Begins the id of an item of the program, before its name.
    const ITEM: &str = "alovira item ";

    /// What the user chose.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Choice {
        /// End the program.
        Quit,
        /// An item of the program.
        Item(String),
    }

    /// What the item with an id does. `None` when it is of another menu.
    pub fn choice(id: &str) -> Option<Choice> {
        if id == QUIT {
            return Some(Choice::Quit);
        }
        id.strip_prefix(ITEM).map(|name| Choice::Item(name.into()))
    }

    /// Puts the menus in the place of the one that winit made. The first has the same items, but
    /// the last one of that ends the program without a question. They work as long as the result is
    /// there.
    pub fn install(own: Option<&MenuBar>) -> muda::Result<Menu> {
        let line = PredefinedMenuItem::separator;
        // The system would end the program for this one too. It only knows the right name.
        let name = PredefinedMenuItem::quit(None).text();
        let keys = Accelerator::new(Modifiers::META, Code::KeyQ);
        let items = Submenu::with_items(
            "",
            true,
            &[
                &PredefinedMenuItem::about(None, None),
                &line(),
                &PredefinedMenuItem::services(None),
                &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &line(),
                &MenuItem::with_id(QUIT, name, true, Some(keys)),
            ],
        )?;
        let menu = Menu::with_items(&[&items])?;
        for m in own.map_or(Ok(Vec::new()), submenus)? {
            menu.append(&m)?;
        }
        menu.init_for_nsapp();
        Ok(menu)
    }

    fn submenus(own: &MenuBar) -> muda::Result<Vec<Submenu>> {
        // A single & would be left out.
        let whole = |label: &str| label.replace('&', "&&");
        let mut all: Vec<Submenu> = Vec::new();
        for e in &own.entries {
            match (e, all.last()) {
                (Entry::Menu(label), _) => all.push(Submenu::new(whole(label), true)),
                (Entry::Item { name, label, key }, Some(menu)) => {
                    let keys = key.and_then(|k| format!("Cmd+{k}").parse::<Accelerator>().ok());
                    let id = format!("{ITEM}{name}");
                    menu.append(&MenuItem::with_id(id, whole(label), true, keys))?;
                }
                (Entry::Separator, Some(menu)) => menu.append(&PredefinedMenuItem::separator())?,
                (_, None) => {}
            }
        }
        Ok(all)
    }

    /// Calls `tell` with what the user chooses. Only the first handler of all menus counts, so this
    /// comes after the one of the tray, which knows these items as well.
    pub fn listen(tell: impl Fn(Choice) + Send + Sync + 'static) {
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            if let Some(choice) = choice(e.id.as_ref()) {
                tell(choice);
            }
        }));
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn items_of_the_menus_tell_what_they_do() {
            let ids = [QUIT, "alovira item open", "alovira item ", "0", ""].map(choice);
            let item = |name: &str| Some(Choice::Item(name.into()));
            assert_eq!(ids, [Some(Choice::Quit), item("open"), item(""), None, None]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_belongs_to_the_item_before_it() {
        let menus = MenuBar::new("File").shortcut('x').item("open", "Open").shortcut('o');
        let menus = menus.item("close", "Close").separator().shortcut('y').menu("Help");
        let keys = menus.entries.iter().map(|e| match e {
            Entry::Item { name, key, .. } => (name.as_str(), *key),
            Entry::Menu(label) => (label.as_str(), None),
            Entry::Separator => ("", None),
        });
        let all =
            [("File", None), ("open", Some('o')), ("close", None), ("", None), ("Help", None)];
        assert_eq!(keys.collect::<Vec<_>>(), all);
    }
}
