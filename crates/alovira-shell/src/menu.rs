//! The menu with the name of the program at the top of the screen of macOS.

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

/// Id of the item that ends the program.
pub const QUIT: &str = "alovira quit";

/// Puts the menu in the place of the one that winit made. It has the same items, but the last one
/// of that ends the program without a question. The menu works as long as the result is there.
pub fn install() -> muda::Result<Menu> {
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
    menu.init_for_nsapp();
    Ok(menu)
}

/// Calls `quit` when the user chooses the last item. Only the first handler of all menus counts, so
/// this comes after the one of the tray, which knows the item as well.
pub fn on_quit(quit: impl Fn() + Send + Sync + 'static) {
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id.as_ref() == QUIT {
            quit();
        }
    }));
}
