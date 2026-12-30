//! Choosing something out of a tree.

use std::hash::Hash;

use alovira_core::{Response, Ui};

use crate::popup::{MenuButton, close_shown};
use crate::tree::{Tree, TreeRows};
use crate::util::Text;

/// A button that opens a tree to choose from, such as a folder or a group of a shop.
///
/// The arrow keys go through the tree. A click on something with nothing in it closes it.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::TreeSelect;
///
/// fn group(ui: &mut Ui, group: &mut Option<&'static str>) {
///     let label = group.unwrap_or("Choose a group");
///     TreeSelect::new("Group", label, group).show(ui, |t| {
///         t.branch("Fruit", Icon::Folder, "Fruit", |t| {
///             t.leaf("Apple", Icon::Leaf, "Apple");
///             t.leaf("Pear", Icon::Leaf, "Pear");
///         });
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct TreeSelect<'a, K> {
    name: Text<'a>,
    label: Text<'a>,
    selected: &'a mut Option<K>,
    width: f32,
    open: bool,
}

impl<'a, K: Hash + PartialEq + Clone> TreeSelect<'a, K> {
    /// A choice whose button shows `label`: what is chosen, or a hint.
    pub fn new(
        name: impl Into<Text<'a>>,
        label: impl Into<Text<'a>>,
        selected: &'a mut Option<K>,
    ) -> Self {
        Self { name: name.into(), label: label.into(), selected, width: 260.0, open: false }
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(80.0);
        self
    }

    /// Opens every branch at first.
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }

    /// Shows it. The response tells whether something else was chosen.
    pub fn show<'t>(self, ui: &mut Ui, content: impl FnOnce(&mut TreeRows<'t, '_, K>)) -> Response {
        const HEIGHT: f32 = 260.0;
        let width = self.width.min(ui.available_width());
        let button = MenuButton::new(self.label).name(&*self.name).chevron();
        let mut now = self.selected.clone();
        let button = button.min_width(width).menu_width(width);
        let (mut r, _) = button.show_with_button(ui, |ui| {
            let tree = Tree::new(&*self.name).height(HEIGHT);
            let tree = if self.open { tree.open() } else { tree };
            let (opened, on_leaf) = tree.show_with_click(ui, &mut now, content);
            if opened.is_some() || on_leaf {
                close_shown(ui);
            }
        });
        if now != *self.selected {
            *self.selected = now;
            r.changed = true;
            ui.ctx.request_repaint();
        }
        r
    }
}
