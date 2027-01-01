//! Menus that open from the item of another menu.

use alovira_core::input::Key;
use alovira_core::{Id, Rect, Response, Ui, Vec2, vec2};

use super::{GAP, MenuItem, Outer, Shown, Side, popup_at, shown_key};
use crate::util::keep_inside;

/// How far a menu lies over the one that it opens from.
const OVERLAP: f32 = 4.0;

/// Seconds that the pointer stays on an item until its menu opens.
const OPENS: f64 = 0.12;

/// Seconds that the pointer may be on other items until it closes.
const CLOSES: f64 = 0.25;

/// What the pointer did last.
#[derive(Clone, Copy, Default)]
struct Watch {
    pointer: Option<Vec2>,
    /// Since when it is on the item, while the menu is closed.
    on: Option<f64>,
    /// Since when it is on another item, while the menu is open.
    off: Option<f64>,
    /// The first item gets the focus.
    first: bool,
}

/// Whether there is room on the right, or more than on the left.
fn goes_right(screen: Rect, anchor: Rect, width: f32) -> bool {
    let (right, left) = (screen.max.x - GAP - anchor.max.x, anchor.min.x - GAP - screen.min.x);
    right >= width - OVERLAP || right >= left
}

/// What the menu grows out of, which is the end of the item.
pub(super) fn source(screen: Rect, anchor: Rect, width: f32) -> Rect {
    let end = anchor.width().min(24.0);
    let x = if goes_right(screen, anchor, width) { anchor.max.x - end } else { anchor.min.x };
    Rect::from_min_size(vec2(x, anchor.min.y), vec2(end, anchor.height()))
}

/// Place of the menu once it is open. Its first item is on a line with the one it opens from.
pub(super) fn place(screen: Rect, anchor: Rect, size: Vec2) -> Rect {
    let size = size.min(screen.shrink(GAP).size()).max(Vec2::splat(4.0 * GAP));
    let x = if goes_right(screen, anchor, size.x) {
        anchor.max.x - OVERLAP
    } else {
        anchor.min.x + OVERLAP - size.x
    };
    let place = Rect::from_min_size(vec2(x, anchor.min.y - GAP), size);
    keep_inside(place, screen.shrink(GAP))
}

impl Watch {
    /// Looks at where the pointer goes. Returns whether the menu has to open or to close.
    fn follow(&mut self, ui: &mut Ui, r: &Response, open: bool, beside: Rect) -> Option<bool> {
        let (now, pointer) = (ui.ctx.time(), ui.ctx.input.pointer);
        let before = std::mem::replace(&mut self.pointer, pointer);
        // One that rests there does not count, for somebody who uses the keyboard.
        let moved = pointer.filter(|p| before.is_some_and(|b| b != *p));
        let over = pointer.is_some_and(|p| r.rect.contains(p) && ui.clip().contains(p));
        let here = over && !ui.ctx.is_covered();
        if !open {
            self.off = None;
            self.on = if here { self.on.or(moved.map(|_| now)) } else { None };
        } else if over || ui.ctx.is_covered() {
            (self.on, self.off) = (None, None);
        } else if let Some(p) = moved.filter(|p| ui.clip().contains(*p)) {
            // It may cross other items on its way to the menu.
            let away = |p: Vec2| (p.x - p.x.clamp(beside.min.x, beside.max.x)).abs();
            let goes_there = before.is_some_and(|b| away(p) < away(b));
            self.off = if goes_there { Some(now) } else { self.off.or(Some(now)) };
        }
        let over = |since: Option<f64>, wait| since.is_some_and(|t| now - t >= wait);
        if over(self.on, OPENS) || over(self.off, CLOSES) {
            (self.on, self.off) = (None, None);
            return Some(!open);
        }
        if self.on.is_some() || self.off.is_some() {
            ui.ctx.request_repaint();
        }
        None
    }
}

impl MenuItem<'_> {
    /// Shows an item that opens another menu next to this one, which the pointer, a click or the right arrow key
    /// do. Returns what that menu returned while it is open. Choosing something in it closes all of them.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{MenuItem, Widgets};
    ///
    /// fn file_menu(ui: &mut Ui) {
    ///     ui.menu("File", |ui| {
    ///         ui.item("Open");
    ///         MenuItem::new("Export").submenu(ui, |ui| {
    ///             ui.item("As a picture");
    ///             ui.item("As a table");
    ///         });
    ///     });
    /// }
    /// ```
    pub fn submenu<R>(mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        const WIDTH: f32 = 220.0;
        self.leads_on = true;
        let popup = |r: &Response| r.id.with("submenu");
        let r = self.place(ui, |ui, r| ui.ctx.is_open(popup(r)));
        let (id, key) = (popup(&r), r.id.with("watch"));
        let outer = ui.ctx.try_get::<Shown>(shown_key());
        // It goes with the menu that it belongs to.
        if outer.is_some_and(|m| !ui.ctx.is_open(m.id)) || !ui.is_enabled() {
            ui.ctx.set_open(id, false);
        }
        let mut watch = ui.ctx.try_get::<Watch>(key).unwrap_or_default();
        let open = ui.ctx.is_open(id);
        let beside = place(ui.ctx.safe_area(), r.rect, vec2(WIDTH, r.rect.height()));
        let wish = watch.follow(ui, &r, open, beside);
        if let Some(on) = wish.filter(|_| outer.is_none_or(|m| m.ready)) {
            ui.ctx.set_open(id, on);
        }
        let focused = ui.ctx.focus() == Some(r.id);
        // A key or a screen reader pressed it if no pointer did.
        let by_key = r.clicked && !ui.ctx.input.released;
        if by_key || (focused && ui.ctx.input.take_key(Key::Right)) {
            watch.first = true;
        }
        if r.clicked || watch.first {
            ui.ctx.set_open(id, true);
        }
        if let Some(m) = outer {
            ui.ctx.set(id.with("outer"), Outer(m.id));
        }

        let opener = r.id;
        let first = std::mem::take(&mut watch.first);
        ui.ctx.set(key, watch);
        popup_at(ui, id, r.rect, WIDTH, Side::Next, |ui| {
            let result = content(ui);
            if first {
                ui.ctx.move_focus(1);
            }
            if ui.ctx.has_focus_here() && ui.ctx.input.take_key(Key::Left) {
                close(ui, id, opener);
            }
            result
        })
    }
}

/// Goes back to the item that it opened from.
fn close(ui: &mut Ui, id: Id, opener: Id) {
    ui.ctx.set_open(id, false);
    ui.ctx.move_focus_to(opener);
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::rect;

    #[test]
    fn it_goes_where_there_is_room_and_stays_in_the_window() {
        let (screen, size) = (rect(0.0, 0.0, 800.0, 600.0), vec2(200.0, 300.0));
        let right = place(screen, rect(100.0, 100.0, 200.0, 36.0), size);
        assert_eq!(right, rect(296.0, 92.0, 200.0, 300.0));
        let left = place(screen, rect(550.0, 500.0, 200.0, 36.0), size);
        assert_eq!(left, rect(354.0, 292.0, 200.0, 300.0));
        let phone = rect(0.0, 0.0, 300.0, 600.0);
        let narrow = place(phone, rect(40.0, 100.0, 220.0, 36.0), size);
        assert!(phone.shrink(GAP).expand(0.1).contains_rect(narrow), "{narrow:?}");
        assert!(source(screen, rect(100.0, 100.0, 200.0, 36.0), 200.0).min.x > 250.0);
    }
}
