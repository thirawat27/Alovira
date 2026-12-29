//! The numbers of pages, to go to one of them.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, rect, vec2};

use crate::util::{changed, fade, semibold};

/// Pages next to `page` that get a number. `None` stands for some that are left out. The number of
/// entries only depends on `most`, so the buttons stay in place.
pub(super) fn numbers(page: usize, count: usize, most: usize) -> Vec<Option<usize>> {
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

/// Shows the place of a page or of an arrow, without what is on it. One that `leads` nowhere cannot be
/// clicked, and that of the page the user is `on` is filled. Returns whether it was clicked.
fn page_button(ui: &mut Ui, id: Id, place: Rect, name: &str, (leads, on): (bool, bool)) -> bool {
    let r = ui.interact(id, place, Sense::Click);
    if leads {
        ui.focusable(&r);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Hand);
        }
    }
    let hover = fade(ui.ctx, id, r.hovered && leads && !on);
    let disc = place.shrink(1.5);
    let fill = if on { ui.ctx.theme.accent } else { ui.surface.fill().fade(hover) };
    ui.painter().fill(disc, Corners::Capsule, fill);
    ui.focus_ring(id, disc.shrink(2.0), Corners::Capsule);
    ui.describe(|| AccessNode::new(id, Role::Button, place, name).selected(on).disabled(!leads));
    r.clicked && leads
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
        if page_button(ui, id.with(at), place, name, (target.is_some(), on)) {
            to = target.unwrap_or(to);
        }
        place.center()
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

#[cfg(test)]
mod tests {
    use super::*;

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
