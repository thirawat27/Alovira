//! Selects text that is only there to be read.

use std::sync::Arc;

use alovira_core::text::word_at;
use alovira_core::{Corners, Cursor, Icon, Id, Rect, Sense, TextLayout, Ui, Vec2};

use crate::popup::{MenuItem, context_menu};

/// The texts of a region, in the order in which they are read, with their places.
type Texts = [(Vec2, Arc<TextLayout>)];

/// Which text, and which byte of it.
type Place = (usize, usize);

#[derive(Clone, Copy, Default)]
struct State {
    /// Where it was in the last frame.
    rect: Option<Rect>,
    /// Where the selection began, and where it ends.
    from: Place,
    to: Place,
    /// The last press was here, so the keys are for this region.
    active: bool,
    /// When a word was selected with two clicks.
    twice: Option<f64>,
}

impl State {
    /// The selection, with the first place first.
    fn range(&self) -> (Place, Place) {
        (self.from.min(self.to), self.from.max(self.to))
    }

    fn is_empty(&self) -> bool {
        self.from == self.to
    }

    fn take_all(&mut self, texts: &Texts) {
        self.from = (0, 0);
        self.to = end_of(texts);
    }

    /// Selects the text at a place.
    fn take_text(&mut self, texts: &Texts, at: Place) {
        let end = texts.get(at.0).map_or(0, |t| t.1.text().len());
        (self.from, self.to) = ((at.0, 0), (at.0, end));
    }

    /// The bytes of a text that are selected.
    fn part(&self, i: usize, text: &str) -> Option<(usize, usize)> {
        let (from, to) = self.range();
        if i < from.0 || i > to.0 || self.is_empty() {
            return None;
        }
        // The program may show something else now.
        let safe = |at: usize| (0..=at.min(text.len())).rev().find(|b| text.is_char_boundary(*b));
        let start = if i == from.0 { safe(from.1)? } else { 0 };
        let end = if i == to.0 { safe(to.1)? } else { text.len() };
        (start < end).then_some((start, end))
    }

    /// What is copied. Texts beside each other are parted like the cells of a table.
    fn copied(&self, texts: &Texts) -> String {
        let mut out = String::new();
        let mut last: Option<Rect> = None;
        for (i, (origin, layout)) in texts.iter().enumerate() {
            let text = layout.text();
            let Some((start, end)) = self.part(i, text) else { continue };
            let place = Rect::from_min_size(*origin, layout.size);
            if let Some(last) = last {
                let middle = place.center().y;
                let beside = middle > last.min.y && middle < last.max.y;
                out.push(if beside { '\t' } else { '\n' });
            }
            out.push_str(&text[start..end]);
            last = Some(place);
        }
        out
    }
}

fn end_of(texts: &Texts) -> Place {
    texts.last().map_or((0, 0), |t| (texts.len() - 1, t.1.text().len()))
}

/// The place closest to a point: in the text that is closest from above or below, and then from the side.
fn place_at(texts: &Texts, p: Vec2) -> Place {
    let distance = |from: f32, to: f32, at: f32| (from - at).max(at - to).max(0.0);
    let mut best = ((0, 0), (f32::INFINITY, f32::INFINITY));
    for (i, (origin, layout)) in texts.iter().enumerate() {
        let r = Rect::from_min_size(*origin, layout.size);
        let away = (distance(r.min.y, r.max.y, p.y), distance(r.min.x, r.max.x, p.x));
        if away < best.1 {
            best = ((i, layout.index_at(p - *origin)), away);
        }
    }
    best.0
}

pub(crate) fn selectable<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.name("selectable");
    let mut s = ui.ctx.try_get::<State>(id).unwrap_or_default();
    let before = s.rect.unwrap_or(Rect::from_min_size(ui.cursor(), Vec2::ZERO));
    // It lies below everything in it, so that buttons and links work as always.
    let r = ui.interact(id, before, Sense::Hover);
    let outer = ui.ctx.begin_texts();
    let placed = ui.keyed("content", content);
    let texts = ui.ctx.end_texts(outer);
    if s.rect.replace(placed.rect) != Some(placed.rect) {
        // Only the next frame knows where it is.
        ui.ctx.request_repaint();
    }

    let pointer = ui.ctx.input.pointer.filter(|_| !texts.is_empty());
    let over = pointer.filter(|p| placed.rect.intersect(ui.clip()).contains(*p));
    let on_text = over
        .is_some_and(|p| texts.iter().any(|(at, l)| Rect::from_min_size(*at, l.size).contains(p)));
    if r.hovered && on_text && !ui.ctx.has_finger() {
        ui.ctx.set_cursor(Cursor::Text);
    }
    press(ui, id, &mut s, &texts, over);
    if let Some(p) = over.filter(|_| r.secondary_clicked) {
        s.active = true;
        if s.is_empty() {
            s.take_text(&texts, place_at(&texts, p));
        }
    }
    let words = ui.ctx.theme.words;
    let mut copies = s.active && ui.ctx.focus().is_none() && ui.ctx.has_keyboard() && {
        if ui.ctx.input.take_shortcut('a') {
            s.take_all(&texts);
        }
        !s.is_empty() && ui.ctx.input.take_shortcut('c')
    };
    context_menu(ui, &r, 190.0, |ui| {
        copies |= ui.add(MenuItem::new(words.copy).icon(Icon::Copy)).clicked;
        if ui.add(MenuItem::new(words.select_all).keep_open()).clicked {
            s.take_all(&texts);
        }
    });
    if copies {
        ui.ctx.copy_text(s.copied(&texts));
    }
    draw(ui, &s, &texts);
    ui.ctx.set(id, s);
    placed.inner
}

/// Follows the button of the mouse. A finger scrolls instead.
fn press(ui: &mut Ui, id: Id, s: &mut State, texts: &Texts, over: Option<Vec2>) {
    /// A third click within this many seconds selects everything in the text.
    const THIRD: f64 = 0.4;
    /// How far the pointer moves until it selects.
    const SHAKE: f32 = 2.0;
    let (input, now) = (&ui.ctx.input, ui.ctx.time());
    let (twice, extends) = (input.double_clicked, input.modifiers.shift);
    let pressed = input.pressed;
    let (start, pointer) = (input.press_origin, input.pointer);
    let area = over.map(|_| ui.clip()).filter(|_| !ui.ctx.has_finger());
    if let Some((p, area)) = over.zip(area)
        && ui.ctx.take_free_press(id, area)
    {
        ui.ctx.set_focus(None);
        let at = place_at(texts, p);
        let third = s.twice.take().is_some_and(|t| now - t < THIRD);
        if twice {
            let word = texts.get(at.0).map_or(at.1..at.1, |t| word_at(t.1.text(), at.1));
            (s.from, s.to) = ((at.0, word.start), (at.0, word.end));
            s.twice = Some(now);
        } else if third {
            s.take_text(texts, at);
        } else {
            s.to = at;
            if !(extends && s.active) {
                s.from = at;
            }
        }
        s.active = true;
    } else if pressed && !ui.ctx.is_open(id.with("context menu")) {
        // A press elsewhere ends it.
        (s.active, s.from, s.to) = (false, (0, 0), (0, 0));
    } else if ui.ctx.holds_press(id)
        && let Some(p) = pointer.filter(|p| p.distance(start) > SHAKE)
    {
        s.to = place_at(texts, p);
    }
}

fn draw(ui: &mut Ui, s: &State, texts: &Texts) {
    let color = ui.ctx.theme.accent.alpha(0.30);
    for (i, (origin, layout)) in texts.iter().enumerate() {
        let Some((start, end)) = s.part(i, layout.text()) else { continue };
        for part in layout.selection(start, end) {
            ui.painter().fill(part.translate(*origin), Corners::Round(3.0), color);
        }
    }
}
