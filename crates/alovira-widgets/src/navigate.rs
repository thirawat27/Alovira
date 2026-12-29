//! Ways through pages and steps, and lines of widgets that wrap.

mod frame;
mod pagination;
mod tags;

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Rect, Response, Sense, TextLayout, Ui, Vec2, rect, vec2};

pub use self::frame::{NavFrame, NavStyle};
pub(crate) use self::pagination::pagination;
pub use self::tags::TagField;
use crate::popup::{MenuButton, MenuItem};
use crate::util::{fade, medium, offer_hand, one_line, semibold};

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

/// Shows a name that leads back. Returns whether it was clicked.
fn trail_link(ui: &mut Ui, id: Id, place: Rect, name: &str, text: &Arc<TextLayout>) -> bool {
    let r = ui.interact(id, place.expand2(vec2(4.0, 5.0)), Sense::Click);
    ui.focusable(&r);
    offer_hand(ui, &r);
    let hover = fade(ui.ctx, id, r.hovered);
    let ink = ui.surface.secondary().lerp(ui.ctx.theme.accent, hover);
    ui.painter().text(place.min, text, ink);
    ui.focus_ring(id, place, 4.0);
    ui.describe(|| AccessNode::new(id, Role::Link, place, name));
    r.clicked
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
    let (s, y) = (ui.surface, line.center().y);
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
        } else if trail_link(ui, own, place, name, &text) {
            clicked = Some(i);
        }
        x += text.size.x;
    }
    clicked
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
        // All of the room, wherever it is now, or it would shrink instead of going to the next
        // line.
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
}
