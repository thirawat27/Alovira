//! What is in a JSON text, as a tree.

mod read;

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Id, Mark, Sense, Span, Ui, vec2};

use self::read::{Kind, Part, path, read};
use crate::code::CodeBlock;
use crate::scroll::Scroll;
use crate::util::{fade, medium, readable, turning_arrow};

/// A JSON text as a tree whose objects and lists open and close, such as the answer of a server. Only what can be
/// seen is laid out, so the text can be long.
///
/// If the text has a mistake, it shows the text with the line of the mistake.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::JsonView;
///
/// fn answer(ui: &mut Ui, text: &str) {
///     if let Some(path) = JsonView::new("Answer", text).height(320.0).show(ui) {
///         // Such as `$.people[2].name`.
///         ui.ctx.copy_text(path);
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "it only appears with `show`"]
pub struct JsonView<'a> {
    name: &'a str,
    text: &'a str,
    open: usize,
    height: f32,
}

#[derive(Default)]
struct State {
    /// Of the text that the parts are from.
    hash: Option<u64>,
    parts: Vec<Part>,
    /// Where a mistake is.
    wrong: Option<usize>,
    closed: HashSet<usize>,
    /// The parts that show, in their order.
    rows: Vec<usize>,
    chosen: Option<usize>,
}

impl State {
    fn read(&mut self, text: &str, open: usize) {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let hash = hasher.finish();
        if self.hash == Some(hash) {
            return;
        }
        *self = Self { hash: Some(hash), ..Self::default() };
        match read(text) {
            Ok(parts) => self.parts = parts,
            Err(at) => self.wrong = Some(at),
        }
        let deep = |(i, p): (usize, &Part)| (p.count > 0 && p.depth >= open).then_some(i);
        self.closed = self.parts.iter().enumerate().filter_map(deep).collect();
        self.find_rows();
    }

    fn find_rows(&mut self) {
        self.rows.clear();
        let mut i = 0;
        while let Some(part) = self.parts.get(i) {
            self.rows.push(i);
            i = if self.closed.contains(&i) { part.next } else { i + 1 };
        }
    }
}

/// The line and the letter of a byte, both from 1 on.
fn place_of(text: &str, at: usize) -> (usize, usize) {
    let before = text.get(..at).unwrap_or(text);
    let line = before.rfind('\n').map_or(0, |n| n + 1);
    (before.matches('\n').count() + 1, before[line..].chars().count() + 1)
}

/// What is shown of a text with a mistake at this byte. Only a part of a long one, because all of its letters are
/// laid out again when one of them changes.
fn around(text: &str, at: usize) -> Range<usize> {
    const MOST: usize = 16 << 10;
    if text.len() <= 2 * MOST {
        return 0..text.len();
    }
    let from = text.floor_char_boundary(at.saturating_sub(MOST));
    let to = text.floor_char_boundary(at.saturating_add(MOST).min(text.len()));
    // Whole lines, unless one is that long.
    let start = text[from..at].find('\n').filter(|_| from > 0).map_or(from, |n| from + n + 1);
    let end = text[at..to].rfind('\n').filter(|_| to < text.len()).map_or(to, |n| at + n);
    start..end
}

/// As much of a name or a value as a line can show.
fn shortened(text: &str, at: Range<usize>) -> (&str, bool) {
    const MOST: usize = 400;
    let all = &text[at];
    match all.char_indices().nth(MOST) {
        Some((end, _)) => (&all[..end], true),
        None => (all, false),
    }
}

impl<'a> JsonView<'a> {
    const ROW: f32 = 24.0;
    const STEP: f32 = 18.0;

    /// The name is what a screen reader says.
    pub fn new(name: &'a str, text: &'a str) -> Self {
        Self { name, text, open: 2, height: 280.0 }
    }

    /// How many levels are open at first. Two are usual.
    pub fn open(mut self, levels: usize) -> Self {
        self.open = levels;
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Shows it. Returns the way to a value that was clicked, such as `$.people[2].name`.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui));
        }
        let id = ui.name(("json", self.name));
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        s.read(self.text, self.open);
        if let Some(at) = s.wrong {
            let at = self.text.floor_char_boundary(at);
            let (line, letter) = place_of(self.text, at);
            let danger = readable(ui, ui.ctx.theme.danger);
            ui.text(&format!("{line}:{letter}"), &medium(12.5).monospace(), danger);
            let part = around(self.text, at);
            let first = line - self.text[part.start..at].matches('\n').count();
            let code = CodeBlock::new(&self.text[part]).copies(self.text).numbers_from(first);
            ui.add(code.mark(line..=line).height(self.height));
            ui.ctx.set(id, s);
            return None;
        }
        let area = ui.allocate(vec2(ui.available_width(), self.height));
        ui.describe(|| AccessNode::new(id, Role::Tree, area, self.name));
        let since = ui.ctx.described();
        let mut clicked = None;
        ui.at(id, area, |ui| {
            ui.spacing = 0.0;
            let scroll = Scroll::vertical().id("json").height(self.height);
            scroll.show_rows(ui, Self::ROW, s.rows.len(), |ui, rows| {
                for i in &s.rows[rows] {
                    let open = !s.closed.contains(i);
                    if self.show_part(ui, id.with(i), &s.parts[*i], open, s.chosen == Some(*i)) {
                        clicked = Some(*i);
                    }
                }
            });
        });
        ui.ctx.describe_parts(since, id);
        if let Some(i) = clicked {
            s.chosen = Some(i);
            if s.parts[i].count > 0 {
                if !s.closed.remove(&i) {
                    s.closed.insert(i);
                }
                s.find_rows();
            }
            ui.ctx.request_repaint();
        }
        let way = clicked.map(|i| path(self.text, &s.parts, i));
        ui.ctx.set(id, s);
        way
    }

    /// Returns whether it was clicked.
    fn show_part(&self, ui: &mut Ui, id: Id, part: &Part, open: bool, chosen: bool) -> bool {
        const ARROW: f32 = 20.0;
        let r = ui.allocate_response(id, vec2(ui.available_width(), Self::ROW), Sense::Click);
        ui.focusable(&r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let turned = fade(ui.ctx, id.with("open"), open);
        let (theme, soft) = (&ui.ctx.theme, ui.surface.secondary());
        let tint = |c: Color| readable(ui, c);
        let color = match part.kind {
            Kind::Object | Kind::Array => soft,
            Kind::Text => tint(theme.success),
            Kind::Number => tint(theme.accent),
            Kind::Word => tint(theme.warning),
        };
        let mut text = String::new();
        let mut spans = Vec::new();
        let mut add = |new: &str, mark: Mark| {
            let from = text.len();
            text.push_str(new);
            spans.push(Span::new(from..text.len(), mark));
        };
        if let Some(key) = &part.key {
            let (key, cut) = shortened(self.text, key.start + 1..key.end - 1);
            add(key, Mark::PLAIN);
            add(if cut { "…: " } else { ": " }, Mark::color(soft));
        } else if part.parent.is_some() {
            add(&format!("{}: ", part.place), Mark::color(soft));
        }
        match (part.kind, part.count) {
            (Kind::Object, 0) => add("{}", Mark::color(soft)),
            (Kind::Array, 0) => add("[]", Mark::color(soft)),
            (Kind::Object, n) => add(&format!("{{{n}}}"), Mark::color(soft)),
            (Kind::Array, n) => add(&format!("[{n}]"), Mark::color(soft)),
            _ => {
                let (value, cut) = shortened(self.text, part.at.clone());
                add(value, Mark::color(color));
                if cut {
                    add("…", Mark::color(soft));
                }
            }
        }
        // Very deep ones stay in sight.
        let deep = (part.depth as f32 * Self::STEP).min(0.5 * r.rect.width());
        let (x, y) = (r.rect.min.x + 4.0 + deep, r.rect.center().y);
        let style = medium(12.5).monospace().max_lines(1);
        let room = (r.rect.max.x - x - ARROW - 6.0).max(8.0);
        let layout = ui.layout_marked(&text, &spans, &style, Some(room));
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let fill = if chosen { accent.alpha(0.18) } else { s.fill().fade(0.8 * hover) };
        let corners = ui.ctx.theme.corners(Corners::Round(6.0), r.rect.size());
        let mut painter = ui.painter();
        painter.fill(r.rect, corners, fill);
        if part.count > 0 {
            turning_arrow(&mut painter, vec2(x + 0.5 * ARROW, y), turned, (3.5, 1.6), soft);
        }
        painter.text(vec2(x + ARROW, y - 0.5 * layout.size.y), &layout, s.text());
        ui.focus_ring(id, r.rect, corners);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::TreeItem, r.rect, &*text).selected(chosen);
            let node = node.level(part.depth + 1);
            if part.count > 0 { node.expanded(open) } else { node }
        });
        r.clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistake_has_a_line_and_a_letter() {
        assert_eq!(place_of("{\n  é x", 7), (2, 5));
        assert_eq!(place_of("", 0), (1, 1));
        assert_eq!(place_of("ab", 9), (1, 3));
    }

    #[test]
    fn a_long_text_shows_whole_lines_around_a_mistake() {
        assert_eq!(around("[1, oops]", 4), 0..9);
        let lines = "één\n".repeat(20_000);
        let at = lines.len() / 2;
        let at = at - at % 6;
        let part = around(&lines, at);
        assert!(part.contains(&at) && part.len() > 30_000 && part.len() < 33_000);
        assert!(lines[part.clone()].starts_with("één\n") && lines[part].ends_with("\néén"));
        // One line that is too long is cut where letters end.
        let line = "é".repeat(50_000);
        let part = around(&line, 50_000);
        assert!(line.get(part.clone()).is_some() && part.len() < 33_000);
        assert_eq!((around(&line, 0).start, around(&line, line.len()).end), (0, line.len()));
    }

    #[test]
    fn closed_ones_hide_what_is_in_them() {
        let mut s = State::default();
        s.read(r#"{"a": {"b": {"c": 1}}, "d": 2}"#, 1);
        assert_eq!(s.rows, [0, 1, 4]);
        s.closed.remove(&1);
        s.find_rows();
        assert_eq!(s.rows, [0, 1, 2, 4]);
        s.read("[1", 1);
        assert!(s.wrong == Some(2) && s.rows.is_empty());
    }
}
