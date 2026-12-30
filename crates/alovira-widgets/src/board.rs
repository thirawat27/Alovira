//! Cards in columns.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Corners, Id, Rect, Response, Ui, Vec2, rect, vec2};

use crate::drag::drag_source;
use crate::scroll::Scroll;
use crate::util::{Text, changed, note_size, one_line, semibold};

/// Cards in columns, such as the steps of some work. They are dragged into another column or to another
/// place, or moved there with the arrow keys.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Board, Widgets};
///
/// fn work(ui: &mut Ui, lists: &mut [Vec<String>; 3]) {
///     let board = Board::new("Work", &["To do", "Doing", "Done"]).height(420.0);
///     board.show(ui, lists, |ui, card| _ = ui.label(card.as_str()));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Board<'a, S> {
    name: Text<'a>,
    columns: &'a [S],
    height: f32,
    least: f32,
}

/// A card on its way, with the board it belongs to.
struct Carried {
    board: Id,
    /// Its place may change on the way, when the program changes the lists.
    card: Id,
}

/// From a column and a row to others. The row counts without the card itself.
type Move = ((usize, usize), (usize, usize));

fn place_of<T: Hash>(lists: &[Vec<T>], card: Id) -> Option<(usize, usize)> {
    let row = |cards: &Vec<T>| cards.iter().position(|c| Id::new(c) == card);
    lists.iter().enumerate().find_map(|(column, cards)| Some((column, row(cards)?)))
}

/// Takes a card out of its column and puts it into another one, or to another place in it. Returns
/// whether that changed something.
fn carry<T>(lists: &mut [Vec<T>], (from, to): Move) -> bool {
    if from == to || from.0 >= lists.len() || to.0 >= lists.len() || from.1 >= lists[from.0].len() {
        return false;
    }
    let card = lists[from.0].remove(from.1);
    let row = to.1.min(lists[to.0].len());
    lists[to.0].insert(row, card);
    true
}

/// Where the arrow keys move the card of this place.
fn moved_by_keys<T>(ui: &mut Ui, lists: &[Vec<T>], (column, row): (usize, usize)) -> Move {
    let mut to = (column, row);
    let mut pressed = |key| ui.ctx.input.take_key(key);
    if pressed(Key::Left) {
        to.0 = column.saturating_sub(1);
    } else if pressed(Key::Right) {
        to.0 = (column + 1).min(lists.len() - 1);
    } else if pressed(Key::Up) {
        to.1 = row.saturating_sub(1);
    } else if pressed(Key::Down) {
        to.1 = (row + 1).min(lists[column].len() - 1);
    }
    ((column, row), to)
}

const GAP: f32 = 12.0;
const HEAD: f32 = 38.0;
const INSET: f32 = 8.0;

impl<'a, S: AsRef<str>> Board<'a, S> {
    /// A board with the names of its columns.
    pub fn new(name: impl Into<Text<'a>>, columns: &'a [S]) -> Self {
        Self { name: name.into(), columns, height: 360.0, least: 190.0 }
    }

    /// Height in points. Columns with more cards scroll.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(HEAD + 60.0);
        self
    }

    /// The least width of a column in points. Where they find less room, the board scrolls sideways.
    pub fn column_width(mut self, least: f32) -> Self {
        self.least = least.max(80.0);
        self
    }

    /// Shows the cards of each column. The code runs once for each card, and once more for one that is
    /// dragged. The response tells whether a card was moved. No two cards may be equal.
    pub fn show<T: Hash>(
        self,
        ui: &mut Ui,
        lists: &mut [Vec<T>],
        mut card: impl FnMut(&mut Ui, &T),
    ) -> Response {
        let id = ui.name(("board", &*self.name));
        let count = self.columns.len().min(lists.len());
        let lists = &mut lists[..count];
        let all = ui.allocate(vec2(ui.available_width(), self.height));
        ui.describe(|| AccessNode::new(id, Role::Group, all, &*self.name));
        let n = count.max(1) as f32;
        let width = ((all.width() - GAP * (n - 1.0)) / n).max(self.least);
        let mut moved = None;
        ui.at(id.with("columns"), all, |ui| {
            Scroll::horizontal().id("board").height(self.height).show(ui, |ui| {
                let whole = ui.allocate(vec2((width + GAP) * n - GAP, self.height));
                for column in 0..count {
                    let left = whole.min.x + (width + GAP) * column as f32;
                    let place = rect(left, whole.min.y, width, self.height);
                    let there = self.show_column(ui, id, (place, column), lists, &mut card);
                    moved = moved.or(there);
                }
            });
        });
        let new = moved.is_some_and(|m| carry(lists, m));
        if new {
            ui.ctx.request_relayout();
        }
        changed(Response::idle(id, all), new)
    }

    /// Shows a column. Returns the card that belongs elsewhere now.
    fn show_column<T: Hash>(
        &self,
        ui: &mut Ui,
        id: Id,
        (place, column): (Rect, usize),
        lists: &[Vec<T>],
        card: &mut impl FnMut(&mut Ui, &T),
    ) -> Option<Move> {
        let cards = &lists[column];
        let (s, corners) = (ui.surface, ui.ctx.theme.corners(16.0, place.size()));
        let number = ui.layout_text(&cards.len().to_string(), &semibold(12.0), None);
        let room = place.width() - 5.0 * INSET - number.size.x;
        let title = self.columns[column].as_ref();
        let name = one_line(ui, title, &semibold(13.0), room);
        let middle = place.min.y + 0.5 * HEAD;
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill().fade(0.7));
        let at = vec2(place.min.x + 2.0 * INSET, middle - 0.5 * name.size.y);
        painter.text(at, &name, s.text());
        let end = place.max.x - 2.0 * INSET - number.size.x;
        painter.text(vec2(end, middle - 0.5 * number.size.y), &number, s.secondary());
        let own = id.with(("column", column));
        ui.describe(|| {
            AccessNode::new(own, Role::Group, place, title).value(cards.len().to_string())
        });

        let ours = ui.ctx.dragged::<Carried>().is_some_and(|c| c.board == id);
        let seen = place.intersect(ui.clip());
        let over = ours && ui.is_enabled() && ui.ctx.is_dragged_over::<Carried>(seen);
        let lit = crate::util::fade(ui.ctx, own.with("over"), over);
        let accent = ui.ctx.theme.accent;
        ui.painter().stroke(place, corners, 2.0, accent.alpha(0.6 * lit));

        let body =
            Rect::from_min_max(place.min + vec2(INSET, HEAD), place.max - Vec2::splat(INSET));
        let mut moved = None;
        let mut places = Vec::with_capacity(cards.len());
        let top = body.min.y;
        ui.at(own, body, |ui| {
            Scroll::vertical().id("cards").height(body.height()).fade(8.0, 8.0).show(ui, |ui| {
                ui.spacing = INSET;
                for (row, item) in cards.iter().enumerate() {
                    let carried = Carried { board: id, card: Id::new(item) };
                    let one = id.with(("card", carried.card));
                    let r = drag_source(ui, one, carried, |ui| plate(ui, one, |ui| card(ui, item)));
                    ui.focusable(&r);
                    ui.focus_ring(one, r.rect, 12.0);
                    ui.describe(|| {
                        let node = AccessNode::new(one, Role::ListItem, r.rect, title);
                        node.value(format!("{}/{}", row + 1, cards.len()))
                    });
                    if r.focused {
                        let there = moved_by_keys(ui, lists, (column, row));
                        moved = moved.or(Some(there).filter(|m| m.0 != m.1));
                    }
                    places.push(r.rect);
                }
            });
        });
        let pointer = ui.ctx.input.pointer.filter(|_| over);
        let carried = pointer.and(ui.ctx.dragged::<Carried>()).map(|c| c.card);
        let from = carried.and_then(|card| place_of(lists, card));
        let Some((y, from)) = pointer.map(|p| p.y).zip(from) else { return moved };
        let own_row = (from.0 == column).then_some(from.1);
        let above = |(row, r): &(usize, &Rect)| Some(*row) != own_row && r.center().y < y;
        let slot = places.iter().enumerate().filter(above).count();
        // A line shows where it would go.
        let before = places.iter().enumerate().rfind(above);
        let line = before.map_or(top - 0.25 * INSET, |(_, r)| r.max.y + 0.5 * INSET);
        let line = rect(body.min.x + 4.0, line - 1.0, body.width() - 8.0, 2.5);
        ui.painter().clipped(place).fill(line, Corners::Capsule, accent);
        let dropped = ui.ctx.take_drop::<Carried>(seen);
        dropped.map(|_| (from, (column, slot))).or(moved)
    }
}

/// The surface of a card, which is as high as its content was.
fn plate(ui: &mut Ui, id: Id, content: impl FnOnce(&mut Ui)) {
    let id = id.with("plate");
    let before: Vec2 = ui.ctx.get(id);
    let place = Rect::from_min_size(ui.cursor(), vec2(ui.available_width(), before.y));
    let corners = ui.ctx.theme.corners(12.0, place.size());
    let s = ui.surface;
    let fill = if s.darkness > 0.5 { s.strong_fill() } else { Color::WHITE.alpha(0.86) };
    ui.painter().fill(place, corners, fill);
    let now = ui.padded(10.0, content).rect.size();
    note_size(ui, id, before, now);
}

#[cfg(test)]
mod tests {
    use super::carry;

    #[test]
    fn cards_go_where_they_are_let_go() {
        let mut lists = [vec![1, 2, 3], vec![4]];
        assert!(carry(&mut lists, ((0, 0), (1, 1))));
        assert_eq!(lists, [vec![2, 3], vec![4, 1]]);
        assert!(carry(&mut lists, ((0, 0), (0, 1))));
        assert!(!carry(&mut lists, ((0, 1), (0, 1))), "it is there already");
        assert!(!carry(&mut lists, ((0, 9), (1, 0))) && !carry(&mut lists, ((0, 0), (5, 0))));
        assert_eq!(lists, [vec![3, 2], vec![4, 1]]);
    }
}
