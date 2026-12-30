//! The tray of the desktops of Linux, which is reached over D-Bus.

use std::path::Path;

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{MenuItem, ToolTip};

use super::{Entry, Pixels, Tray, Wish};

/// The icon, which goes away with this.
pub struct Installed(Handle<Item>);

impl Installed {
    pub fn new(
        tray: &Tray,
        icon: Pixels,
        tell: impl Fn(Wish) + Clone + Send + Sync + 'static,
    ) -> Option<Self> {
        let item = Item { tray: tray.clone(), icon: argb(icon)?, tell: Box::new(tell) };
        // The desktop may still be starting, and show it later.
        let item = item.assume_sni_available(true).disable_dbus_name(is_sandboxed());
        item.spawn().ok().map(Self)
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        self.0.shutdown().wait();
    }
}

/// What the desktop asks for.
struct Item {
    tray: Tray,
    icon: ksni::Icon,
    tell: Box<dyn Fn(Wish) + Send>,
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        self.tray.tooltip.clone()
    }

    fn title(&self) -> String {
        self.tray.tooltip.clone()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![self.icon.clone()]
    }

    fn tool_tip(&self) -> ToolTip {
        // The description would read marks of HTML in it, and the title does not.
        ToolTip { title: self.tray.tooltip.clone(), ..ToolTip::default() }
    }

    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        (self.tell)(Wish::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |(i, e): (usize, &Entry)| match e {
            Entry::Separator => MenuItem::Separator,
            Entry::Item { label, .. } | Entry::Show(label) | Entry::Quit(label) => StandardItem {
                // A single _ would be left out, and underline the next letter.
                label: label.replace('_', "__"),
                activate: Box::new(move |item: &mut Self, _| {
                    if let Some(wish) = item.tray.wish(&i.to_string()) {
                        (item.tell)(wish);
                    }
                }),
                ..StandardItem::default()
            }
            .into(),
        };
        self.tray.entries.iter().enumerate().map(item).collect()
    }
}

/// `None` when there are not as many pixels as the size tells.
fn argb((width, height, mut data): Pixels) -> Option<ksni::Icon> {
    let (width, height) = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
    let bytes = i64::from(width).checked_mul(i64::from(height))?.checked_mul(4)?;
    if bytes == 0 || i64::try_from(data.len()) != Ok(bytes) {
        return None;
    }
    data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.rotate_right(1));
    Some(ksni::Icon { width, height, data })
}

/// Flatpak and Snap do not let a program take a name of its own on D-Bus.
fn is_sandboxed() -> bool {
    Path::new("/.flatpak-info").exists() || std::env::var_os("SNAP").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ksni::Tray as _;
    use std::sync::mpsc::channel;

    #[test]
    fn an_icon_needs_all_its_pixels() {
        let icon = argb((1, 2, vec![1, 2, 3, 4, 5, 6, 7, 8])).expect("two pixels");
        assert_eq!((icon.width, icon.height), (1, 2));
        assert_eq!(icon.data, [4, 1, 2, 3, 8, 5, 6, 7], "the alpha goes first");
        assert!(argb((2, 2, vec![0; 4])).is_none());
        assert!(argb((0, 0, Vec::new())).is_none());
        assert!(argb((u32::MAX, u32::MAX, vec![0; 4])).is_none());
    }

    #[test]
    fn the_menu_says_what_was_written_and_tells_what_was_chosen() {
        let (tell, told) = channel();
        let tray = Tray::new("Player").show("Open").separator().item("a", "Save_as & go");
        let icon = argb((1, 1, vec![0; 4])).expect("one pixel");
        let mut item = Item { tray, icon, tell: Box::new(move |w| tell.send(w).unwrap()) };
        let menu = item.menu();
        assert!(matches!(menu[1], MenuItem::Separator));
        let MenuItem::Standard(last) = &menu[2] else { panic!("an item") };
        assert_eq!(last.label, "Save__as & go");
        (last.activate)(&mut item, None);
        assert_eq!(told.try_recv(), Ok(Wish::Item("a".into())));
        item.activate(0, 0, None);
        assert_eq!(told.try_recv(), Ok(Wish::Show));
    }
}
