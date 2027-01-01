//! What is in a file, byte by byte.

use std::fmt::Write as _;
use std::ops::Range;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Color, Rect, Response, Sense, TextStyle, Ui, Vec2, Widget, rect, vec2};

use crate::numbers::steps;
use crate::scroll::Scroll;
use crate::util::{Text, changed, in_view, medium};

/// The bytes of a file as numbers and as letters. Only what can be seen is worked on, so the file can have any
/// size.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::HexView;
///
/// fn file(ui: &mut Ui, bytes: &[u8], chosen: &mut Option<usize>) {
///     let head = [(0..8, Color::hex(0x257DE0))];
///     ui.add(HexView::new("picture.png", bytes).marks(&head).chosen(chosen).height(320.0));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct HexView<'a> {
    name: Text<'a>,
    bytes: &'a [u8],
    marks: &'a [(Range<usize>, Color)],
    chosen: Option<&'a mut Option<usize>>,
    height: f32,
}

impl<'a> HexView<'a> {
    /// The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, bytes: &'a [u8]) -> Self {
        Self { name: name.into(), bytes, marks: &[], chosen: None, height: 280.0 }
    }

    /// Colors behind parts of the file, such as its head.
    pub fn marks(mut self, marks: &'a [(Range<usize>, Color)]) -> Self {
        self.marks = marks;
        self
    }

    /// Lets the user choose a byte with a click, or with the arrow keys.
    pub fn chosen(mut self, chosen: &'a mut Option<usize>) -> Self {
        self.chosen = Some(chosen);
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }
}

/// Height of a line in points.
const LINE: f32 = 20.0;

/// Where the parts of a line are.
#[derive(Clone, Copy)]
struct Line {
    place: Rect,
    /// Width of a letter.
    letter: f32,
    /// Where the bytes begin as numbers, and as letters.
    numbers: f32,
    signs: f32,
}

impl Line {
    /// With `n` bytes behind a place in the file of `offset` letters.
    fn new(place: Rect, letter: f32, offset: usize, n: usize) -> Self {
        let numbers = place.min.x + (offset + 2) as f32 * letter;
        let signs = numbers + (3 * n + 1) as f32 * letter;
        Self { place, letter, numbers, signs }
    }

    /// Which of so many bytes is at a point.
    fn at(&self, p: Vec2, count: usize) -> Option<usize> {
        let (a, b) = ((p.x - self.numbers) / self.letter + 0.5, (p.x - self.signs) / self.letter);
        let i = if b >= 0.0 { b } else { a / 3.0 };
        (a >= 0.0 && (i as usize) < count).then_some(i as usize)
    }

    /// Behind a byte as a number, and as a letter.
    fn spots(&self, i: usize) -> [Rect; 2] {
        let (letter, top) = (self.letter, self.place.min.y);
        let x = self.numbers + (3 * i) as f32 * letter;
        [
            rect(x - 0.5 * letter, top, 3.0 * letter, LINE),
            rect(self.signs + i as f32 * letter, top, letter, LINE),
        ]
    }

    /// Draws the place in the file, and the bytes there as numbers and as letters.
    fn draw(&self, ui: &mut Ui, at: &str, part: &[u8], style: &TextStyle) {
        let (ink, quiet, faint) =
            (ui.surface.text(), ui.surface.secondary(), ui.surface.tertiary());
        let mut numbers = String::with_capacity(3 * part.len());
        for b in part {
            let _ = write!(numbers, "{b:02X} ");
        }
        let sign = |b: &u8| if (b' '..=b'~').contains(b) { char::from(*b) } else { '.' };
        let signs: String = part.iter().map(sign).collect();
        for (x, text, color) in [
            (self.place.min.x, at, faint),
            (self.numbers, numbers.trim_end(), ink),
            (self.signs, &signs, quiet),
        ] {
            let text = ui.layout_text(text, style, None);
            let y = self.place.center().y - 0.5 * text.size.y;
            ui.painter().text(vec2(x, y), &text, color);
        }
    }
}

/// How many bytes fit into a line, of 4, 8, 16 and 32.
fn bytes_in_line(room: f32, letter: f32, offset: usize) -> usize {
    // A number has three letters with its gap, and there is one more gap in the middle.
    let wide = |n: usize| (offset + 2 + 3 * n + 2 + n) as f32 * letter;
    [32, 16, 8].into_iter().find(|n| wide(*n) <= room).unwrap_or(4)
}

/// The byte that the keys go to from another one, with `n` bytes in a line and `page` lines in sight.
fn walked(
    ui: &mut Ui,
    from: Option<usize>,
    last: usize,
    (n, page): (usize, usize),
) -> Option<usize> {
    let along = steps(ui, [Key::Right, Key::Left]) as isize;
    let pages = steps(ui, [Key::PageDown, Key::PageUp]) as isize;
    let down = steps(ui, [Key::Down, Key::Up]) as isize + pages * page as isize;
    let mut to = match from {
        _ if (along, down) == (0, 0) => from,
        // The first key goes to the first byte.
        None => Some(0),
        Some(from) => {
            let from = from.min(last).saturating_add_signed(along).min(last);
            let line = (from / n).saturating_add_signed(down).min(last / n);
            Some((line * n + from % n).min(last))
        }
    };
    for (key, end) in [(Key::Home, 0), (Key::End, last)] {
        if ui.ctx.input.take_key(key) {
            to = Some(end);
        }
    }
    to
}

impl HexView<'_> {
    /// Draws what is behind the bytes of a line: the marks, and the bytes under the pointer and chosen.
    fn draw_behind(
        &self,
        ui: &mut Ui,
        line: &Line,
        bytes: Range<usize>,
        [under, chosen]: [Option<usize>; 2],
    ) {
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter();
        for (range, color) in self.marks {
            let a = range.start.max(bytes.start).min(bytes.end);
            let b = range.end.max(a).min(bytes.end);
            if a < b {
                let ([a, c], [b, d]) =
                    (line.spots(a - bytes.start), line.spots(b - 1 - bytes.start));
                painter.fill(a.union(b), 0.0, color.fade(0.22));
                painter.fill(c.union(d), 0.0, color.fade(0.22));
            }
        }
        for (i, color) in [(under, accent.fade(0.18)), (chosen, accent.fade(0.45))] {
            for spot in i.filter(|i| *i < bytes.len()).into_iter().flat_map(|i| line.spots(i)) {
                painter.fill(spot, 3.0, color);
            }
        }
    }
}

impl Widget for HexView<'_> {
    /// The response tells whether another byte was chosen.
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("hex view", &*self.name));
        let style = medium((0.92 * ui.ctx.theme.body_size).round()).monospace();
        let letter = ui.layout_text("0000000000", &style, None).size.x / 10.0;
        let last = self.bytes.len().saturating_sub(1);
        let offset = format!("{last:X}").len().max(4);
        let n = bytes_in_line(ui.available_width() - 12.0, letter, offset);
        let lines = self.bytes.len().div_ceil(n);
        let before = self.chosen.as_deref().copied().flatten();
        let mut chosen = before;
        let size = vec2(ui.available_width().max(1.0), self.height);
        let r = ui.allocate_response(id, size, Sense::Hover);
        ui.describe(|| {
            let said = match before.and_then(|i| Some((i, self.bytes.get(i)?))) {
                Some((i, b)) => format!("{i:X}: {b:02X}"),
                None => self.bytes.len().to_string(),
            };
            AccessNode::new(id, Role::Group, r.rect, &*self.name).value(said)
        });
        let usable = self.chosen.is_some();
        if usable && !self.bytes.is_empty() {
            ui.focusable(&r);
            if r.focused {
                let page = ((self.height / LINE) as usize).saturating_sub(1).max(1);
                chosen = walked(ui, before, last, (n, page));
            }
        }
        ui.at(id.with("bytes"), r.rect, |ui| {
            ui.spacing = 0.0;
            let scroll = Scroll::vertical().id(id).height(self.height);
            if let Some(i) = chosen.filter(|_| chosen != before) {
                let at = scroll.offset(ui).y;
                let y = in_view(at, (i / n) as f32 * LINE, LINE, self.height);
                if y != at {
                    scroll.scroll_to(ui, vec2(0.0, y));
                }
            }
            scroll.show_rows(ui, LINE, lines, |ui, rows| {
                for row in rows {
                    let place = ui.allocate(vec2(ui.available_width(), LINE));
                    let line = Line::new(place, letter, offset, n);
                    let from = row * n;
                    let bytes = from..(from + n).min(self.bytes.len());
                    let hover = r.pointer.or(ui.ctx.input.pointer).filter(|p| {
                        place.contains(*p) && ui.clip().contains(*p) && r.rect.contains(*p)
                    });
                    let under = hover.and_then(|p| line.at(p, bytes.len()));
                    if usable {
                        let press = ui.interact(id.with(("line", row)), place, Sense::Click);
                        if press.clicked && under.is_some() {
                            chosen = under.map(|i| from + i);
                            ui.ctx.set_focus(Some(id));
                        }
                    }
                    let here = chosen.and_then(|c| c.checked_sub(from));
                    self.draw_behind(ui, &line, bytes.clone(), [under, here]);
                    line.draw(ui, &format!("{from:0offset$X}"), &self.bytes[bytes], &style);
                }
            });
        });
        ui.focus_ring(id, r.rect, 6.0);
        if let Some(out) = &mut self.chosen {
            **out = chosen;
        }
        changed(r, chosen != before)
    }
}

#[cfg(test)]
mod tests {
    use super::bytes_in_line;

    #[test]
    fn as_many_bytes_as_fit_are_in_a_line() {
        assert_eq!(bytes_in_line(2000.0, 8.0, 4), 32);
        assert_eq!(bytes_in_line(600.0, 8.0, 4), 16);
        assert_eq!(bytes_in_line(330.0, 8.0, 4), 8);
        assert_eq!(bytes_in_line(10.0, 8.0, 4), 4);
    }
}
