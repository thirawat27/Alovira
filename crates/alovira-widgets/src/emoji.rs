//! Choosing an emoji.

mod list;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Id, Rect, Sense, TextStyle, Ui, Vec2, vec2};

use self::list::EMOJIS;
use crate::field::TextField;
use crate::palette::say_empty;
use crate::popup::{MenuButton, close_shown};
use crate::scroll::Scroll;
use crate::search::{Found, LOOSE};
use crate::tooltip::tooltip;
use crate::util::{Text, fade, offer_hand};

/// A round button that opens emojis, which are found by typing their names in English.
/// How they look depends on the fonts of the system.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::EmojiPicker;
///
/// fn write(ui: &mut Ui, text: &mut String) {
///     if let Some(emoji) = EmojiPicker::new("Emoji").show(ui) {
///         text.push_str(emoji);
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct EmojiPicker<'a> {
    name: Text<'a>,
}

const FACE: Icon = Icon::line(
    "Emoji",
    "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.2 14.4Q12 18.2 15.8 14.4M9 9.6V10M15 9.6V10",
);

#[derive(Clone, Default)]
struct Search {
    query: String,
    found: Found,
}

impl<'a> EmojiPicker<'a> {
    const CELL: f32 = 38.0;
    const COLUMNS: usize = 8;

    /// A button with a name for screen readers.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into() }
    }

    /// Shows the button. Returns the emoji that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<&'static str> {
        let id = ui.name(("emoji picker", &*self.name));
        let button = MenuButton::icon_only(FACE).name(&*self.name);
        let button = button.menu_width(Self::CELL * Self::COLUMNS as f32 + 16.0);
        let shown = button.show(ui, |ui| {
            let chosen = Self::show_all(ui, id);
            if chosen.is_some() {
                close_shown(ui);
            }
            chosen
        });
        shown.flatten()
    }

    fn show_all(ui: &mut Ui, id: Id) -> Option<&'static str> {
        const ROWS: usize = 6;
        let mut s: Search = ui.ctx.take(id).unwrap_or_default();
        let width = ui.available_width();
        let hint = ui.ctx.theme.words.search;
        ui.add(TextField::new(hint, &mut s.query).search().width(width));
        ui.space(4.0);
        s.found.search(EMOJIS, &s.query, |(_, name)| (*name, ""), LOOSE - 1);
        let found = &s.found.places;
        let mut chosen = None;
        if found.is_empty() {
            let empty = ui.ctx.theme.words.nothing_found;
            say_empty(ui, vec2(width, Self::CELL), empty);
        } else {
            let rows = found.len().div_ceil(Self::COLUMNS);
            ui.spacing = 0.0;
            let height = Self::CELL * rows.min(ROWS) as f32;
            let area = Scroll::vertical().id("emojis").height(height).bar_inset(1.0);
            area.show_rows(ui, Self::CELL, rows, |ui, rows| {
                for row in rows {
                    let line = ui.allocate(vec2(ui.available_width(), Self::CELL));
                    let cells = found[row * Self::COLUMNS..].iter().take(Self::COLUMNS);
                    for (column, place) in cells.enumerate() {
                        let at = line.min + vec2(Self::CELL * column as f32, 0.0);
                        let cell = Rect::from_min_size(at, Vec2::splat(Self::CELL));
                        let (emoji, name) = EMOJIS[*place];
                        if show_one(ui, id.with(place), cell, emoji, name) {
                            chosen = Some(emoji);
                        }
                    }
                }
            });
        }
        ui.ctx.set(id, s);
        chosen
    }
}

/// Returns whether it was clicked.
fn show_one(ui: &mut Ui, id: Id, cell: Rect, emoji: &str, name: &str) -> bool {
    let r = ui.interact(id, cell, Sense::Click);
    ui.focusable(&r);
    offer_hand(ui, &r);
    let hover = fade(ui.ctx, id, r.hovered);
    let (s, place) = (ui.surface, cell.shrink(2.0));
    let corners = ui.ctx.theme.corners(9.0, place.size());
    let sign = ui.layout_text(emoji, &TextStyle::new(22.0), None);
    let mut painter = ui.painter();
    painter.fill(place, corners, s.fill().fade(hover));
    painter.text_centered(cell, &sign, s.text(), 1.0);
    ui.focus_ring(id, place, corners);
    ui.describe(|| AccessNode::new(id, Role::Button, cell, name));
    tooltip(ui, &r, name);
    r.clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_emoji_is_there_once() {
        let mut signs: Vec<&str> = EMOJIS.iter().map(|e| e.0).collect();
        signs.sort_unstable();
        signs.dedup();
        assert_eq!(signs.len(), EMOJIS.len());
        assert!(EMOJIS.iter().all(|e| !e.1.is_empty()));
    }

    #[test]
    fn they_are_found_by_their_names() {
        let find = |query: &str| {
            let mut found = Found::default();
            found.search(EMOJIS, query, |(_, name)| (*name, ""), LOOSE - 1);
            found.places.iter().map(|i| EMOJIS[*i].0).collect::<Vec<_>>()
        };
        assert!(find("elephant").contains(&"🐘"));
        assert!(find("red heart").contains(&"\u{2764}\u{FE0F}"));
        assert!(find("no such thing").is_empty());
    }
}
