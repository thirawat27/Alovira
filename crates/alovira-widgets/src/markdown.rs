//! Shows text that is written in Markdown.

mod read;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Rect, TextStyle, Ui, Weight, rect, vec2};

use self::read::{Block, Bullet, Page};
use crate::rich::RichText;
use crate::scroll::Scroll;
use crate::util::Text;

/// Text in Markdown: headings, lists, tasks, quotes, tables, code, links, and *leaning*, **bold**
/// and ~~deleted~~ words. HTML and pictures are not shown, only their text.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Markdown;
///
/// fn notes(ui: &mut Ui) {
///     let clicked = Markdown::new("# News\n\n- It is **faster**\n- See [more](page:2)").show(ui);
///     if let Some(address) = clicked {
///         println!("{address}");
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Markdown<'a> {
    text: Text<'a>,
}

impl<'a> Markdown<'a> {
    /// Text to show.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self { text: text.into() }
    }

    /// Shows it. Returns the address of a link that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        let id = ui.name("markdown");
        let mut page: Page = ui.ctx.take(id).unwrap_or_default();
        page.update(&self.text);
        let clicked = ui.keyed("text", |ui| show_blocks(ui, page.blocks())).inner;
        ui.ctx.set(id, page);
        clicked
    }
}

fn show_blocks(ui: &mut Ui, all: &[Block]) -> Option<String> {
    let mut clicked = None;
    let spacing = ui.spacing;
    for (i, block) in all.iter().enumerate() {
        // Items of a list stay close together.
        let close = matches!((block, all.get(i + 1)), (Block::Item(..), Some(Block::Item(..))));
        ui.spacing = if close { 4.0 } else { spacing };
        let next = ui.keyed(i, |ui| show_block(ui, block)).inner;
        clicked = clicked.or(next);
    }
    ui.spacing = spacing;
    clicked
}

fn show_block(ui: &mut Ui, block: &Block) -> Option<String> {
    let size = ui.ctx.theme.body_size;
    match block {
        Block::Heading(level, text) => {
            let scale = [1.7, 1.4, 1.2, 1.05][(*level - 1).min(3)];
            let style = ui.ctx.theme.heading((size * scale).round());
            let since = ui.ctx.described();
            let clicked = text.show_in(ui, Role::Heading, Some(style)).1;
            crate::widgets::set_level(ui, since, *level);
            clicked
        }
        Block::Paragraph(text) => text.show_in(ui, Role::Label, None).1,
        Block::Item(depth, bullet, text) => {
            let left = 22.0 * (*depth as f32 + 1.0);
            let row = ui.layout_text("x", &ui.ctx.theme.body(), None).size.y;
            moved_in(
                ui,
                left,
                |ui| text.show_in(ui, Role::Label, None).1,
                |ui, r| {
                    show_bullet(ui, bullet, rect(r.min.x + left - 22.0, r.min.y, 22.0, row));
                },
            )
        }
        Block::Quote(inside) => moved_in(
            ui,
            16.0,
            |ui| show_blocks(ui, inside),
            |ui, r| {
                let ink = ui.surface.strong_fill();
                let bar = rect(r.min.x + 2.0, r.min.y, 3.0, r.height());
                ui.painter().fill(bar, Corners::Capsule, ink);
            },
        ),
        Block::Code(text) => {
            show_code(ui, text);
            None
        }
        Block::Table(rows) => show_table(ui, rows),
        Block::Rule => {
            let r = ui.allocate(vec2(ui.available_width(), 9.0));
            let ink = ui.surface.separator();
            let line = rect(r.min.x, r.center().y - 0.5, r.width(), 1.0);
            ui.painter().fill(line, Corners::Sharp, ink);
            None
        }
    }
}

/// Shows something further to the right, and what belongs beside it.
fn moved_in<R>(
    ui: &mut Ui,
    left: f32,
    f: impl FnOnce(&mut Ui) -> R,
    beside: impl FnOnce(&mut Ui, Rect),
) -> R {
    let start = ui.cursor();
    let width = (ui.available_width() - left).max(40.0);
    let area = rect(start.x + left, start.y, width, ui.available_height());
    let id = ui.name("inside");
    let placed = ui.at(id, area, f);
    let size = vec2(left + placed.rect.width(), placed.rect.height());
    beside(ui, Rect::from_min_size(start, size));
    ui.allocate(size);
    placed.inner
}

fn show_bullet(ui: &mut Ui, bullet: &Bullet, place: Rect) {
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let center = vec2(place.min.x + 10.0, place.center().y);
    match bullet {
        Bullet::Dot => {
            let dot = Rect::from_center_size(center, vec2(5.0, 5.0));
            ui.painter().fill(dot, Corners::Capsule, s.secondary());
        }
        Bullet::Number(n) => {
            let text = ui.layout_text(n, &ui.ctx.theme.body(), None);
            let at = vec2(place.max.x - 5.0 - text.size.x, place.min.y);
            ui.painter().text(at, &text, s.secondary());
        }
        Bullet::Task(done) => {
            let mark = Rect::from_center_size(center, vec2(14.0, 14.0));
            let mut painter = ui.painter();
            if *done {
                painter.fill(mark, 4.0, accent);
                painter.icon(center, 11.0, Icon::Check, accent.contrasting());
            } else {
                painter.stroke(mark, 4.0, 1.2, s.tertiary());
            }
            let id = ui.name("task");
            let words = ui.ctx.theme.words;
            let name = if *done { words.done } else { words.not_done };
            ui.describe(|| AccessNode::new(id, Role::Label, mark, name));
        }
    }
}

/// Code does not wrap. It scrolls to the side instead.
fn show_code(ui: &mut Ui, text: &str) {
    const PAD: f32 = 12.0;
    let style = TextStyle::new((0.92 * ui.ctx.theme.body_size).round()).monospace();
    let layout = ui.layout_text(text, &style, None);
    let place = ui.allocate(vec2(ui.available_width(), layout.size.y + 2.0 * PAD));
    let fill = ui.surface.fill();
    let corners = ui.ctx.theme.corners(10.0, place.size());
    ui.painter().fill(place, corners, fill);
    let id = ui.name("code");
    ui.at(id, place.expand2(vec2(-PAD, 0.0)), |ui| {
        Scroll::horizontal().height(place.height()).show(ui, |ui| {
            let r = ui.allocate(vec2(layout.size.x, place.height()));
            let ink = ui.surface.text();
            ui.painter().text(r.min + vec2(0.0, PAD), &layout, ink);
            ui.readable(r.min + vec2(0.0, PAD), &layout);
        });
    });
    ui.describe(|| AccessNode::new(id.with("text"), Role::Label, place, text));
}

fn show_table(ui: &mut Ui, rows: &[Vec<RichText>]) -> Option<String> {
    let columns = rows.iter().map(Vec::len).max().filter(|n| *n > 0)?;
    let (start, width) = (ui.cursor(), ui.available_width());
    let each = width / columns as f32;
    let style = TextStyle::new(ui.ctx.theme.body_size);
    let (mut y, mut clicked) = (start.y, None);
    let (whole, first) = (ui.name("whole"), ui.ctx.described());
    for (i, row) in rows.iter().enumerate() {
        let style = if i == 0 { style.weight(Weight::Semibold) } else { style };
        let mut height = 0.0f32;
        for (n, cell) in row.iter().enumerate() {
            let x = start.x + each * n as f32;
            let area = rect(x, y + 6.0, (each - 12.0).max(20.0), ui.available_height());
            let show = |ui: &mut Ui| cell.show_in(ui, Role::Label, Some(style)).1;
            let id = ui.name(("cell", i, n));
            let since = ui.ctx.described();
            let placed = ui.at(id, area, show);
            ui.ctx.describe_parts(since, id.with("cell"));
            ui.describe(|| {
                let role = if i == 0 { Role::ColumnHeader } else { Role::Cell };
                let node = AccessNode::new(id.with("cell"), role, placed.rect, "");
                let node = node.parent(whole.with(i));
                if i == 0 { node.cell(None, n) } else { node.cell(i - 1, n) }
            });
            height = height.max(placed.rect.height());
            clicked = clicked.or(placed.inner);
        }
        ui.describe(|| {
            let place = rect(start.x, y, width, height + 12.0);
            let node = AccessNode::new(whole.with(i), Role::Row, place, "").parent(whole);
            if i == 0 { node } else { node.cell(i - 1, None) }
        });
        y += height + 12.0;
        let ink = ui.surface.separator();
        ui.painter().fill(rect(start.x, y - 1.0, width, 1.0), Corners::Sharp, ink);
    }
    ui.ctx.describe_parts(first, whole);
    let place = ui.allocate(vec2(width, y - start.y));
    ui.describe(|| {
        let node = AccessNode::new(whole, Role::Table, place, "");
        node.size(rows.len().saturating_sub(1), columns)
    });
    clicked
}
