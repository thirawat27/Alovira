//! A field that finds every command of a program.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{Cursor, Icon, Id, Sense, Ui, Vec2, vec2};

use crate::dialog::modal;
use crate::field::TextField;
use crate::scroll::Scroll;
use crate::util::{Text, medium};

/// One command in a [`CommandPalette`].
#[derive(Clone, Debug)]
#[must_use = "a command does nothing by itself"]
pub struct PaletteItem<'a> {
    label: Text<'a>,
    keywords: Text<'a>,
    shortcut: Text<'a>,
    icon: Option<Icon>,
}

impl<'a> PaletteItem<'a> {
    /// A command with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self { label: label.into(), keywords: "".into(), shortcut: "".into(), icon: None }
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows a shortcut. The program has to react to the keys itself.
    pub fn shortcut(mut self, keys: impl Into<Text<'a>>) -> Self {
        self.shortcut = keys.into();
        self
    }

    /// More words that find it, such as its name in another language. They are not shown.
    pub fn keywords(mut self, words: impl Into<Text<'a>>) -> Self {
        self.keywords = words.into();
        self
    }

    /// How well it fits, where less is better.
    fn rank(&self, words: &[String]) -> Option<usize> {
        let label = self.label.to_lowercase();
        let more = self.keywords.to_lowercase();
        words.iter().map(|w| rank(w, &label, &more)).sum()
    }
}

pub(crate) fn rank(word: &str, label: &str, more: &str) -> Option<usize> {
    if label.starts_with(word) {
        return Some(0);
    }
    if label.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word)) {
        return Some(1);
    }
    if label.contains(word) {
        return Some(2);
    }
    if more.contains(word) {
        return Some(3);
    }
    // The letters in their order, with others between them.
    let mut letters = label.chars();
    word.chars().all(|c| letters.any(|l| l == c)).then_some(4)
}

/// Places of the items that fit, the best ones first.
fn find(items: &[PaletteItem], query: &str) -> Vec<usize> {
    let query = query.to_lowercase();
    let words: Vec<String> = query.split_whitespace().map(str::to_owned).collect();
    let mut found: Vec<(usize, usize)> =
        items.iter().enumerate().filter_map(|(i, item)| Some((item.rank(&words)?, i))).collect();
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

/// A panel with a search field that finds and runs commands from the keyboard.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::{CommandPalette, PaletteItem};
///
/// fn commands(ui: &mut Ui, open: &mut bool) {
///     if ui.ctx.input.take_shortcut('k') {
///         *open = !*open;
///     }
///     let items = [
///         PaletteItem::new("New file").icon(Icon::Document).shortcut("Ctrl N"),
///         PaletteItem::new("Dark mode").keywords("night theme"),
///     ];
///     match CommandPalette::new("Search commands").show(ui, open, &items) {
///         Some(0) => { /* make a file */ }
///         Some(1) => { /* switch */ }
///         _ => {}
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a command palette only appears with `show`"]
pub struct CommandPalette<'a> {
    hint: Text<'a>,
    empty: Option<Text<'a>>,
    width: f32,
}

#[derive(Clone, Default)]
struct State {
    query: String,
    selected: usize,
    seen: u64,
    /// What had the keyboard before.
    before: Option<Id>,
}

impl<'a> CommandPalette<'a> {
    const ROW: f32 = 40.0;
    const SPACING: f32 = 2.0;

    /// A palette whose field shows a hint. The hint is also its identity.
    pub fn new(hint: impl Into<Text<'a>>) -> Self {
        Self { hint: hint.into(), empty: None, width: 540.0 }
    }

    /// What it says when nothing fits.
    pub fn empty(mut self, text: impl Into<Text<'a>>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Width in points. It gets narrower in a small window.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Shows it while `open` is true. Returns the place of the item that was chosen, and
    /// closes then.
    pub fn show(self, ui: &mut Ui, open: &mut bool, items: &[PaletteItem]) -> Option<usize> {
        let id = Id::new(("command palette", &*self.hint));
        let screen = ui.ctx.screen();
        let width = self.width.min(screen.width() - 32.0);
        let usable = *open;
        let mut escaped = false;
        let chosen = modal(ui, id, open, width, |ui| {
            let frame = ui.ctx.frame();
            let mut s: State = ui.ctx.take(id).unwrap_or_default();
            // One that closes is on its way out, and starts anew when it opens again.
            let fresh = usable && s.seen + 1 < frame;
            if fresh {
                s = State { before: ui.ctx.focus(), ..State::default() };
            }
            if usable {
                s.seen = frame;
            }

            let mut found = find(items, &s.query);
            let keys = if usable { Keys::take(ui) } else { Keys::default() };
            escaped = keys.escape;
            let width = ui.available_width();
            let field = ui.add(TextField::new(&*self.hint, &mut s.query).search().width(width));
            if fresh {
                ui.ctx.set_focus(Some(field.id));
            }
            let scroll = Scroll::vertical().id("items");
            if field.changed {
                found = find(items, &s.query);
                s.selected = 0;
            }
            if fresh || field.changed {
                scroll.scroll_to(ui, Vec2::ZERO);
            }
            let n = found.len();
            s.selected = s.selected.min(n.saturating_sub(1));
            let height = (screen.height() - 190.0)
                .clamp(Self::ROW, 8.0 * (Self::ROW + Self::SPACING) - Self::SPACING);
            if keys.steps != 0 && n > 0 {
                s.selected = (s.selected as i64 + keys.steps).rem_euclid(n as i64) as usize;
                scroll_to_row(ui, &scroll, (s.selected, Self::ROW, Self::SPACING), height);
            }
            let entered = (keys.enter && n > 0).then(|| found[s.selected]);
            // The height stays, so the panel does not jump while the user types.
            let scroll = scroll.height(height);
            let chosen = if n == 0 {
                let empty = self.empty.as_deref().unwrap_or(ui.ctx.theme.words.nothing_found);
                say_empty(ui, vec2(width, height), empty);
                None
            } else {
                show_found(ui, id, scroll, items, &found, &mut s.selected)
            };
            let chosen = chosen.or(entered);
            if chosen.is_some() || escaped {
                ui.ctx.set_focus(s.before);
            }
            ui.ctx.set(id, s);
            chosen.filter(|_| usable)
        });
        let chosen = chosen.flatten();
        if chosen.is_some() || escaped {
            *open = false;
            ui.ctx.request_repaint();
        }
        chosen
    }
}

/// What the keys ask of a list. They are taken before the field above it sees them.
#[derive(Default)]
pub(crate) struct Keys {
    /// How far the selection moves down.
    pub(crate) steps: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

impl Keys {
    pub(crate) fn take(ui: &mut Ui) -> Self {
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

/// Scrolls just enough to show a row, which has an index, a height and a gap to the next one.
/// `height` is that of the area.
pub(crate) fn scroll_to_row(
    ui: &mut Ui,
    scroll: &Scroll,
    (index, row, gap): (usize, f32, f32),
    height: f32,
) {
    let top = index as f32 * (row + gap);
    let at = scroll.offset(ui).y;
    let to = at.min(top).max(top + row - height);
    if to != at {
        scroll.scroll_to(ui, vec2(0.0, to));
    }
}

/// Says that nothing was found, in place of the rows.
pub(crate) fn say_empty(ui: &mut Ui, size: Vec2, text: &str) {
    let place = ui.allocate(size);
    let style = medium(ui.ctx.theme.body_size).max_lines(1);
    let layout = ui.layout_text(text, &style, Some(place.width()));
    let ink = ui.surface.secondary();
    ui.painter().text_centered(place, &layout, ink, 1.0);
}

/// Shows the items that were found. Returns the place of the one that was clicked.
fn show_found(
    ui: &mut Ui,
    id: Id,
    scroll: Scroll,
    items: &[PaletteItem],
    found: &[usize],
    selected: &mut usize,
) -> Option<usize> {
    let mut chosen = None;
    let moved = ui.ctx.input.pointer_delta != Vec2::ZERO;
    let spacing = std::mem::replace(&mut ui.spacing, CommandPalette::SPACING);
    scroll.show_rows(ui, CommandPalette::ROW, found.len(), |ui, rows| {
        for i in rows {
            let r = row(ui, id.with(found[i]), &items[found[i]], i == *selected);
            if r.hovered && moved && i != *selected {
                *selected = i;
                ui.ctx.request_repaint();
            }
            if r.clicked {
                chosen = Some(found[i]);
            }
        }
    });
    ui.spacing = spacing;
    chosen
}

fn row(ui: &mut Ui, id: Id, item: &PaletteItem, selected: bool) -> alovira_core::Response {
    let size = vec2(ui.available_width(), CommandPalette::ROW);
    let r = ui.allocate_response(id, size, Sense::Click);
    if r.hovered {
        ui.ctx.set_cursor(Cursor::Hand);
    }
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let keys = ui.layout_text(&item.shortcut, &ui.ctx.theme.caption(), None);
    let (y, mut x) = (r.rect.center().y, r.rect.min.x + 14.0);
    let end = r.rect.max.x - 14.0 - keys.size.x;
    if selected {
        let corners = ui.ctx.theme.corners(14.0, r.rect.size());
        ui.painter().fill(r.rect, corners, s.fill().fade(1.4));
        let mark =
            alovira_core::Rect::from_center_size(vec2(r.rect.min.x + 3.0, y), vec2(3.0, 18.0));
        ui.painter().fill(mark, alovira_core::Corners::Capsule, accent);
    }
    if let Some(icon) = item.icon {
        ui.painter().icon(vec2(x + 9.0, y), 18.0, icon, s.text());
        x += 30.0;
    }
    let style = medium(ui.ctx.theme.body_size).max_lines(1);
    let label = ui.layout_text(&item.label, &style, Some((end - x - 12.0).max(10.0)));
    let mut painter = ui.painter();
    painter.text(vec2(x, y - label.size.y * 0.5), &label, s.text());
    painter.text(vec2(end, y - keys.size.y * 0.5), &keys, s.secondary());
    ui.describe(|| AccessNode::new(id, Role::MenuItem, r.rect, &*item.label).selected(selected));
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_fit_comes_first() {
        let items = [
            PaletteItem::new("Open folder"),
            PaletteItem::new("Reopen"),
            PaletteItem::new("Save and open"),
            PaletteItem::new("Dark mode").keywords("night โหมดมืด"),
            PaletteItem::new("บันทึกไฟล์"),
        ];
        assert_eq!(find(&items, "open"), [0, 2, 1]);
        assert_eq!(find(&items, "  "), [0, 1, 2, 3, 4], "everything keeps its order");
        assert_eq!(find(&items, "opfd"), [0], "letters with others between them");
        assert_eq!(find(&items, "OPEN save"), [2]);
        assert_eq!(find(&items, "มืด"), [3]);
        assert_eq!(find(&items, "ไฟล์"), [4]);
        assert!(find(&items, "xyz").is_empty());
    }
}
