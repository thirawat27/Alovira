//! What changed between two texts.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, Id, Rect, Response, Sense, TextStyle, Ui, Vec2, Widget, rect, vec2,
};

use super::{HEAD, PADDING, code_style};
use crate::scroll::Scroll;
use crate::util::{Text, medium, one_line};

/// Two forms of a text with the lines that went and the lines that came, like for a change of a program.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::DiffView;
///
/// fn change(ui: &mut Ui, before: &str, after: &str) {
///     ui.add(DiffView::new(before, after).title("main.rs").around(3));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct DiffView<'a> {
    before: Text<'a>,
    after: Text<'a>,
    title: Text<'a>,
    around: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    /// Its number in both texts.
    Same(usize, usize),
    Gone(usize),
    New(usize),
    /// So many lines that are the same are left out.
    Hidden(usize),
}

/// Finds the lines that went and those that came.
fn compare(before: &[&str], after: &[&str]) -> Vec<Line> {
    /// More pairs of lines than this would take too long to compare, and much memory.
    const MOST: usize = 4_000_000;
    let start = before.iter().zip(after).take_while(|(a, b)| a == b).count();
    let (a, b) = (&before[start..], &after[start..]);
    let end = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&a[..a.len() - end], &b[..b.len() - end]);
    let mut out: Vec<Line> = (0..start).map(|i| Line::Same(i, i)).collect();
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j) = (0, 0);
    if n.saturating_mul(m) <= MOST {
        // The length of what both have in common from each pair of lines on.
        let wide = m + 1;
        let mut common = vec![0u32; (n + 1) * wide];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                common[i * wide + j] = if a[i] == b[j] {
                    common[(i + 1) * wide + j + 1] + 1
                } else {
                    common[(i + 1) * wide + j].max(common[i * wide + j + 1])
                };
            }
        }
        while i < n && j < m {
            if a[i] == b[j] {
                out.push(Line::Same(start + i, start + j));
                (i, j) = (i + 1, j + 1);
            } else if common[(i + 1) * wide + j] >= common[i * wide + j + 1] {
                out.push(Line::Gone(start + i));
                i += 1;
            } else {
                out.push(Line::New(start + j));
                j += 1;
            }
        }
    }
    out.extend((i..n).map(|i| Line::Gone(start + i)));
    out.extend((j..m).map(|j| Line::New(start + j)));
    out.extend((0..end).map(|k| Line::Same(start + n + k, start + m + k)));
    out
}

/// Leaves out what is far from a change.
fn shorten(lines: Vec<Line>, around: usize) -> Vec<Line> {
    let same = |l: &Line| matches!(l, Line::Same(..));
    let changes: Vec<usize> = (0..lines.len()).filter(|i| !same(&lines[*i])).collect();
    let near = |i: usize| {
        let next = changes.partition_point(|c| *c < i);
        let before = next.checked_sub(1).map(|n| i - changes[n]);
        let after = changes.get(next).map(|c| c - i);
        before.into_iter().chain(after).any(|far| far <= around)
    };
    let mut out = Vec::new();
    for (i, line) in lines.into_iter().enumerate() {
        match out.last_mut() {
            _ if near(i) => out.push(line),
            Some(Line::Hidden(many)) => *many += 1,
            _ => out.push(Line::Hidden(1)),
        }
    }
    out
}

impl<'a> DiffView<'a> {
    /// The text as it was, and as it is.
    pub fn new(before: impl Into<Text<'a>>, after: impl Into<Text<'a>>) -> Self {
        Self { before: before.into(), after: after.into(), title: "".into(), around: None }
    }

    /// A line above the text, such as the name of the file. How many lines came and went is beside it.
    pub fn title(mut self, title: impl Into<Text<'a>>) -> Self {
        self.title = title.into();
        self
    }

    /// Only shows so many lines before and after each change.
    pub fn around(mut self, lines: usize) -> Self {
        self.around = Some(lines);
        self
    }

    /// The lines to show and the width of the widest, which are only worked out again when a text or its
    /// letters changed.
    fn known(
        &self,
        ui: &mut Ui,
        id: Id,
        (before, after): (&[&str], &[&str]),
        (style, unit): (&TextStyle, Vec2),
    ) -> Known {
        let letters = [unit.x, unit.y, ui.ctx.pixels_per_point()].map(f32::to_bits);
        let of = Id::new((&*self.before, &*self.after, self.around, letters));
        if let Some(known) = ui.ctx.try_get::<Known>(id).filter(|known| known.of == of) {
            return known;
        }
        let lines = compare(before, after);
        let lines = match self.around {
            Some(around) => shorten(lines, around),
            None => lines,
        };
        let wide = |line| ui.layout_text(text_of(line, before, after), style, None).size.x;
        let widest = lines.iter().map(wide).fold(0.0, f32::max);
        let known = Known { of, lines: Arc::new(lines), widest };
        ui.ctx.set(id, known.clone());
        known
    }
}

/// What was worked out for two texts.
#[derive(Clone)]
struct Known {
    of: Id,
    lines: Arc<Vec<Line>>,
    widest: f32,
}

fn text_of<'t>(line: &Line, before: &[&'t str], after: &[&'t str]) -> &'t str {
    match line {
        Line::Same(_, b) | Line::New(b) => after[*b],
        Line::Gone(a) => before[*a],
        Line::Hidden(_) => "\u{22ef}",
    }
}

impl DiffView<'_> {
    /// The title, and how many lines came and went.
    fn draw_head(&self, ui: &mut Ui, head: Rect, (came, went): (usize, usize)) {
        let (green, red) = (ui.ctx.theme.success, ui.ctx.theme.danger);
        let mut right = head.max.x - PADDING;
        let c = head.min.y + 0.5 * head.height();
        for (many, color, sign) in [(went, red, '-'), (came, green, '+')] {
            let text = ui.layout_text(&format!("{sign}{many}"), &medium(12.5), None);
            right -= text.size.x;
            let ink = crate::util::readable(ui, color);
            ui.painter().text(vec2(right, c - 0.5 * text.size.y), &text, ink);
            right -= 10.0;
        }
        let s = ui.surface;
        let title = one_line(ui, &self.title, &medium(12.5), right - head.min.x - PADDING);
        let at = vec2(head.min.x + PADDING, c - 0.5 * title.size.y);
        ui.painter().text(at, &title, s.secondary());
        let line = rect(head.min.x, head.max.y - 1.0, head.width(), 1.0);
        ui.painter().fill(line, Corners::Sharp, s.separator());
    }
}

impl Widget for DiffView<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("diff", &*self.title));
        let (before, after): (Vec<&str>, Vec<&str>) =
            (self.before.lines().collect(), self.after.lines().collect());
        let style = code_style(ui);
        let unit = ui.layout_text("0", &style, None).size;
        let Known { lines, widest, .. } = self.known(ui, id, (&before, &after), (&style, unit));
        let row = unit.y + 2.0;
        let digits = before.len().max(after.len()).max(1).to_string().len() as f32;
        let numbers = PADDING + (2.0 * digits + 1.0) * unit.x;
        let left = numbers + 3.0 * unit.x;
        let came = lines.iter().filter(|l| matches!(l, Line::New(_))).count();
        let went = lines.iter().filter(|l| matches!(l, Line::Gone(_))).count();
        let head = if self.title.is_empty() { 0.0 } else { HEAD };
        let body = row * lines.len() as f32 + 2.0 * PADDING;
        let r = ui.allocate_response(id, vec2(ui.available_width(), head + body), Sense::Hover);

        let (s, all) = (ui.surface, r.rect);
        let (green, red) = (ui.ctx.theme.success, ui.ctx.theme.danger);
        let corners = ui.ctx.theme.corners(12.0, all.size());
        ui.painter().fill(all, corners, s.fill());
        if head > 0.0 {
            self.draw_head(ui, rect(all.min.x, all.min.y, all.width(), head), (came, went));
        }
        let top = all.min.y + head + PADDING;
        let place = |i: usize| rect(all.min.x, top + row * i as f32, all.width(), row);
        let clip = ui.clip();
        let seen = |i: usize| place(i).intersects(clip);
        let band = |line: &Line| match line {
            Line::New(_) => green.alpha(0.16),
            Line::Gone(_) => red.alpha(0.14),
            Line::Hidden(_) => s.fill(),
            Line::Same(..) => Color::TRANSPARENT,
        };
        // Bands, numbers and signs stand still, and the text beside them scrolls.
        for (i, line) in lines.iter().enumerate().filter(|(i, _)| seen(*i)) {
            ui.painter().fill(place(i), Corners::Sharp, band(line));
            let (old, new, sign) = match line {
                Line::Same(a, b) => (Some(a), Some(b), ""),
                Line::Gone(a) => (Some(a), None, "-"),
                Line::New(b) => (None, Some(b), "+"),
                Line::Hidden(_) => continue,
            };
            let first = all.min.x + PADDING + digits * unit.x;
            for (number, end) in [(old, first), (new, first + (digits + 1.0) * unit.x)] {
                let Some(number) = number else { continue };
                let text = ui.layout_text(&(number + 1).to_string(), &style, None);
                let at = vec2(end - text.size.x, place(i).min.y + 1.0);
                ui.painter().text(at, &text, s.tertiary());
            }
            let sign = ui.layout_text(sign, &style, None);
            let at = vec2(all.min.x + numbers + unit.x, place(i).min.y + 1.0);
            ui.painter().text(at, &sign, s.secondary());
        }
        let view = rect(all.min.x + left, all.min.y + head, all.width() - left, body);
        ui.at(id.with("lines"), view, |ui| {
            Scroll::horizontal().id("diff").height(view.height()).show(ui, |ui| {
                let start = ui.cursor().x;
                for (i, line) in lines.iter().enumerate().filter(|(i, _)| seen(*i)) {
                    let layout = ui.layout_text(text_of(line, &before, &after), &style, None);
                    ui.painter().text(vec2(start, place(i).min.y + 1.0), &layout, s.text());
                }
                ui.allocate(vec2(widest + PADDING, view.height()));
            });
        });
        ui.describe(|| {
            let name = if self.title.is_empty() { "+ / -" } else { &*self.title };
            AccessNode::new(id, Role::Label, all, name).value(format!("+{came} -{went}"))
        });
        r
    }
}

#[cfg(test)]
mod tests {
    use super::Line::{Gone, Hidden, New, Same};
    use super::*;

    #[test]
    fn changed_lines_are_found() {
        let before = ["a", "b", "c", "d"];
        let after = ["a", "c", "x", "d"];
        let got = compare(&before, &after);
        assert_eq!(got, [Same(0, 0), Gone(1), Same(2, 1), New(2), Same(3, 3)]);
        assert_eq!(compare(&[], &["a"]), [New(0)]);
        assert_eq!(compare(&["a"], &[]), [Gone(0)]);
        assert_eq!(compare(&["a", "a"], &["a"]), [Same(0, 0), Gone(1)]);
        assert!(compare(&[], &[]).is_empty());
    }

    #[test]
    fn what_is_far_from_a_change_is_left_out() {
        let before: Vec<String> = (0..20).map(|i| i.to_string()).collect();
        let mut after = before.clone();
        after[10] = "x".into();
        let a: Vec<&str> = before.iter().map(String::as_str).collect();
        let b: Vec<&str> = after.iter().map(String::as_str).collect();
        let got = shorten(compare(&a, &b), 2);
        let near = [Hidden(8), Same(8, 8), Same(9, 9), Gone(10), New(10), Same(11, 11)];
        assert_eq!(got[..6], near);
        assert_eq!(got[6..], [Same(12, 12), Hidden(7)]);
        assert_eq!(shorten(vec![Same(0, 0), Same(1, 1)], 2), [Hidden(2)]);
    }
}
