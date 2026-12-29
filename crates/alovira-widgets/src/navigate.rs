//! Ways through pages and steps, and lines of widgets that wrap.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::field::TextField;
use crate::popup::{MenuButton, MenuItem};
use crate::status::Chip;
use crate::util::{Text, changed, fade, medium, offer_hand, one_line, semibold};
use crate::widgets::ResponseExt;

/// The largest width that makes all of these fit into `room`, when wider ones are cut off there.
fn common_limit(widths: &[f32], room: f32) -> f32 {
    let mut widths = widths.to_vec();
    widths.sort_by(f32::total_cmp);
    let mut left = room;
    for (i, w) in widths.iter().enumerate() {
        let share = left / (widths.len() - i) as f32;
        if *w > share {
            return share;
        }
        left -= w;
    }
    f32::INFINITY
}

/// Space of the arrow between two names.
const ARROW: f32 = 20.0;

/// Fits names of some `widths` into the `room`. Returns how many of them after the first one move
/// into a menu that is as wide as `menu`, the width of all, and the most that a name may have.
fn fit_trail(widths: &[f32], menu: f32, room: f32) -> (usize, f32, f32) {
    let last = widths.len() - 1;
    let whole: f32 = widths.iter().sum::<f32>() + ARROW * last as f32;
    let (mut hidden, mut wide) = (0, whole);
    if whole > room {
        wide += menu + ARROW;
        while hidden + 1 < last && wide > room {
            hidden += 1;
            wide -= widths[hidden] + ARROW;
        }
        if hidden == 0 {
            wide = whole;
        }
    }
    // Then the long ones end in dots, and the short ones stay whole.
    let shown = |i: &usize| !(1..=hidden).contains(i);
    let left: Vec<f32> = (0..=last).filter(shown).map(|i| widths[i]).collect();
    let limit = common_limit(&left, room - (wide - left.iter().sum::<f32>())).max(12.0);
    (hidden, wide, limit)
}

/// Shows the menu with the first `hidden` names after the very first. Returns one that was chosen.
fn hidden_names<S: AsRef<str>>(ui: &mut Ui, names: &[S], hidden: usize) -> Option<usize> {
    let menu = |ui: &mut Ui| {
        let mut chosen = None;
        for (i, name) in names.iter().enumerate().skip(1).take(hidden) {
            if ui.add(MenuItem::new(name.as_ref())).clicked {
                chosen = Some(i);
            }
        }
        chosen
    };
    MenuButton::icon_only(Icon::More).menu_width(200.0).show(ui, menu).flatten()
}

/// Shows the way to a page. Returns the index of a name that was clicked. The last one is the page
/// itself. Names in the middle go into a menu where there is little room.
pub(crate) fn breadcrumbs<S: AsRef<str>>(ui: &mut Ui, names: &[S]) -> Option<usize> {
    let last = names.len().checked_sub(1)?;
    let id = ui.name(("breadcrumbs", names[0].as_ref()));
    let style = medium(ui.ctx.theme.body_size);
    let widths: Vec<f32> =
        names.iter().map(|n| ui.layout_text(n.as_ref(), &style, None).size.x).collect();
    let height = ui.ctx.theme.control_height;
    let room = ui.available_width();
    let (hidden, wide, limit) = fit_trail(&widths, height, room);
    let line = ui.allocate(vec2(wide.min(room), height));
    let (s, accent, y) = (ui.surface, ui.ctx.theme.accent, line.center().y);
    let mut x = line.min.x;
    let mut clicked = None;
    for (i, name) in names.iter().enumerate() {
        if (2..=hidden).contains(&i) {
            continue;
        }
        if i > 0 {
            ui.painter().icon(vec2(x + ARROW * 0.5, y), 13.0, Icon::ChevronRight, s.tertiary());
            x += ARROW;
        }
        if i == 1 && hidden > 0 {
            let place = rect(x, line.min.y, height, height);
            let chosen = ui.at(id.with("more"), place, |ui| hidden_names(ui, names, hidden)).inner;
            clicked = clicked.or(chosen);
            x += height;
            continue;
        }
        let name = name.as_ref();
        let text = one_line(ui, name, &style, limit);
        let place = rect(x, y - 0.5 * text.size.y, text.size.x, text.size.y);
        let own = id.with(i);
        if i == last {
            ui.painter().text(place.min, &text, s.text());
            ui.describe(|| AccessNode::new(own, Role::Label, place, name));
        } else {
            let r = ui.interact(own, place.expand2(vec2(4.0, 5.0)), Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            if r.clicked {
                clicked = Some(i);
            }
            let hover = fade(ui.ctx, own, r.hovered);
            let ink = s.secondary().lerp(accent, hover);
            ui.painter().text(place.min, &text, ink);
            ui.focus_ring(own, place, 4.0);
            ui.describe(|| AccessNode::new(own, Role::Link, place, name));
        }
        x += text.size.x;
    }
    clicked
}

/// Pages next to `page` that get a number. `None` stands for some that are left out. The number of
/// entries only depends on `most`, so the buttons stay in place.
fn numbers(page: usize, count: usize, most: usize) -> Vec<Option<usize>> {
    let most = most.max(5);
    if count <= most {
        return (0..count).map(Some).collect();
    }
    // The first and the last page always have their places, and so have the gaps.
    let around = most - 4;
    let from = page.saturating_sub(around / 2);
    if from < 3 {
        let near = (0..most - 2).map(Some);
        return near.chain([None, Some(count - 1)]).collect();
    }
    if from + around + 3 > count {
        let near = (count - (most - 2)..count).map(Some);
        return [Some(0), None].into_iter().chain(near).collect();
    }
    let near = (from..from + around).map(Some);
    [Some(0), None].into_iter().chain(near).chain([None, Some(count - 1)]).collect()
}

/// Shows buttons for pages. `page` starts at 0.
pub(crate) fn pagination(ui: &mut Ui, page: &mut usize, count: usize) -> Response {
    const CELL: f32 = 34.0;
    let id = ui.name(("pages", count));
    let before = *page;
    let count = count.max(1);
    let now = before.min(count - 1);
    // Numbers of four digits need more room.
    let digits = ui.layout_text(&count.to_string(), &semibold(13.5), None).size.x;
    let cell = CELL.max(digits + 14.0);
    let fits = (ui.available_width() / cell) as usize;
    let most = fits.saturating_sub(2).clamp(1, 9);
    // Too narrow for numbers: only the arrows, and the page between them.
    let shown = if most < 5 { vec![Some(now)] } else { numbers(now, count, most) };
    let line = ui.allocate(vec2(cell * (shown.len() + 2) as f32, CELL));
    let mut to = now;
    let mut button = |ui: &mut Ui, at: usize, target: Option<usize>, name: &str, on: bool| {
        let place = rect(line.min.x + cell * at as f32, line.min.y, cell, CELL);
        let r = ui.interact(id.with(at), place, Sense::Click);
        if target.is_some() {
            ui.focusable(&r);
        }
        if r.hovered && target.is_some() {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        if let Some(t) = target.filter(|_| r.clicked) {
            to = t;
        }
        let hover = fade(ui.ctx, r.id, r.hovered && target.is_some() && !on);
        let disc = place.shrink(1.5);
        let fill = ui.surface.fill().fade(hover);
        let fill = if on { ui.ctx.theme.accent } else { fill };
        ui.painter().fill(disc, Corners::Capsule, fill);
        ui.focus_ring(r.id, disc.shrink(2.0), Corners::Capsule);
        ui.describe(|| {
            let node = AccessNode::new(r.id, Role::Button, place, name).selected(on);
            node.disabled(target.is_none())
        });
        disc.center()
    };
    let back = now.checked_sub(1);
    let next = Some(now + 1).filter(|n| *n < count);
    let words = ui.ctx.theme.words;
    let ends = [(0, back, words.previous_page, Icon::ChevronLeft)];
    let ends =
        ends.into_iter().chain([(shown.len() + 1, next, words.next_page, Icon::ChevronRight)]);
    for (at, target, name, icon) in ends {
        let center = button(ui, at, target, name, false);
        let ink = if target.is_some() { ui.surface.text() } else { ui.surface.tertiary() };
        ui.painter().icon(center, 15.0, icon, ink);
    }
    for (i, n) in shown.iter().enumerate() {
        let place = rect(line.min.x + cell * (i + 1) as f32, line.min.y, cell, CELL);
        let Some(n) = *n else {
            let ink = ui.surface.secondary();
            ui.painter().icon(place.center(), 14.0, Icon::More, ink);
            continue;
        };
        let (label, on) = ((n + 1).to_string(), n == now);
        let center = button(ui, i + 1, Some(n), &label, on);
        let accent = ui.ctx.theme.accent;
        let ink = if on { accent.contrasting() } else { ui.surface.text() };
        let text = ui.layout_text(&label, &semibold(13.5), None);
        ui.painter().text(center - text.size * 0.5, &text, ink);
    }
    *page = to;
    changed(Response::idle(id, line), to != before)
}

/// Shows how far one got through some steps. `current` is the one that goes on, and all are done
/// when it is past the last one.
pub(crate) fn steps<S: AsRef<str>>(ui: &mut Ui, labels: &[S], current: usize) -> Response {
    const DISC: f32 = 26.0;
    let id = ui.name(("steps", labels.len()));
    let width = ui.available_width();
    let each = width / labels.len().max(1) as f32;
    let style = medium(12.5);
    let texts: Vec<_> = labels
        .iter()
        .map(|l| ui.layout_text(l.as_ref(), &style.max_lines(2), Some((each - 8.0).max(16.0))))
        .collect();
    let tallest = texts.iter().fold(0.0f32, |h, t| h.max(t.size.y));
    let r = ui.allocate_response(id, vec2(width, DISC + 6.0 + tallest), Sense::Hover);
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let words = ui.ctx.theme.words;
    let y = r.rect.min.y + 0.5 * DISC;
    let middle = |i: usize| r.rect.min.x + each * (i as f32 + 0.5);
    for (i, text) in texts.iter().enumerate() {
        let done = fade(ui.ctx, id.with((i, "done")), i < current);
        let on = fade(ui.ctx, id.with((i, "on")), i <= current);
        let x = middle(i);
        let number = ui.layout_text(&(i + 1).to_string(), &semibold(13.0), None);
        let disc = Rect::from_center_size(vec2(x, y), Vec2::splat(DISC));
        let mut painter = ui.painter();
        if i + 1 < labels.len() {
            let from = x + 0.5 * DISC + 6.0;
            let long = (middle(i + 1) - 0.5 * DISC - 6.0 - from).max(0.0);
            painter.fill(rect(from, y - 1.0, long, 2.0), Corners::Capsule, s.strong_fill());
            painter.fill(rect(from, y - 1.0, long * done, 2.0), Corners::Capsule, accent);
        }
        painter.fill(disc, Corners::Capsule, s.strong_fill().lerp(accent, on));
        let ink = s.secondary().lerp(accent.contrasting(), on);
        painter.text_centered(disc, &number, ink.fade(1.0 - done), 1.0);
        painter.icon(disc.center(), 15.0, Icon::Check, ink.fade(done));
        let ink = if i == current { s.text() } else { s.secondary() };
        let at = vec2(x - 0.5 * text.size.x, r.rect.min.y + DISC + 6.0);
        painter.text(at, text, ink);
        ui.describe(|| {
            let place = rect(x - 0.5 * each, r.rect.min.y, each, r.rect.height());
            let node = AccessNode::new(id.with(i), Role::ListItem, place, labels[i].as_ref());
            let node = node.selected(i == current);
            if i < current { node.value(words.done) } else { node }
        });
    }
    r
}

/// Places widgets side by side and goes on in the next line where there is no more room.
pub(crate) fn flow(ui: &mut Ui, count: usize, mut f: impl FnMut(&mut Ui, usize)) -> Rect {
    let id = ui.name("flow");
    let (start, room, gap) = (ui.cursor(), ui.available_width(), ui.spacing);
    // Sizes are known from the last frame, or from the last pass of this one.
    let old: Vec<Vec2> = ui.ctx.get(id);
    let mut new = Vec::with_capacity(count);
    let (mut at, mut height, mut used) = (Vec2::ZERO, 0.0f32, 0.0f32);
    for i in 0..count {
        let size = old.get(i).copied().unwrap_or(Vec2::ZERO);
        if at.x > 0.0 && at.x + size.x > room + 0.5 {
            at = vec2(0.0, at.y + height + gap);
            height = 0.0;
        }
        // All of the room, wherever it is now, or it would shrink instead of going to the next line.
        let area = Rect::from_min_size(start + at, vec2(room, ui.available_height()));
        let placed = ui.at(id.with(i), area, |ui| ui.row(|ui| f(ui, i)));
        let size = placed.inner.rect.size();
        new.push(size);
        height = height.max(size.y);
        used = used.max(at.x + size.x);
        at.x += size.x + gap;
    }
    let same = |(a, b): (&Vec2, &Vec2)| (*a - *b).abs().x < 0.25 && (*a - *b).abs().y < 0.25;
    if old.len() != new.len() || !old.iter().zip(&new).all(same) {
        ui.ctx.set(id, new);
        ui.ctx.request_relayout();
    }
    ui.allocate(vec2(used, at.y + height))
}

/// A field for several short texts. Enter or a comma ends one, and Backspace in the empty field
/// removes the last one.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::TagField;
///
/// fn tags(ui: &mut Ui, tags: &mut Vec<String>) {
///     ui.add(TagField::new("Add a tag", tags));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct TagField<'a> {
    hint: Text<'a>,
    tags: &'a mut Vec<String>,
    most: usize,
    width: Option<f32>,
}

#[derive(Clone, Default)]
struct Draft {
    text: String,
    field: Option<Id>,
}

impl<'a> TagField<'a> {
    /// A field with a hint that shows while nothing is typed.
    pub fn new(hint: impl Into<Text<'a>>, tags: &'a mut Vec<String>) -> Self {
        Self { hint: hint.into(), tags, most: usize::MAX, width: None }
    }

    /// Takes no more tags than this. The field goes away while there are as many.
    pub fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Width in points. Otherwise it fills the space.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Adds a text, unless it is empty or there already.
    fn push(&mut self, text: &str) {
        let text = text.trim();
        let free = self.tags.len() < self.most;
        if free && !text.is_empty() && !self.tags.iter().any(|t| t == text) {
            self.tags.push(text.into());
        }
    }
}

impl Widget for TagField<'_> {
    /// The response is the one of the field, and `changed` tells that the tags changed.
    fn show(mut self, ui: &mut Ui) -> Response {
        const LEAST: f32 = 150.0;
        let id = ui.name(("tags", &*self.hint));
        let mut draft: Draft = ui.ctx.take(id).unwrap_or_default();
        let before = self.tags.len();
        let writes = draft.field.is_some() && ui.ctx.focus() == draft.field;
        let mut removed = None;
        // Control+H is the Cocoa backspace, and takes back the last tag when nothing is typed.
        if writes && draft.text.is_empty() && ui.ctx.input.composition.is_empty() {
            let cocoa = cfg!(target_os = "macos")
                && ui.ctx.input.modifiers.ctrl
                && !ui.ctx.input.modifiers.command;
            let back = ui.ctx.input.take_key(Key::Backspace);
            let cocoa_back = cocoa && ui.ctx.input.take_key(Key::Char('h'));
            if back || cocoa_back {
                removed = before.checked_sub(1);
            }
        }

        let room = self.width.unwrap_or(ui.available_width());
        let (start, gap) = (ui.cursor(), 6.0);
        let line = ui.ctx.theme.control_height;
        let mut at = Vec2::ZERO;
        for (i, tag) in self.tags.iter().enumerate() {
            let chip = Chip::new(tag.as_str()).removable();
            let size = chip.size(ui).min(vec2(room, line));
            if at.x > 0.0 && at.x + size.x > room {
                at = vec2(0.0, at.y + line + gap);
            }
            let y = 0.5 * (line - size.y);
            let place = Rect::from_min_size(start + at + vec2(0.0, y), size);
            if ui.at(id.with(tag), place, |ui| ui.add(chip)).inner.changed {
                removed = Some(i);
            }
            at.x += size.x + gap;
        }
        if at.x > 0.0 && at.x + LEAST > room {
            at = vec2(0.0, at.y + line + gap);
        }
        let place = Rect::from_min_size(start + at, vec2(room - at.x, line));
        let mut r = if before < self.most {
            let field = TextField::new(&*self.hint, &mut draft.text);
            let field = field.width(place.width().min(260.0));
            ui.at(id.with("field"), place, |ui| ui.add(field)).inner
        } else {
            draft.text.clear();
            Response::idle(id, place)
        };
        ui.allocate(vec2(room, at.y + line));
        draft.field = Some(r.id);

        if let Some(i) = removed {
            self.tags.remove(i);
        }
        let mut added = false;
        if r.submitted(ui) {
            added = true;
            self.push(&std::mem::take(&mut draft.text));
        } else if draft.text.contains(',') {
            added = true;
            // What follows the last comma is still being typed.
            let text = std::mem::take(&mut draft.text);
            let mut parts = text.rsplitn(2, ',');
            draft.text = parts.next().unwrap_or_default().trim_start().into();
            parts.next().unwrap_or_default().split(',').for_each(|t| self.push(t));
        }
        r.changed = self.tags.len() != before || removed.is_some();
        if added || r.changed {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, draft);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_too_wide_is_cut_off() {
        assert_eq!(common_limit(&[10.0, 20.0], 30.0), f32::INFINITY);
        assert_eq!(common_limit(&[50.0, 10.0, 60.0], 70.0), 30.0);
        assert_eq!(common_limit(&[50.0, 40.0], 20.0), 10.0);
        assert_eq!(common_limit(&[], 20.0), f32::INFINITY);
    }

    #[test]
    fn pages_that_are_left_out_never_hide_a_single_one() {
        for (count, most) in [(1, 7), (7, 7), (8, 7), (9, 5), (40, 9), (1000, 7)] {
            for page in 0..count {
                let shown = numbers(page, count, most);
                assert_eq!(shown.len(), count.min(most), "{page} of {count}");
                assert!(shown.contains(&Some(page)), "{page} of {count}: {shown:?}");
                assert_eq!((shown[0], shown[shown.len() - 1]), (Some(0), Some(count - 1)));
                for w in shown.windows(3) {
                    if let [Some(a), None, Some(b)] = w {
                        assert!(b - a > 2, "{page} of {count}: {shown:?}");
                    }
                }
                let numbers: Vec<_> = shown.iter().flatten().collect();
                assert!(numbers.is_sorted_by(|a, b| a < b), "{shown:?}");
            }
        }
    }
}
