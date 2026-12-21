//! Long lists of options that are found by typing.

use alovira_core::input::Key;
use alovira_core::{Id, Rect, Response, Ui, Vec2, Widget, vec2};

use crate::field::TextField;
use crate::palette::rank;
use crate::popup::{MenuButton, MenuItem, close_shown, popup_beside};
use crate::scroll::Scroll;
use crate::util::{Text, medium};

const ROW: f32 = 36.0;
const GAP: f32 = 2.0;
/// Most rows that are seen at once.
const ROWS: usize = 7;

/// Places of the options that fit, the best ones first. Everything fits to nothing.
fn find<S: AsRef<str>>(options: &[S], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return (0..options.len()).collect();
    }
    let fits = |(i, o): (usize, &S)| {
        let label = o.as_ref().to_lowercase();
        // Letters with others between them would find too much in a long list.
        let ranks = words.iter().map(|w| rank(w, &label, "").filter(|r| *r < 4));
        Some((ranks.sum::<Option<usize>>()?, i))
    };
    let mut found: Vec<_> = options.iter().enumerate().filter_map(fits).collect();
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

/// What the keys ask of a list. They are taken before the field sees them.
#[derive(Default)]
struct Keys {
    /// How far the mark moves down.
    steps: i64,
    enter: bool,
    escape: bool,
}

impl Keys {
    fn take(ui: &mut Ui) -> Self {
        let input = &mut ui.ctx.input;
        // An input method needs these keys while it composes.
        if !input.composition.is_empty() {
            return Self::default();
        }
        let mut steps = 0;
        while input.take_key(Key::Down) {
            steps += 1;
        }
        while input.take_key(Key::Up) {
            steps -= 1;
        }
        Self { steps, enter: input.take_key(Key::Enter), escape: input.take_key(Key::Escape) }
    }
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
        let top = self.active as f32 * (ROW + GAP);
        let at = scroll.offset(ui).y;
        let to = at.min(top).max(top + ROW - height);
        if to != at {
            scroll.scroll_to(ui, vec2(0.0, to));
        }
    }

    fn step(&mut self, ui: &mut Ui, steps: i64, count: usize) {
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
        checked: Option<usize>,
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
                let item = MenuItem::new(options[option].as_ref()).checked(checked == Some(option));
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

fn say_empty(ui: &mut Ui, text: &str) {
    let place = ui.allocate(vec2(ui.available_width(), ROW));
    let style = medium(ui.ctx.theme.body_size).max_lines(1);
    let layout = ui.layout_text(text, &style, Some(place.width()));
    let ink = ui.surface.secondary();
    ui.painter().text_centered(place, &layout, ink, 1.0);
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

    /// Shows it. Returns whether another option was chosen.
    pub fn show(self, ui: &mut Ui) -> bool {
        let now = Some(*self.selected).filter(|i| *i < self.options.len());
        let label = now.map_or("", |i| self.options[i].as_ref());
        let id = ui.name(("combo box", &*self.name));
        let button = MenuButton::new(label).name(&*self.name).chevron();
        let button = button.min_width(self.width).menu_width(self.width);
        let chosen = button.show(ui, |ui| self.search(ui, id, now)).flatten();
        match chosen {
            Some(i) if i != *self.selected => {
                *self.selected = i;
                true
            }
            _ => false,
        }
    }

    fn search(&self, ui: &mut Ui, id: Id, now: Option<usize>) -> Option<usize> {
        let frame = ui.ctx.frame();
        let mut s: Search = ui.ctx.take(id).unwrap_or_default();
        let fresh = s.seen + 1 < frame;
        if fresh {
            s = Search::default();
        }
        s.seen = frame;
        let keys = if ui.is_enabled() { Keys::take(ui) } else { Keys::default() };
        let width = ui.available_width();
        let hint = self.hint.as_deref().unwrap_or(ui.ctx.theme.words.search);
        let field = ui.add(TextField::new(hint, &mut s.query).search().width(width));
        ui.space(4.0);
        let found = find(self.options, &s.query);
        if fresh {
            // On a touch screen the keyboard would cover the options.
            if !ui.ctx.input.touch {
                ui.ctx.set_focus(Some(field.id));
            }
            s.list.go_to(ui, now.unwrap_or(0), found.len());
        } else if field.changed {
            s.list.go_to(ui, 0, found.len());
        }
        s.list.step(ui, keys.steps, found.len());
        let entered = found.get(s.list.active).copied().filter(|_| keys.enter);
        let chosen = if found.is_empty() {
            let empty = self.empty.as_deref().unwrap_or(ui.ctx.theme.words.nothing_found);
            say_empty(ui, empty);
            None
        } else {
            s.list.show(ui, self.options, &found, now)
        };
        ui.ctx.set(id, s);
        if entered.is_some() || keys.escape {
            close_shown(ui);
        }
        chosen.or(entered)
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
    width: Option<f32>,
}

impl<'a, S: AsRef<str>> Autocomplete<'a, S> {
    /// A field with a hint that shows while it is empty.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String, suggestions: &'a [S]) -> Self {
        Self { hint: hint.into(), text, suggestions, width: None }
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
        let mut list: List = ui.ctx.get(id);
        let keys = if ui.ctx.is_open(popup) { Keys::take(ui) } else { Keys::default() };

        let mut field = TextField::new(&*self.hint, self.text);
        if let Some(w) = self.width {
            field = field.width(w);
        }
        let mut r = ui.add(field);
        let mut found = Vec::new();
        if r.changed || ui.ctx.is_open(popup) {
            found = find(self.suggestions, self.text);
            // A text that is there already needs no help.
            let done = |i: &usize| self.suggestions[*i].as_ref() == self.text.as_str();
            if self.text.trim().is_empty() || (found.len() == 1 && done(&found[0])) {
                found.clear();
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
        let entered = found.get(list.active).copied().filter(|_| keys.enter);
        let shown = popup_beside(ui, popup, r.rect, r.rect.width(), |ui| {
            list.step(ui, keys.steps, count);
            if count == 0 { None } else { list.show(ui, self.suggestions, &found, None) }
        });
        if let Some(i) = shown.flatten().or(entered) {
            TextField::new("", self.text).rewrite(ui, r.id, self.suggestions[i].as_ref());
            r.changed = true;
            ui.ctx.set_open(popup, false);
            ui.ctx.set_focus(Some(r.id));
        }
        ui.ctx.set(id, list);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_are_found_by_the_start_of_their_words_first() {
        let options = ["New York", "York", "Newark", "กรุงเทพ", "Oslo"];
        assert_eq!(find(&options, ""), [0, 1, 2, 3, 4]);
        assert_eq!(find(&options, "york"), [1, 0]);
        assert_eq!(find(&options, "ark"), [2]);
        assert_eq!(find(&options, "เทพ"), [3]);
        assert!(find(&options, "nyk").is_empty(), "letters far apart do not count");
    }
}
