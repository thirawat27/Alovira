//! A choice of several options from a list.

use alovira_core::{Response, Ui, Widget};

use super::Menu;
use crate::popup::MenuButton;
use crate::util::{Text, changed};

/// Picks any number of options, which are found by typing. It stays open until the user is done.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::MultiSelect;
///
/// fn days(ui: &mut Ui, chosen: &mut Vec<usize>) {
///     let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
///     MultiSelect::new("Days", chosen, &days).hint("No day yet").show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct MultiSelect<'a, S> {
    name: Text<'a>,
    selected: &'a mut Vec<usize>,
    options: &'a [S],
    hint: Text<'a>,
    empty: Option<Text<'a>>,
    width: f32,
}

impl<'a, S: AsRef<str>> MultiSelect<'a, S> {
    /// A choice of several options, by their indices. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, selected: &'a mut Vec<usize>, options: &'a [S]) -> Self {
        let name = name.into();
        Self { name, selected, options, hint: "".into(), empty: None, width: 220.0 }
    }

    /// What it shows while nothing is chosen.
    pub fn hint(mut self, hint: impl Into<Text<'a>>) -> Self {
        self.hint = hint.into();
        self
    }

    /// What it says when nothing fits.
    pub fn empty(mut self, text: impl Into<Text<'a>>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Shows it. The response tells whether an option was added or taken away. The indices are in
    /// order then.
    pub fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("multi select", &*self.name));
        let mut on = vec![false; self.options.len()];
        for i in &*self.selected {
            if let Some(on) = on.get_mut(*i) {
                *on = true;
            }
        }
        let chosen = self.options.iter().zip(&on).filter(|(_, on)| **on);
        let names: Vec<&str> = chosen.map(|(o, _)| o.as_ref()).collect();
        let label = if names.is_empty() { self.hint } else { names.join(", ").into() };
        let button = MenuButton::new(label).name(&*self.name).chevron();
        let button = button.min_width(self.width).menu_width(self.width);
        let start = on.iter().position(|on| *on).unwrap_or(0);
        let menu =
            Menu { options: self.options, hint: None, empty: self.empty.as_deref(), stays: true };
        let (r, turned) = button.show_with_button(ui, |ui| menu.show(ui, id, start, |i| on[i]));
        let Some(i) = turned.flatten() else { return r };
        if on[i] {
            self.selected.retain(|s| *s != i);
        } else {
            self.selected.push(i);
        }
        self.selected.sort_unstable();
        self.selected.dedup();
        ui.ctx.request_repaint();
        changed(r, true)
    }
}

impl<S: AsRef<str>> Widget for MultiSelect<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}
