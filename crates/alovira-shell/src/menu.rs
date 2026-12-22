//! The menus of a program: at the top of the screen of macOS, and of the window elsewhere.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Cursor, Id, Rect, Response, Sense, TextStyle, Ui, Weight, vec2};
use alovira_widgets::{MenuItem, Scroll, Widgets, popup};

/// Menus of a program, for [`App::menu_bar`](crate::App::menu_bar). On macOS they are at the top of
/// the screen, next to the one with the name of the program. On other systems they are a bar at the
/// top of the first window.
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

    /// The Control key, or Command on macOS, together with a letter or digit chooses the item that
    /// was added last. The menu keeps that key for itself, so take none that text fields need, such
    /// as `c` or `v`, and not `q` or `h`, which quit and hide the program on macOS.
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

    /// Shows the menus as a bar at the top of the region, and `content` below it.
    pub(crate) fn show(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        self.take_shortcuts(ui);
        let menus: Vec<&[Entry]> =
            self.entries.chunk_by(|_, next| !matches!(next, Entry::Menu(_))).collect();
        let (all, id) = (ui.area(), ui.id().with("menu bar"));
        let ids: Vec<Id> = (0..menus.len()).map(|i| id.with(i)).collect();
        turn_with_keys(ui, &ids);
        let bar = ui.at(id, all.shrink(BAR_SPACE), |ui| {
            ui.spacing = 2.0;
            ui.flow(menus.len(), |ui, i| {
                if let Some((Entry::Menu(label), items)) = menus[i].split_first() {
                    show_menu(ui, &ids, i, label, items);
                }
            });
        });
        let top = (bar.rect.max.y + BAR_SPACE).ceil().min(all.max.y);
        ui.at(ui.id(), Rect::from_min_max(vec2(all.min.x, top), all.max), content);
    }

    /// Chooses the items whose keys were pressed.
    fn take_shortcuts(&self, ui: &mut Ui) {
        for e in &self.entries {
            if let Entry::Item { name, key: Some(key), .. } = e
                && ui.ctx.input.take_shortcut(key.to_ascii_lowercase())
            {
                ui.ctx.click_menu_item(name);
            }
        }
    }
}

/// Space around the names of the menus.
const BAR_SPACE: f32 = 4.0;

/// Id of what opens below the name of a menu.
fn opened_by(id: Id) -> Id {
    id.with("popup")
}

/// Opens one of the menus and closes the others.
fn open_only(ui: &mut Ui, ids: &[Id], chosen: usize) {
    for (i, id) in ids.iter().enumerate() {
        ui.ctx.set_open(opened_by(*id), i == chosen);
    }
}

/// While a menu is open, the arrow keys go to the ones beside it.
fn turn_with_keys(ui: &mut Ui, ids: &[Id]) {
    let Some(at) = ids.iter().position(|id| ui.ctx.is_open(opened_by(*id))) else { return };
    let n = ids.len();
    let next = if ui.ctx.input.take_key(Key::Right) {
        (at + 1) % n
    } else if ui.ctx.input.take_key(Key::Left) {
        (at + n - 1) % n
    } else {
        return;
    };
    open_only(ui, ids, next);
    ui.ctx.set_focus(Some(ids[next]));
}

/// The name of a menu, and its items while it is open.
fn show_menu(ui: &mut Ui, ids: &[Id], i: usize, label: &str, items: &[Entry]) {
    let id = ids[i];
    let style = TextStyle::new(ui.ctx.theme.body_size).weight(Weight::Medium);
    let text = ui.layout_text(label, &style, None);
    let r = ui.allocate_response(id, text.size + vec2(20.0, 10.0), Sense::Click);
    ui.focusable(&r);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    open_or_close(ui, &r, ids, i);

    let open = ui.ctx.is_open(opened_by(id));
    let fill = if open || r.hovered { ui.surface.fill() } else { ui.surface.fill().alpha(0.0) };
    let corners = ui.ctx.theme.corners(8.0, r.rect.size());
    let ink = ui.surface.text();
    let mut painter = ui.painter();
    painter.fill(r.rect, corners, fill);
    painter.text_centered(r.rect, &text, ink, 1.0);
    ui.focus_ring(id, r.rect, corners);
    ui.describe(|| AccessNode::new(id, Role::Button, r.rect, label).expanded(open));

    // The menu begins below the name, which stays in sight.
    let below = vec2(r.rect.min.x, r.rect.max.y + BAR_SPACE);
    let below = Rect::from_min_size(below, vec2(r.rect.width(), 1.0));
    let room = ui.ctx.screen().max.y - below.max.y - 32.0;
    let width = if open { width_of(ui, items) } else { ui.ctx.get(id.with("width")) };
    ui.ctx.set(id.with("width"), width);
    popup(ui, opened_by(id), below, width, |ui| {
        let lines = items.iter().filter(|e| matches!(e, Entry::Item { .. })).count();
        // A long menu in a low window scrolls.
        if lines as f32 * ITEM_HEIGHT > room {
            Scroll::vertical().height(room.max(ITEM_HEIGHT)).show(ui, |ui| show_items(ui, items));
        } else {
            show_items(ui, items);
        }
    });
}

/// Width of a menu in which no label touches the keys behind it.
fn width_of(ui: &mut Ui, items: &[Entry]) -> f32 {
    const SPACE: f32 = 64.0;
    let style = TextStyle::new(ui.ctx.theme.body_size).weight(Weight::Medium);
    let small = ui.ctx.theme.caption();
    let mut width = 220.0f32;
    for e in items {
        if let Entry::Item { label, key, .. } = e {
            let keys = keys_of(*key);
            let text = ui.layout_text(label, &style, None).size.x;
            width = width.max(text + ui.layout_text(&keys, &small, None).size.x + SPACE);
        }
    }
    width.min(ui.ctx.screen().width() - 16.0)
}

/// What an item shows for its shortcut.
fn keys_of(key: Option<char>) -> String {
    key.map(|k| format!("Ctrl+{}", k.to_ascii_uppercase())).unwrap_or_default()
}

/// Height of an item with the space to the next one.
const ITEM_HEIGHT: f32 = 38.0;

/// Lets the name of a menu open and close it.
fn open_or_close(ui: &mut Ui, r: &Response, ids: &[Id], i: usize) {
    let (own, was_open) = (opened_by(ids[i]), r.id.with("was open"));
    let is_open = ui.ctx.is_open(own);
    if r.pressed {
        ui.ctx.set(was_open, is_open);
    }
    // A press is enough for the mouse, so that one can slide to an item and let go. A finger may
    // still scroll, and a press elsewhere has closed the menu before it is lifted.
    let toggles = if ui.ctx.input.touch {
        r.clicked.then(|| !ui.ctx.get::<bool>(was_open))
    } else {
        (r.pressed || r.clicked && !ui.ctx.input.released).then_some(!is_open)
    };
    let moved = ui.ctx.input.pointer_delta.length() > 0.0;
    match toggles {
        Some(true) => open_only(ui, ids, i),
        Some(false) => ui.ctx.set_open(own, false),
        // The pointer goes along the bar while a menu is open.
        None if r.hovered && moved && ids.iter().any(|id| ui.ctx.is_open(opened_by(*id))) => {
            open_only(ui, ids, i);
        }
        None => {}
    }
}

fn show_items(ui: &mut Ui, items: &[Entry]) {
    for e in items {
        match e {
            Entry::Item { name, label, key } => {
                let item = MenuItem::new(label.as_str()).shortcut(keys_of(*key));
                if ui.add(item).clicked {
                    ui.ctx.click_menu_item(name);
                }
            }
            Entry::Separator => ui.separator(),
            Entry::Menu(_) => {}
        }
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
    use alovira_core::context::{Repaint, Viewport};
    use alovira_core::input::{Event, Modifiers, Touch};
    use alovira_core::{Context, TextEngine, Vec2};

    use super::*;

    /// A window with a bar of menus, above a program that notes what it is told.
    struct Bench {
        ctx: Context,
        time: f64,
        size: Vec2,
        menus: MenuBar,
        chosen: Vec<&'static str>,
        area: Rect,
        nodes: Vec<AccessNode>,
    }

    impl Bench {
        fn new(size: Vec2, menus: MenuBar) -> Self {
            let mut ctx = Context::new(TextEngine::new());
            ctx.set_accessibility(true);
            let (time, chosen, area, nodes) = (0.0, Vec::new(), Rect::ZERO, Vec::new());
            let mut b = Self { ctx, time, size, menus, chosen, area, nodes };
            b.run([]);
            b
        }

        /// Hands in all events at once, and waits until everything rests.
        fn run<const N: usize>(&mut self, events: [Event; N]) {
            let mut events = Vec::from(events);
            let (mut calm, mut frames) = (0, 0);
            while calm < 6 {
                assert!(frames < 300, "it comes to rest");
                frames += 1;
                self.time += 1.0 / 60.0;
                let view = Viewport { size: self.size, pixels_per_point: 1.0 };
                let out = self.ctx.run(view, self.time, std::mem::take(&mut events), |ctx| {
                    alovira_widgets::run(ctx, |ui| {
                        self.menus.show(ui, |ui| {
                            self.area = ui.area();
                            for name in ["open", "export", "site", "last"] {
                                if ui.ctx.menu_item_clicked(name) {
                                    self.chosen.push(name);
                                }
                            }
                        });
                    });
                });
                calm = if out.repaint == Repaint::Now { 0 } else { calm + 1 };
                self.nodes = out.access.unwrap_or_default();
            }
        }

        fn place(&self, name: &str) -> Option<Rect> {
            self.nodes.iter().find(|n| n.name == name).map(|n| n.rect)
        }

        fn at(&self, name: &str) -> Vec2 {
            self.place(name).unwrap_or_else(|| panic!("{name} is not there")).center()
        }

        fn click(&mut self, name: &str) {
            let at = self.at(name);
            self.run([Event::PointerMoved(at)]);
            self.run([Event::PointerDown]);
            self.run([Event::PointerUp]);
        }

        fn tap(&mut self, name: &str) {
            let at = self.at(name);
            self.run([Event::Touch(Touch::Down, at)]);
            self.run([Event::Touch(Touch::Up, at)]);
        }
    }

    fn menus() -> MenuBar {
        let file = MenuBar::new("File").item("open", "Open…").shortcut('O');
        file.separator().item("export", "Export").menu("Help").item("site", "Website")
    }

    fn bench() -> Bench {
        Bench::new(vec2(600.0, 400.0), menus())
    }

    #[test]
    fn an_item_of_the_bar_is_chosen_with_the_mouse() {
        let mut b = bench();
        assert!(b.area.min.y >= b.place("File").unwrap().max.y, "the program lies below");
        assert_eq!(b.area.max, b.size);
        assert_eq!(b.place("Export"), None);
        b.click("File");
        assert!(b.place("Export").unwrap().min.y > b.place("File").unwrap().max.y);
        b.click("Export");
        assert_eq!((b.chosen.as_slice(), b.place("Export")), (&["export"][..], None));
        // Pressed on the name, and let go on the item.
        let help = b.at("Help");
        b.run([Event::PointerMoved(help)]);
        b.run([Event::PointerDown]);
        let site = b.at("Website");
        b.run([Event::PointerMoved(site)]);
        b.run([Event::PointerUp]);
        assert_eq!((b.chosen.as_slice(), b.place("Website")), (&["export", "site"][..], None));
    }

    #[test]
    fn a_menu_closes_with_its_name_and_the_pointer_goes_to_others() {
        let mut b = bench();
        b.click("File");
        b.click("File");
        assert_eq!(b.place("Export"), None);
        // Nothing opens only because the pointer is there.
        let (file, help) = (b.at("File"), b.at("Help"));
        b.run([Event::PointerMoved(help)]);
        assert_eq!(b.place("Website"), None);
        b.click("File");
        b.run([Event::PointerMoved(help)]);
        assert!(b.place("Website").is_some() && b.place("Export").is_none());
        // The arrow keys win over a pointer that rests.
        b.run([Event::Key(Key::Left)]);
        assert!(b.place("Website").is_none() && b.place("Export").is_some());
        b.run([Event::PointerMoved(file), Event::Key(Key::Escape)]);
        assert_eq!(b.place("Export"), None);
        assert_eq!(b.chosen, [""; 0]);
    }

    #[test]
    fn a_finger_opens_and_closes_a_menu() {
        let mut b = bench();
        b.tap("File");
        assert!(b.place("Export").is_some());
        b.tap("File");
        assert_eq!(b.place("Export"), None);
        b.tap("File");
        b.tap("Open…");
        assert_eq!(b.chosen, ["open"]);
    }

    #[test]
    fn the_keyboard_chooses_items() {
        let mut b = bench();
        let command = |command| Event::Modifiers(Modifiers { command, ..Modifiers::default() });
        b.run([Event::Key(Key::Char('o'))]);
        assert_eq!(b.chosen, [""; 0]);
        b.run([command(true), Event::Key(Key::Char('o'))]);
        b.run([command(false)]);
        assert_eq!(b.chosen, ["open"]);
        b.run([Event::Key(Key::Tab)]);
        b.run([Event::Key(Key::Enter)]);
        assert!(b.place("Export").is_some());
        b.run([Event::Key(Key::Tab)]);
        b.run([Event::Key(Key::Tab)]);
        b.run([Event::Key(Key::Enter)]);
        assert_eq!(b.chosen, ["open", "export"]);
    }

    #[test]
    fn a_menu_is_as_wide_as_its_items_need() {
        let long = "A label that is much longer than the others in this menu";
        let mut b = Bench::new(vec2(900.0, 400.0), menus().item("long", long).shortcut('l'));
        b.click("Help");
        let text = b.ctx.text.layout(long, &TextStyle::new(b.ctx.theme.body_size), None).size.x;
        assert!(b.place(long).unwrap().width() > text + 50.0);
        let file = b.at("File");
        b.run([Event::PointerMoved(file)]);
        assert!(b.place("Export").unwrap().width() < 260.0);
    }

    #[test]
    fn a_small_window_has_room_for_all_menus() {
        let mut long = menus();
        for i in 0..30 {
            long = long.menu(format!("Menu {i}"));
        }
        for i in 0..30 {
            long = long.item(format!("{i}"), format!("Item {i}"));
        }
        let mut b = Bench::new(vec2(320.0, 400.0), long.item("last", "Last"));
        let window = Rect::from_min_size(Vec2::ZERO, b.size);
        assert!(window.contains(b.at("Menu 29")) && b.area.min.y > 100.0);
        b.click("Menu 29");
        let first = b.at("Item 0");
        b.run([Event::PointerMoved(first)]);
        for _ in 0..12 {
            b.run([Event::Scroll(vec2(0.0, -200.0))]);
        }
        let last = b.place("Last").unwrap();
        assert!(window.contains(last.min) && window.contains(last.max), "{last:?}");
        b.click("Last");
        assert_eq!(b.chosen, ["last"]);
    }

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
