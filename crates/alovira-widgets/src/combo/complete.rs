//! A field that suggests how its text may go on.

use alovira_core::{Icon, Response, Ui, Widget};

use super::Suggestions;
use crate::field::TextField;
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
        let below = Suggestions::load(ui, id);
        let mut field = TextField::new(&*self.hint, self.text);
        if let Some(w) = self.width {
            field = field.width(w);
        }
        if let Some(i) = self.icon {
            field = field.icon(i);
        }
        let mut r = ui.add(field);
        // A text that is there already needs no help.
        let done = |i: usize| self.suggestions[i].as_ref() == self.text.as_str();
        let enough = |found: &[usize]| matches!(found, [only] if done(*only));
        let query = Some(self.text.as_str()).filter(|t| !t.trim().is_empty());
        let place = (&r, r.rect.width());
        if let Some(i) = below.show(ui, place, self.suggestions, query, enough) {
            TextField::new("", self.text).rewrite(ui, r.id, self.suggestions[i].as_ref());
            r.changed = true;
        }
        r
    }
}
