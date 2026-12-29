//! Two lists, of which one has what was chosen from the other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Id, Rect, Response, Sense, Ui, vec2};

use crate::scroll::Scroll;
use crate::util::{Text, changed, fade, medium, offer_hand, one_line};
use crate::window::corner_button;

/// Chooses some of many things, in an order. What is there is on the left, and what was chosen on
/// the right. A click moves one to the other side.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::TransferList;
///
/// fn columns(ui: &mut Ui, shown: &mut Vec<usize>) {
///     let columns = ["Name", "Size", "Changed", "Owner"];
///     TransferList::new(&columns, shown).titles("Hidden", "Shown").height(180.0).show(ui);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct TransferList<'a, S> {
    items: &'a [S],
    chosen: &'a mut Vec<usize>,
    titles: [Text<'a>; 2],
    height: f32,
}

/// What the user wants to move.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Moved {
    /// The item in this row.
    Row(usize),
    All,
}

/// One of the two lists.
struct Side<'a> {
    title: &'a str,
    /// Indices of its items.
    rows: &'a [usize],
    icon: Icon,
    /// What a click does with one item and with all of them.
    words: [&'a str; 2],
}

const HEAD: f32 = 38.0;
const ROW: f32 = 32.0;
/// Space around the rows.
const INSET: f32 = 6.0;

impl<'a, S: AsRef<str>> TransferList<'a, S> {
    /// `chosen` has the indices of what is on the right, in the order they were chosen in.
    pub fn new(items: &'a [S], chosen: &'a mut Vec<usize>) -> Self {
        Self { items, chosen, titles: ["".into(), "".into()], height: 220.0 }
    }

    /// Names above the two lists.
    pub fn titles(mut self, there: impl Into<Text<'a>>, chosen: impl Into<Text<'a>>) -> Self {
        self.titles = [there.into(), chosen.into()];
        self
    }

    /// Height of each list in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(HEAD + ROW + INSET);
        self
    }

    /// Indices of what is not chosen, and of what is. Those that no item has are left out, and so are
    /// those that come again.
    fn sides(&self) -> [Vec<usize>; 2] {
        let mut free = vec![true; self.items.len()];
        let mut chosen = self.chosen.clone();
        chosen.retain(|i| free.get_mut(*i).is_some_and(std::mem::take));
        [(0..free.len()).filter(|i| free[*i]).collect(), chosen]
    }

    /// Shows both lists. The response tells whether something was moved.
    pub fn show(self, ui: &mut Ui) -> Response {
        /// Where there is less room, one is below the other.
        const WIDE: f32 = 340.0;
        const GAP: f32 = 12.0;
        let id = ui.name(("transfer", &*self.titles[0], &*self.titles[1]));
        let [there, chosen] = self.sides();
        let words = ui.ctx.theme.words;
        let sides = [
            Side {
                title: &self.titles[0],
                rows: &there,
                icon: Icon::Plus,
                words: [words.add, words.add_all],
            },
            Side {
                title: &self.titles[1],
                rows: &chosen,
                icon: Icon::Minus,
                words: [words.remove, words.remove_all],
            },
        ];
        let width = ui.available_width();
        let beside = width >= WIDE;
        let each = if beside { 0.5 * (width - GAP) } else { width };
        let size =
            if beside { vec2(width, self.height) } else { vec2(width, 2.0 * self.height + GAP) };
        let all = ui.allocate(size);
        let step = if beside { vec2(each + GAP, 0.0) } else { vec2(0.0, self.height + GAP) };
        let mut moved = [None; 2];
        for (i, side) in sides.iter().enumerate() {
            let place = Rect::from_min_size(all.min + step * i as f32, vec2(each, self.height));
            moved[i] = self.show_side(ui, id.with(i), place, side);
        }
        match moved {
            [Some(Moved::Row(row)), _] => {
                *self.chosen = chosen;
                self.chosen.push(there[row]);
            }
            [Some(Moved::All), _] => {
                *self.chosen = chosen;
                self.chosen.extend(there);
            }
            [_, Some(Moved::Row(row))] => {
                *self.chosen = chosen;
                self.chosen.remove(row);
            }
            [_, Some(Moved::All)] => self.chosen.clear(),
            _ => {}
        }
        let new = moved != [None; 2];
        if new {
            ui.ctx.request_repaint();
        }
        changed(Response::idle(id, all), new)
    }

    /// Shows one list. Returns what the user wants to move.
    fn show_side(&self, ui: &mut Ui, id: Id, place: Rect, side: &Side<'_>) -> Option<Moved> {
        const BUTTON: f32 = 20.0;
        let count = side.rows.len();
        let (s, corners) = (ui.surface, ui.ctx.theme.corners(14.0, place.size()));
        let number = ui.layout_text(&count.to_string(), &medium(12.5), None);
        let room = place.width() - 2.0 * INSET - 3.0 * BUTTON - number.size.x;
        let title = one_line(ui, side.title, &medium(12.5), room);
        let middle = place.min.y + 0.5 * HEAD;
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill().fade(0.7));
        let at = vec2(place.min.x + 2.0 * INSET, middle - 0.5 * title.size.y);
        painter.text(at, &title, s.text());
        let gap = if side.title.is_empty() { 0.0 } else { 7.0 };
        painter.text(at + vec2(title.size.x + gap, 0.0), &number, s.secondary());
        ui.describe(|| {
            AccessNode::new(id, Role::Group, place, side.title).value(count.to_string())
        });

        let mut moved = None;
        let at = vec2(place.max.x - BUTTON, middle);
        let all = ui.enabled(count > 0, |ui| {
            corner_button(ui, id.with("all"), at, side.icon, side.words[1]).clicked
        });
        if all {
            moved = Some(Moved::All);
        }
        let rows = place.min + vec2(INSET, HEAD);
        let area = Rect::from_min_max(rows, place.max - vec2(INSET, INSET));
        ui.at(id.with("rows"), area, |ui| {
            ui.spacing = 0.0;
            let scroll = Scroll::vertical().height(area.height()).fade(8.0, 8.0);
            scroll.show_rows(ui, ROW, count, |ui, visible| {
                for row in visible {
                    if self.show_row(ui, id, side, row) {
                        moved = Some(Moved::Row(row));
                    }
                }
            });
        });
        // The keyboard goes on with the item that takes the place of this one.
        if let Some(Moved::Row(row)) = moved
            && ui.ctx.shows_focus(row_id(id, side.rows[row]))
        {
            let next = side.rows.get(row + 1).or(row.checked_sub(1).map(|r| &side.rows[r]));
            ui.ctx.set_focus(next.map(|i| row_id(id, *i)));
        }
        moved
    }

    /// Shows an item. Returns whether it was clicked.
    fn show_row(&self, ui: &mut Ui, id: Id, side: &Side<'_>, row: usize) -> bool {
        const SIGN: f32 = 13.0;
        let item = side.rows[row];
        let name = self.items[item].as_ref();
        let id = row_id(id, item);
        let place = ui.allocate(vec2(ui.available_width(), ROW));
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let s = ui.surface;
        let plate = place.shrink(1.0);
        let corners = ui.ctx.theme.corners(9.0, plate.size());
        let body = medium(ui.ctx.theme.body_size);
        let label = one_line(ui, name, &body, place.width() - 4.0 * INSET - SIGN);
        let y = place.center().y;
        let mut painter = ui.painter();
        painter.fill(plate, corners, s.fill().fade(hover));
        painter.text(vec2(place.min.x + INSET, y - 0.5 * label.size.y), &label, s.text());
        let sign = vec2(place.max.x - INSET - 0.5 * SIGN - 1.0, y);
        painter.icon(sign, SIGN, side.icon, s.tertiary().lerp(s.text(), hover));
        ui.focus_ring(id, plate.shrink(3.0), corners);
        ui.describe(|| {
            AccessNode::new(id, Role::Button, place, format!("{} {name}", side.words[0]))
        });
        r.clicked
    }
}

/// The place of an item in one of the lists.
fn row_id(id: Id, item: usize) -> Id {
    id.with(("item", item))
}
