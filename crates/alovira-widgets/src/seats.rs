//! Places to choose in a hall, a bus or a cinema.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Corners, Id, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use crate::numbers::steps;
use crate::scroll::Scroll;
use crate::util::{Text, changed, fade, medium, offer_hand, one_line};

/// The seats of a hall, a bus or a plane. A click takes one or gives it back.
///
/// Each row is a text with a letter for each place: a space or `_` for none, such as an aisle, and `x` for one
/// that is taken. Any other letter is a free seat, and [`SeatMap::kind`] gives a letter a color of its own.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::SeatMap;
///
/// fn cinema(ui: &mut Ui, chosen: &mut Vec<(usize, usize)>) {
///     let rows = ["oooo_oooo", "ooxx_oooo", "vvvv_vvvv"];
///     let hall = SeatMap::new("Hall 1", &rows, chosen).front("Screen").most(4);
///     ui.add(hall.kind('v', Color::hex(0xF2A600)));
///     for seat in chosen {
///         // Such as C2.
///         let name = SeatMap::seat_name(&rows, *seat);
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct SeatMap<'a, S> {
    name: Text<'a>,
    rows: &'a [S],
    chosen: &'a mut Vec<(usize, usize)>,
    front: Text<'a>,
    most: usize,
    kinds: Vec<(char, Color)>,
    size: f32,
}

/// The row of a seat, and its place in the text of the row.
type Seat = (usize, usize);

const fn is_seat(c: char) -> bool {
    !matches!(c, ' ' | '_')
}

/// A for the first row, then to Z, AA and so on.
fn letters(row: usize) -> String {
    let (mut out, mut n) = (Vec::new(), row + 1);
    while n > 0 {
        out.push(char::from(b'A' + ((n - 1) % 26) as u8));
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

impl<'a, S: AsRef<str>> SeatMap<'a, S> {
    /// The rows from the front, and the seats that are chosen: each with its row and its place in the text of
    /// the row.
    pub fn new(
        name: impl Into<Text<'a>>,
        rows: &'a [S],
        chosen: &'a mut Vec<(usize, usize)>,
    ) -> Self {
        let (front, kinds) = ("".into(), Vec::new());
        Self { name: name.into(), rows, chosen, front, most: usize::MAX, kinds, size: 28.0 }
    }

    /// What is in front of the first row, such as the screen or the driver.
    pub fn front(mut self, front: impl Into<Text<'a>>) -> Self {
        self.front = front.into();
        self
    }

    /// Most seats that can be chosen. With one more, the first of them is given back.
    pub fn most(mut self, seats: usize) -> Self {
        self.most = seats.max(1);
        self
    }

    /// Color of the seats with a letter, such as those that cost more.
    pub fn kind(mut self, letter: char, color: Color) -> Self {
        self.kinds.push((letter, color));
        self
    }

    /// Width of a seat in points. They get smaller where there is no room for all, down to what a finger
    /// can hit. A hall that is wider than that can be moved.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(12.0);
        self
    }

    /// The name of a seat: a letter for the row, and a number that does not count the aisles. It is empty
    /// where there is none.
    pub fn seat_name(rows: &[S], (row, place): (usize, usize)) -> String {
        let Some(text) = rows.get(row).map(AsRef::as_ref) else { return String::new() };
        let mut seats = text.chars().take(place + 1);
        let number = seats.by_ref().filter(|c| is_seat(*c)).count();
        if text.chars().nth(place).is_some_and(is_seat) {
            format!("{}{number}", letters(row))
        } else {
            String::new()
        }
    }

    fn at(&self, (row, place): Seat) -> Option<char> {
        self.rows.get(row)?.as_ref().chars().nth(place)
    }

    /// The next seat in a direction, over aisles and seats that are taken.
    fn next(&self, from: Seat, (down, right): (isize, isize)) -> Seat {
        let (mut row, mut place) = from;
        let widest = self.rows.iter().map(|r| r.as_ref().chars().count()).max().unwrap_or(0);
        loop {
            let to = (row.checked_add_signed(down), place.checked_add_signed(right));
            let (Some(r), Some(p)) = to else { return from };
            if r >= self.rows.len() || p >= widest {
                return from;
            }
            (row, place) = (r, p);
            if self.at((row, place)).is_some_and(|c| is_seat(c) && c != 'x') {
                return (row, place);
            }
        }
    }

    fn turn(&mut self, seat: Seat) {
        if let Some(i) = self.chosen.iter().position(|s| *s == seat) {
            self.chosen.remove(i);
        } else {
            self.chosen.push(seat);
            let over = self.chosen.len().saturating_sub(self.most);
            self.chosen.drain(..over);
        }
    }
}

impl<S: AsRef<str>> SeatMap<'_, S> {
    /// The seat that the keys are at, after what they did in this frame.
    fn walk(&mut self, ui: &mut Ui, id: Id, focused: bool) -> Option<Seat> {
        let kept = ui.ctx.try_get::<Seat>(id).filter(|s| self.at(*s).is_some_and(is_seat));
        let mut at = kept.or_else(|| {
            let free = |c: char| is_seat(c) && c != 'x';
            let mut rows = self.rows.iter().enumerate();
            rows.find_map(|(row, r)| Some((row, r.as_ref().chars().position(free)?)))
        })?;
        if focused {
            for (keys, way) in [([Key::Down, Key::Up], (1, 0)), ([Key::Right, Key::Left], (0, 1))] {
                let by = steps(ui, keys) as isize;
                for _ in 0..by.abs() {
                    at = self.next(at, (way.0 * by.signum(), way.1 * by.signum()));
                }
            }
            let pressed = ui.ctx.input.take_key(Key::Space) || ui.ctx.input.take_key(Key::Enter);
            // Somebody else may have taken it since the keys went there.
            if pressed && self.at(at) != Some('x') {
                self.turn(at);
            }
        }
        Some(at)
    }

    /// Shows one seat with its number in the row. Returns whether it was clicked.
    fn show_seat(
        &mut self,
        ui: &mut Ui,
        id: Id,
        (seat, number): (Seat, usize),
        c: char,
        (min, size): (Vec2, f32),
    ) -> bool {
        let place = Rect::from_min_size(min, Vec2::splat(size));
        let (own, taken) = (id.with(seat), c == 'x');
        let (mut hovered, mut clicked) = (false, false);
        if !taken {
            let r = ui.interact(own, place, Sense::Click);
            offer_hand(ui, &r);
            (hovered, clicked) = (r.hovered, r.clicked);
            if clicked {
                self.turn(seat);
            }
        }
        let on = self.chosen.contains(&seat);
        ui.describe(|| {
            let name = format!("{}{number}", letters(seat.0));
            AccessNode::new(own, Role::CheckBox, place, name).toggled(on).disabled(taken)
        });
        let hover = fade(ui.ctx, own.with("hover"), hovered);
        let kind = self.kinds.iter().find(|k| k.0 == c).map(|k| k.1);
        draw_seat(ui, place, (taken, on), kind, hover);
        if on {
            let style = medium((0.42 * size).max(9.0));
            let text = one_line(ui, &number.to_string(), &style, size);
            let ink = ui.ctx.theme.accent.contrasting();
            ui.painter().text_centered(place, &text, ink, 1.0);
        }
        clicked
    }
}

impl<S: AsRef<str>> Widget for SeatMap<'_, S> {
    /// The response tells whether another seat was chosen.
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const LEAST: f32 = 22.0;
        const FRONT: f32 = 40.0;
        const NAMES: f32 = 26.0;
        let id = ui.name(("seat map", &*self.name));
        let before = self.chosen.clone();
        // One may have been taken in the meantime.
        let mut chosen = std::mem::take(self.chosen);
        chosen.retain(|s| self.at(*s).is_some_and(|c| is_seat(c) && c != 'x'));
        *self.chosen = chosen;
        let widest = self.rows.iter().map(|r| r.as_ref().chars().count()).max().unwrap_or(0);
        let room = ui.available_width().max(1.0);
        let gap = |size: f32| 0.2 * size;
        let fit = (room - NAMES) / (1.2 * widest.max(1) as f32);
        let size = self.size.min(fit.max(LEAST.min(self.size)));
        let step = size + gap(size);
        let front = if self.front.is_empty() { 0.0 } else { FRONT };
        let tall = front + step * self.rows.len() as f32;
        let mut r = ui.allocate_response(id, vec2(room, tall.max(1.0)), Sense::Hover);
        // One stop for the whole hall, and the arrow keys go from seat to seat.
        ui.focusable(&r);
        r.focused = ui.ctx.focus() == Some(id);
        let mut cursor = self.walk(ui, id, r.focused);
        ui.describe(|| {
            let names: Vec<_> =
                self.chosen.iter().map(|s| Self::seat_name(self.rows, *s)).collect();
            AccessNode::new(id, Role::Group, r.rect, &*self.name).value(names.join(", "))
        });
        let wide = NAMES + step * widest as f32;
        ui.at(id.with("seats"), r.rect, |ui| {
            Scroll::horizontal().id(id).height(r.rect.height()).show(ui, |ui| {
                let all = ui.allocate(vec2(wide.max(room), r.rect.height()));
                let start = all.min + vec2(0.5 * (all.width() - wide), 0.0);
                let s = ui.surface;
                if front > 0.0 {
                    let place = rect(start.x + NAMES, start.y, wide - NAMES, 22.0);
                    let corners = theme_corners(ui, 8.0, place);
                    ui.painter().fill(place, corners, s.fill());
                    let text = one_line(ui, &self.front, &medium(11.5), place.width() - 12.0);
                    ui.painter().text_centered(place, &text, s.secondary(), 1.0);
                }
                for row in 0..self.rows.len() {
                    let y = start.y + front + step * row as f32;
                    let name = one_line(ui, &letters(row), &medium(11.0), NAMES);
                    let at = vec2(start.x, y + 0.5 * (size - name.size.y));
                    ui.painter().text(at, &name, s.tertiary());
                    let seats = self.rows[row].as_ref().chars().enumerate();
                    for (n, (i, c)) in seats.filter(|(_, c)| is_seat(*c)).enumerate() {
                        let x = start.x + NAMES + step * i as f32;
                        if self.show_seat(ui, id, ((row, i), n + 1), c, (vec2(x, y), size)) {
                            cursor = Some((row, i));
                        }
                        if cursor == Some((row, i)) {
                            let place = rect(x, y, size, size);
                            let corners = theme_corners(ui, 0.28 * size, place);
                            ui.focus_ring(id, place, corners);
                        }
                    }
                }
            });
        });
        if let Some(cursor) = cursor {
            ui.ctx.set(id, cursor);
        }
        let new = *self.chosen != before;
        changed(r, new)
    }
}

fn theme_corners(ui: &Ui, radius: f32, place: Rect) -> Corners {
    ui.ctx.theme.corners(radius, place.size())
}

fn draw_seat(ui: &mut Ui, place: Rect, (taken, on): (bool, bool), kind: Option<Color>, hover: f32) {
    let corners = theme_corners(ui, 0.28 * place.width(), place);
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let mut painter = ui.painter();
    if taken {
        // A cross, so that it does not only differ by its color.
        painter.fill(place, corners, s.fill().fade(0.5));
        let (c, d) = (place.center(), 0.16 * place.width());
        painter.line(c - vec2(d, d), c + vec2(d, d), 1.5, s.tertiary());
        painter.line(c - vec2(d, -d), c + vec2(d, -d), 1.5, s.tertiary());
    } else if on {
        painter.fill(place, corners, accent);
    } else {
        let color = kind.map_or(s.strong_fill(), |k| k.fade(0.3));
        painter.fill(place, corners, color.fade(1.0 + 0.5 * hover));
        painter.stroke(place, corners, 1.5, kind.unwrap_or(s.tertiary()).fade(0.6 + 0.4 * hover));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_have_names_without_the_aisles() {
        let rows = ["oo_xo", "_o"];
        let name = |seat| SeatMap::seat_name(&rows, seat);
        assert_eq!((name((0, 0)).as_str(), name((0, 3)).as_str()), ("A1", "A3"));
        assert_eq!((name((1, 1)).as_str(), name((0, 2)).as_str()), ("B1", ""));
        assert_eq!((name((9, 0)).as_str(), name((1, 7)).as_str()), ("", ""));
        assert_eq!([0, 25, 26, 701, 702].map(letters), ["A", "Z", "AA", "ZZ", "AAA"]);
    }

    #[test]
    fn the_keys_go_over_what_cannot_be_chosen() {
        let (rows, mut chosen) = (["ox_o", "o"], Vec::new());
        let map = SeatMap::new("", &rows, &mut chosen);
        assert_eq!(map.next((0, 0), (0, 1)), (0, 3));
        assert_eq!(map.next((0, 3), (0, 1)), (0, 3));
        assert_eq!(map.next((0, 0), (1, 0)), (1, 0));
        assert_eq!(map.next((0, 3), (1, 0)), (0, 3));
    }
}
