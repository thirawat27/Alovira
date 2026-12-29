//! The tray of Windows and the menu bar of macOS.

use std::sync::Arc;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::{Entry, Pixels, Tray, Wish};

/// The icon, which goes away with this.
pub struct Installed {
    _icon: TrayIcon,
}

impl Installed {
    pub fn new(
        tray: &Tray,
        (width, height, rgba): Pixels,
        tell: impl Fn(Wish) + Clone + Send + Sync + 'static,
    ) -> Option<Self> {
        let menu = Menu::new();
        for (i, e) in tray.entries.iter().enumerate() {
            let added = match e {
                Entry::Separator => menu.append(&PredefinedMenuItem::separator()),
                Entry::Item { label, .. } | Entry::Show(label) | Entry::Quit(label) => {
                    // A single & would be left out, and underline the next letter.
                    let label = label.replace('&', "&&");
                    menu.append(&MenuItem::with_id(i.to_string(), label, true, None))
                }
            };
            added.ok()?;
        }
        let icon = Icon::from_rgba(rgba, width, height).ok()?;
        let (own, tell_menu) = (tray.clone(), tell.clone());
        MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
            if let Some(wish) = own.wish(e.id.as_ref()) {
                tell_menu(wish);
            }
        })));
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            let shows = matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            );
            if shows && !cfg!(target_os = "macos") {
                tell(Wish::Show);
            }
        }));
        let icon = TrayIconBuilder::new()
            .with_tooltip(&tray.tooltip)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(cfg!(target_os = "macos"))
            .with_icon(icon)
            .build()
            .ok()?;
        Some(Self { _icon: icon })
    }
}
