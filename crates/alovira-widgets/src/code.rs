//! Code on a page.

mod diff;
mod editor;
mod syntax;

use std::ops::RangeInclusive;
use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Corners, Icon, Rect, Response, Sense, Span, TextLayout, TextStyle, Ui, Vec2, Widget, rect, vec2,
};

pub use self::diff::DiffView;
pub use self::editor::CodeEditor;
pub use self::syntax::Syntax;
use crate::exchange::copies;
use crate::press::press;
use crate::scroll::Scroll;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, medium, offer_hand, one_line};

/// Code that is read and copied, not written. Long lines do not wrap, but scroll to the side.
///
/// Alovira does not know any language. The program colors words with [`Span`]s.
///
/// ```
/// use alovira_core::{Color, Mark, Span, Ui};
/// use alovira_widgets::CodeBlock;
///
/// fn example(ui: &mut Ui) {
///     let code = "fn main() {\n    println!(\"Hi\");\n}";
///     let colors = [Span::new(0..2, Mark::color(Color::PURPLE))];
///     ui.add(CodeBlock::new(code).title("main.rs").numbers().spans(&colors).mark(2..=2));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct CodeBlock<'a> {
    text: Text<'a>,
    title: Text<'a>,
    spans: &'a [Span],
    first: Option<usize>,
    marked: Vec<RangeInclusive<usize>>,
    height: Option<f32>,
    /// What the button copies, if that is not the code that is shown.
    whole: Option<&'a str>,
}

/// Space around the code.
const PADDING: f32 = 12.0;
/// Height of the line with the title.
const HEAD: f32 = 36.0;
/// From the edges to the middle of the button that copies.
const COPY: f32 = 20.0;

impl<'a> CodeBlock<'a> {
    /// Some lines of code.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self {
            text: text.into(),
            title: "".into(),
            spans: &[],
            first: None,
            marked: Vec::new(),
            height: None,
            whole: None,
        }
    }

    /// Copies a longer text, of which only a part is shown.
    pub(crate) fn copies(mut self, whole: &'a str) -> Self {
        self.whole = Some(whole);
        self
    }

    /// A line above the code, such as the name of the file.
    pub fn title(mut self, title: impl Into<Text<'a>>) -> Self {
        self.title = title.into();
        self
    }

    /// Colors and styles for some bytes of the text.
    pub fn spans(mut self, spans: &'a [Span]) -> Self {
        self.spans = spans;
        self
    }

    /// Numbers the lines from 1 on.
    pub fn numbers(self) -> Self {
        self.numbers_from(1)
    }

    /// Numbers the lines, for a part of a longer file.
    pub fn numbers_from(mut self, first: usize) -> Self {
        self.first = Some(first);
        self
    }

    /// Marks some lines, by the numbers that they have or would have.
    pub fn mark(mut self, lines: RangeInclusive<usize>) -> Self {
        self.marked.push(lines);
        self
    }

    /// Height of the code in points. What is longer scrolls.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(2.0 * PADDING));
        self
    }

    /// The number of a line, counted from zero.
    fn number(&self, line: usize) -> usize {
        self.first.unwrap_or(1).saturating_add(line)
    }

    /// Draws the part of a band behind each marked line that lies in `view`. `top` is where the code
    /// begins.
    fn draw_marks(&self, ui: &mut Ui, layout: &TextLayout, (view, top): (Rect, f32)) {
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter().clipped(view);
        for (i, line) in layout.lines.iter().enumerate() {
            let place = rect(view.min.x, top + line.rect.min.y, view.width(), line.rect.height());
            let number = self.number(i);
            if place.intersects(view) && self.marked.iter().any(|m| m.contains(&number)) {
                painter.fill(place, Corners::Sharp, accent.alpha(0.14));
            }
        }
    }

    /// Draws the numbers of the lines that can be seen in `view`, which ends at the code.
    fn draw_numbers(
        &self,
        ui: &mut Ui,
        style: &TextStyle,
        layout: &TextLayout,
        (view, top): (Rect, f32),
    ) {
        let ink = ui.surface.tertiary();
        for (i, line) in layout.lines.iter().enumerate() {
            let y = top + line.rect.min.y;
            if y + line.rect.height() < view.min.y || y > view.max.y {
                continue;
            }
            let number = ui.layout_text(&self.number(i).to_string(), style, None);
            let at = vec2(view.max.x - number.size.x, y);
            ui.painter().clipped(view).text(at, &number, ink);
        }
    }

    /// Shows the code, and the numbers beside it.
    fn show_lines(&self, ui: &mut Ui, r: &Response, body: Rect, layout: &Arc<TextLayout>) {
        let style = code_style(ui);
        let lines = layout.lines.len();
        let gutter = if self.first.is_some() {
            let widest = self.number(lines.saturating_sub(1)).to_string();
            let widest = ui.layout_text(&"0".repeat(widest.len()), &style, None);
            widest.size.x + 2.0 * PADDING
        } else {
            PADDING
        };
        // Without a title, the button that copies is beside the first line.
        let button = if self.title.is_empty() { 2.0 * COPY } else { 0.0 };
        let view = Rect::from_min_max(
            vec2(body.min.x + gutter, body.min.y),
            vec2((body.max.x - button).max(body.min.x + gutter), body.max.y),
        );
        let scroll = if self.height.is_some() { Scroll::both() } else { Scroll::horizontal() };
        let scroll = scroll.id("code").height(view.height());
        let top = ui.at(r.id.with("lines"), view, |ui| {
            scroll.show(ui, |ui| {
                let size = layout.size + vec2(PADDING, 2.0 * PADDING);
                let place = ui.allocate(size.max(vec2(0.0, view.height())));
                let (at, ink) = (place.min + vec2(0.0, PADDING), ui.surface.text());
                self.draw_marks(ui, layout, (view, at.y));
                ui.painter().text(at, layout, ink);
                ui.readable(at, layout);
                at.y
            })
        });
        let left = Rect::from_min_max(body.min, vec2(view.min.x, body.max.y));
        let right = Rect::from_min_max(vec2(view.max.x, body.min.y), body.max);
        for beside in [left, right] {
            self.draw_marks(ui, layout, (beside, top.inner));
        }
        if self.first.is_some() {
            let numbers = Rect::from_min_max(body.min, vec2(view.min.x - PADDING, body.max.y));
            self.draw_numbers(ui, &style, layout, (numbers, top.inner));
        }
    }

    /// The button that copies all of it.
    fn show_copy(&self, ui: &mut Ui, all: &Response, center: Vec2) {
        let id = all.id.with("copy");
        let place = Rect::from_center_size(center, Vec2::splat(26.0));
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let copied = copies(ui, &r, self.whole.unwrap_or(&self.text));
        let done = fade(ui.ctx, id.with("done"), copied);
        let p = press(ui, &r, 1.0);
        let (s, good, words) = (ui.surface, ui.ctx.theme.success, ui.ctx.theme.words);
        let corners = ui.ctx.theme.corners(8.0, place.size());
        let mut painter = ui.painter();
        painter.fill(p.rect, corners, s.fill().fade(p.hover));
        for (icon, ink, seen) in
            [(Icon::Copy, s.secondary(), 1.0 - done), (Icon::Check, good, done)]
        {
            painter.icon(p.rect.center(), 15.0 * (0.7 + 0.3 * seen), icon, ink.fade(seen));
        }
        ui.focus_ring(id, place, corners);
        let says = if copied { words.copied } else { words.copy };
        ui.describe(|| AccessNode::new(id, Role::Button, place, says));
        tooltip(ui, &r, says);
    }
}

fn code_style(ui: &Ui) -> TextStyle {
    TextStyle::new((0.92 * ui.ctx.theme.body_size).round()).monospace()
}

impl Widget for CodeBlock<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("code", &*self.title));
        // A break at the very end begins no line of its own.
        let text = self.text.trim_end_matches(['\n', '\r']);
        let style = code_style(ui);
        let layout = ui.layout_marked(text, self.spans, &style, None);
        let head = if self.title.is_empty() { 0.0 } else { HEAD };
        let whole = layout.size.y + 2.0 * PADDING;
        let height = self.height.map_or(whole, |h| h.min(whole)).max(2.0 * COPY);
        let size = vec2(ui.available_width(), head + height);
        let r = ui.allocate_response(id, size, Sense::Hover);

        let (s, all) = (ui.surface, r.rect);
        let corners = ui.ctx.theme.corners(12.0, all.size());
        ui.painter().fill(all, corners, s.fill());
        let body = rect(all.min.x, all.min.y + head, all.width(), height);
        if head > 0.0 {
            let room = all.width() - 2.0 * PADDING - 2.0 * COPY;
            let title = one_line(ui, &self.title, &medium(12.5), room);
            let y = all.min.y + 0.5 * (head - title.size.y);
            let mut painter = ui.painter();
            painter.text(vec2(all.min.x + PADDING, y), &title, s.secondary());
            let line = rect(all.min.x, body.min.y - 1.0, all.width(), 1.0);
            painter.fill(line, Corners::Sharp, s.separator());
        }
        ui.describe(|| {
            let name = if self.title.is_empty() { text } else { &*self.title };
            let node = AccessNode::new(id, Role::Label, all, name);
            if self.title.is_empty() { node } else { node.value(text) }
        });
        self.show_lines(ui, &r, body, &layout);
        self.show_copy(ui, &r, vec2(all.max.x - COPY, all.min.y + COPY.min(0.5 * HEAD)));
        r
    }
}
