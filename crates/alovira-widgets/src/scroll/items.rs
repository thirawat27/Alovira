//! Lists that only make the items that can be seen.

use std::hash::Hash;
use std::ops::Range;

use alovira_core::spring::Spring;
use alovira_core::{Id, Ui, rect, vec2};

use super::{Scroll, State};
use crate::heights::Heights;

/// The item to go to in the next frame.
#[derive(Clone, Copy)]
struct ToItem(usize);

impl State {
    /// Is at once at an item, in an area of this height.
    fn jump_to(&mut self, h: &mut Heights, item: usize, height: f32) {
        let most = (self.content.y - height).max(0.0);
        self.target.y = (h.top(item) as f32).min(most);
        self.shown.y = Spring::new(self.target.y);
        // It is what has to stay in its place while the ones around it are measured.
        (h.anchor, h.visible) = (item.min(h.len().saturating_sub(1)), 1);
    }
}

impl Scroll {
    /// Shows rows of equal height. Only the visible ones are asked for, so the list can have
    /// any length.
    pub fn show_rows<R>(
        self,
        ui: &mut Ui,
        row_height: f32,
        count: usize,
        rows: impl FnOnce(&mut Ui, Range<usize>) -> R,
    ) -> R {
        let stride = (row_height + ui.spacing).max(1.0);
        let total = (count as f32 * stride - ui.spacing).max(0.0);
        let inset = self.insets.top;
        // The size is known before the rows are shown, so `scroll_to` also reaches new ones.
        let id = ui.id().with(self.id);
        let mut s: State = ui.ctx.get(id);
        s.content.y = total + inset + self.insets.bottom;
        ui.ctx.set(id, s);
        self.show_view(ui, |ui, view, offset| {
            let first = (f64::from(offset.y - inset).max(0.0) / f64::from(stride)) as usize;
            let first = first.min(count);
            let seen = (view.height() / stride).ceil() as usize;
            let last = first.saturating_add(seen).saturating_add(2).min(count);
            let start = ui.cursor();
            // Far down in a long list, only the way from the edge of the area is a precise number.
            let hidden = f64::from(offset.y - inset) - first as f64 * f64::from(stride);
            ui.advance_to(vec2(start.x, view.min.y - hidden as f32), start);
            let result = rows(ui, first..last);
            ui.reserve(vec2(0.0, start.y - ui.area().min.y + total));
            (result, 0.0)
        })
    }

    /// Heights of all items as far as they are known. What is visible stays where it is when others
    /// changed above it.
    fn load_heights(
        &self,
        ui: &mut Ui,
        id: Id,
        guess: f32,
        count: usize,
        key: impl Fn(usize) -> Id,
    ) -> Heights {
        let mut h: Heights = ui.ctx.take(id).unwrap_or_default();
        let mut s: State = ui.ctx.get(id);
        s.steady = h.len() == count;
        let moved = h.update(count, (guess, ui.spacing), key) as f32;
        // At the very start new items come into view instead of pushing it away.
        if s.shown.y.value > 1.0 {
            s.shift(moved);
        } else {
            h.anchor = 0;
        }
        s.content.y = h.total() as f32 + self.insets.top + self.insets.bottom;
        if let Some(ToItem(i)) = ui.ctx.take(id) {
            let height = self.size.1.unwrap_or(ui.available_height());
            s.jump_to(&mut h, i, height);
        }
        ui.ctx.set(id, s);
        h
    }

    /// Shows items of any height, one below the other. Only the visible ones are asked for, so
    /// there can be hundreds of thousands.
    ///
    /// `guess` is about how high an item is, and counts until it is shown for the first time. The
    /// key of an item stays the same when its index changes. What the user looks at then stays
    /// where it is while items are added or removed above it, except at the very start.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{Scroll, Widgets};
    ///
    /// struct Message { id: u64, text: String }
    ///
    /// fn chat(ui: &mut Ui, messages: &[Message]) {
    ///     let area = Scroll::vertical().stick_to_end();
    ///     area.show_items(ui, 40.0, messages.len(), |i| messages[i].id, |ui, i| {
    ///         ui.label(messages[i].text.as_str());
    ///     });
    /// }
    /// ```
    pub fn show_items<K: Hash>(
        self,
        ui: &mut Ui,
        guess: f32,
        count: usize,
        key: impl Fn(usize) -> K,
        mut item: impl FnMut(&mut Ui, usize),
    ) {
        let id = ui.id().with(self.id);
        let key = |i: usize| id.with(("item", Id::new(key(i))));
        let mut h = self.load_heights(ui, id, guess, count, key);
        let inset = f64::from(self.insets.top);
        self.show_view(ui, |ui, view, offset| {
            // In numbers that are precise enough at the end of a long list.
            let from = f64::from(offset.y) - inset;
            let to = from + f64::from(view.height());
            let first = h.at(from);
            // One more at each end, so that the focus can go there.
            let start = first.saturating_sub(1);
            let (mut i, mut top, mut shift, mut seen) = (start, h.top(start), 0.0, 0);
            let (x, width) = (ui.cursor().x, ui.available_width());
            let mut after = 0;
            while i < count && after < 2 {
                let y = view.min.y + (top - from) as f32;
                let key = key(i);
                let area = rect(x, y, width, view.height());
                let size = ui.at(key, area, |ui| item(ui, i)).rect.size();
                let change = h.measured(i, key, size.y);
                if i < h.anchor {
                    shift += change;
                }
                top += f64::from(size.y + ui.spacing);
                if top > to {
                    after += 1;
                } else {
                    seen += 1;
                }
                i += 1;
            }
            // What is above the visible ones was higher or lower than guessed.
            if !h.is_anchor_in(&(start..i)) || shift == 0.0 {
                (h.anchor, h.visible, shift) = (first, seen.max(1), 0.0);
            }
            ui.reserve(vec2(0.0, h.total() as f32));
            ui.ctx.set(id, h);
            ((), shift as f32)
        });
    }

    /// Goes to an item of [`Scroll::show_items`] at once. Call it before the area is shown.
    pub fn scroll_to_item(&self, ui: &mut Ui, index: usize) {
        let id = ui.id().with(self.id);
        ui.ctx.set(id, ToItem(index));
        ui.ctx.request_repaint();
    }
}
