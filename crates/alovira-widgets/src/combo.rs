//! Long lists of options that are found by typing.

use alovira_core::{Icon, Id, Rect, Response, Ui, Vec2, Widget, vec2};

use crate::field::TextField;
use crate::palette::{Keys, say_empty, scroll_to_row};
use crate::popup::{MenuButton, MenuItem, close_shown, popup_beside};
use crate::scroll::Scroll;
use crate::search::{Found, LOOSE};
use crate::util::{Text, changed};

const ROW: f32 = 36.0;
const GAP: f32 = 2.0;
/// Most rows that are seen at once.
const ROWS: usize = 7;

/// Finds the options that fit. Letters with others between them would find too much in a long list.
fn find<S: AsRef<str>>(found: &mut Found, options: &[S], query: &str) {
    found.search(options, query, |o| (o.as_ref(), ""), LOOSE - 1);
}

/// Rows of options, of which the arrow keys mark one.
#[derive(Clone, Copy, Default)]
struct List {
    active: usize,
}

impl List {
    fn height(count: usize) -> f32 {
        count.clamp(1, ROWS) as f32 * (ROW + GAP) - GAP
    }

    fn scroll() -> Scroll {
        Scroll::vertical().id("options").bar_inset(1.0)
    }

    /// Marks a row and scrolls to it.
    fn go_to(&mut self, ui: &mut Ui, row: usize, count: usize) {
        self.active = row.min(count.saturating_sub(1));
        let (scroll, height) = (Self::scroll(), Self::height(count));
        scroll_to_row(ui, &scroll, (self.active, ROW, GAP), height);
    }

    /// Goes on by some rows, from one that there still is.
    fn step(&mut self, ui: &mut Ui, steps: i64, count: usize) {
        self.active = self.active.min(count.saturating_sub(1));
        if steps != 0 && count > 0 {
            let row = (self.active as i64 + steps).rem_euclid(count as i64) as usize;
            self.go_to(ui, row, count);
        }
    }

    /// Shows the options that were found. Returns the one that was clicked.
    fn show<S: AsRef<str>>(
        &mut self,
        ui: &mut Ui,
        options: &[S],
        found: &[usize],
        checked: impl Fn(usize) -> bool,
        stays: bool,
    ) -> Option<usize> {
        let mut chosen = None;
        let moved = ui.ctx.input.pointer_delta != Vec2::ZERO;
        let spacing = std::mem::replace(&mut ui.spacing, GAP);
        let area = Self::scroll().height(Self::height(found.len()));
        area.show_rows(ui, ROW, found.len(), |ui, rows| {
            for i in rows {
                let option = found[i];
                if i == self.active {
                    let size = vec2(ui.available_width(), ROW);
                    let (place, mark) = (Rect::from_min_size(ui.cursor(), size), ui.surface.fill());
                    let corners = ui.ctx.theme.corners(14.0, place.size());
                    ui.painter().fill(place, corners, mark);
                }
                let item = MenuItem::new(options[option].as_ref()).checked(checked(option));
                let item = if stays { item.keep_open() } else { item };
                let r = ui.keyed(option, |ui| ui.add(item)).inner;
                if r.hovered && moved && i != self.active {
                    self.active = i;
                    ui.ctx.request_repaint();
                }
                if r.clicked {
                    chosen = Some(option);
                }
            }
        });
        ui.spacing = spacing;
        chosen
    }
}

/// Picks one of many options, which are found by typing.
///
/// For a few options, [`Widgets::combo`](crate::Widgets::combo) is shorter.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::ComboBox;
///
/// fn country(ui: &mut Ui, selected: &mut usize, countries: &[String]) {
///     ComboBox::new("Country", selected, countries).width(240.0).show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "a combo box only appears with `show`"]
pub struct ComboBox<'a, S> {
    name: Text<'a>,
    selected: &'a mut usize,
    options: &'a [S],
    hint: Option<Text<'a>>,
    empty: Option<Text<'a>>,
    width: f32,
}

#[derive(Clone, Default)]
struct Search {
    query: String,
    found: Found,
    list: List,
    seen: u64,
}

impl<'a, S: AsRef<str>> ComboBox<'a, S> {
    /// A choice between options. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, selected: &'a mut usize, options: &'a [S]) -> Self {
        Self { name: name.into(), selected, options, hint: None, empty: None, width: 220.0 }
    }

    /// Hint of the field to search with.
    pub fn hint(mut self, hint: impl Into<Text<'a>>) -> Self {
        self.hint = Some(hint.into());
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

    /// Shows it. The response tells whether another option was chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let now = Some(*self.selected).filter(|i| *i < self.options.len());
        let label = now.map_or("", |i| self.options[i].as_ref());
        let id = ui.name(("combo box", &*self.name));
        let button = MenuButton::new(label).name(&*self.name).chevron();
        let button = button.min_width(self.width).menu_width(self.width);
        let start = now.unwrap_or(0);
        let (hint, empty) = (self.hint.as_deref(), self.empty.as_deref());
        let menu = Menu { options: self.options, hint, empty, stays: false };
        let (mut r, chosen) =
            button.show_with_button(ui, |ui| menu.show(ui, id, start, |i| now == Some(i)));
        if let Some(i) = chosen.flatten().filter(|i| i != self.selected) {
            *self.selected = i;
            r.changed = true;
        }
        r
    }
}

impl<S: AsRef<str>> Widget for ComboBox<'_, S> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}

/// What opens to choose from: a field to search with, and the options that were found.
struct Menu<'a, S> {
    options: &'a [S],
    hint: Option<&'a str>,
    empty: Option<&'a str>,
    /// It stays open, to choose more than one.
    stays: bool,
}

impl<S: AsRef<str>> Menu<'_, S> {
    /// Shows it, at first with the option `start` marked. Returns the one that was chosen.
    fn show(
        &self,
        ui: &mut Ui,
        id: Id,
        start: usize,
        checked: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let frame = ui.ctx.frame();
        let mut s: Search = ui.ctx.take(id).unwrap_or_default();
        // One that closes is on its way out, and starts anew when it opens again.
        let usable = ui.is_enabled();
        let fresh = usable && s.seen + 1 < frame;
        if fresh {
            s = Search::default();
        }
        if usable {
            s.seen = frame;
        }
        let keys = if usable { Keys::take(ui) } else { Keys::default() };
        let width = ui.available_width();
        let hint = self.hint.unwrap_or(ui.ctx.theme.words.search);
        let field = ui.add(TextField::new(hint, &mut s.query).search().width(width));
        ui.space(4.0);
        find(&mut s.found, self.options, &s.query);
        let found = &s.found.places;
        if fresh {
            // On a touch screen the keyboard would cover the options.
            if !ui.ctx.input.touch {
                ui.ctx.set_focus(Some(field.id));
            }
            s.list.go_to(ui, start, found.len());
        } else if field.changed {
            s.list.go_to(ui, 0, found.len());
        }
        s.list.step(ui, keys.steps, found.len());
        let entered = found.get(s.list.active).copied().filter(|_| keys.enter);
        let chosen = if found.is_empty() {
            let empty = self.empty.unwrap_or(ui.ctx.theme.words.nothing_found);
            say_empty(ui, vec2(ui.available_width(), ROW), empty);
            None
        } else {
            s.list.show(ui, self.options, found, checked, self.stays)
        };
        if self.stays && chosen.is_some() && !ui.ctx.input.touch {
            // The click took the focus, but the user may go on to type.
            ui.ctx.set_focus(Some(field.id));
        }
        ui.ctx.set(id, s);
        if (entered.is_some() && !self.stays) || keys.escape {
            close_shown(ui);
        }
        chosen.or(entered)
    }
}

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
