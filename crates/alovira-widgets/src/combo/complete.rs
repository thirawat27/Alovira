//! A field that suggests how its text may go on.

use alovira_core::{Icon, Response, Ui, Widget};

use super::{List, find};
use crate::field::TextField;
use crate::palette::Keys;
use crate::popup::popup_beside;
use crate::search::Found;
use crate::util::Text;

/// A text field that suggests how the text could go on. Any other text is fine as well.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Autocomplete;
///
/// fn city(ui: &mut Ui, city: &mut String) {
///     ui.add(Autocomplete::new("City", city, &["Bangkok", "Berlin", "Chiang Mai"]));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Autocomplete<'a, S> {
    hint: Text<'a>,
    text: &'a mut String,
    suggestions: &'a [S],
    icon: Option<Icon>,
    width: Option<f32>,
}

impl<'a, S: AsRef<str>> Autocomplete<'a, S> {
    /// A field with a hint that shows while it is empty.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String, suggestions: &'a [S]) -> Self {
        Self { hint: hint.into(), text, suggestions, icon: None, width: None }
    }

    /// Puts an icon at the start.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl<S: AsRef<str>> Widget for Autocomplete<'_, S> {
    /// `changed` tells that something was typed or a suggestion was taken.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("autocomplete", &*self.hint));
        let popup = id.with("popup");
        let (mut list, mut search): (List, Found) = ui.ctx.take(id).unwrap_or_default();
        let keys = if ui.ctx.is_open(popup) { Keys::take(ui) } else { Keys::default() };

        let mut field = TextField::new(&*self.hint, self.text);
        if let Some(w) = self.width {
            field = field.width(w);
        }
        if let Some(i) = self.icon {
            field = field.icon(i);
        }
        let mut r = ui.add(field);
        let mut found: &[usize] = &[];
        if (r.changed || ui.ctx.is_open(popup)) && !self.text.trim().is_empty() {
            find(&mut search, self.suggestions, self.text);
            // A text that is there already needs no help.
            let done = |i: usize| self.suggestions[i].as_ref() == self.text.as_str();
            if !matches!(search.places[..], [only] if done(only)) {
                found = &search.places;
            }
        }
        if r.changed {
            list.active = 0;
            ui.ctx.set_open(popup, !found.is_empty());
        }
        let count = found.len();
        // The keyboard went to another widget.
        let gone = ui.ctx.focus().is_some_and(|f| f != r.id);
        if keys.escape || gone || count == 0 {
            ui.ctx.set_open(popup, false);
        }
        list.active = list.active.min(count.saturating_sub(1));
        let entered = found.get(list.active).copied().filter(|_| keys.enter);
        let shown = popup_beside(ui, popup, r.rect, r.rect.width(), |ui| {
            list.step(ui, keys.steps, count);
            if count == 0 { None } else { list.show(ui, self.suggestions, found, |_| false, false) }
        });
        if let Some(i) = shown.flatten().or(entered) {
            TextField::new("", self.text).rewrite(ui, r.id, self.suggestions[i].as_ref());
            r.changed = true;
            ui.ctx.set_open(popup, false);
            ui.ctx.set_focus(Some(r.id));
        }
        ui.ctx.set(id, (list, search));
        r
    }
}
