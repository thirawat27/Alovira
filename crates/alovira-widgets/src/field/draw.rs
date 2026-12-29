//! How a text field looks.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, FieldForm, Icon, Id, Part, Rect, Response, Surface, TextLayout, Ui, Vec2, rect,
    vec2,
};

use super::{ERROR_GAP, Form, State, TextField, lay_out_marked};
use crate::util::{fade, glass, readable};

/// Seconds the caret is visible, and of one blink.
const BLINK: (f64, f64) = (0.56, 1.06);

/// What stands in a field, with ranges in the text that is shown.
pub(super) struct Content {
    pub(super) layout: Arc<TextLayout>,
    pub(super) caret: Rect,
    chosen: Range<usize>,
    composed: Range<usize>,
}

/// Draws what a field lies on, which `hover` lights up.
pub(crate) fn field_surface(
    ui: &mut Ui,
    id: Id,
    area: Rect,
    corners: Corners,
    hover: f32,
    reacts: bool,
) -> Surface {
    if ui.ctx.theme.fields == FieldForm::Line {
        let s = ui.surface;
        ui.painter().fill(area, Corners::Sharp, s.fill().fade(0.5 * hover));
        let line = rect(area.min.x, area.max.y - 1.0, area.width(), 1.0);
        ui.painter().fill(line, Corners::Sharp, s.text().fade(0.55 + 0.45 * hover));
        return s;
    }
    if ui.surface.glass {
        let fill = ui.surface.fill().fade(1.0 + 0.4 * hover);
        ui.painter().fill(area, corners, fill);
        return ui.surface;
    }
    let mut m = ui.ctx.theme.material_of(Part::Field);
    m.blur = m.blur.max(4.0);
    ui.glass(id, glass(area, corners, m), reacts)
}

/// Draws the blinking caret, and tells the input method where it is.
pub(crate) fn draw_caret(ui: &mut Ui, caret: Rect, inner: Rect, since: f64, steady: bool) {
    let t = since.rem_euclid(BLINK.1);
    if steady || t < BLINK.0 {
        let bar = rect(caret.min.x, caret.min.y + 1.0, 2.0, caret.height() - 2.0);
        let accent = ui.ctx.theme.accent;
        ui.painter().clipped(inner.expand(2.0)).fill(bar, Corners::Round(1.0), accent);
    }
    let next = if t < BLINK.0 { BLINK.0 - t } else { BLINK.1 - t };
    ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.001)));
    ui.ctx.set_text_caret(rect(caret.min.x, caret.min.y, 1.0, caret.height()));
}

/// Corners of the outline around a field.
pub(super) fn outer(c: Corners) -> Corners {
    match c {
        Corners::Smooth(r) => Corners::Smooth(r + 2.0),
        other => other,
    }
}

impl TextField<'_> {
    /// Lays out what is shown: the text with the composition in place of the selection.
    pub(super) fn lay_out(
        &self,
        ui: &mut Ui,
        s: &State,
        form: &Form,
        composition: &str,
    ) -> Content {
        let mut shown = self.shown();
        let chosen = s.editor.selection();
        let mut composed = 0..0;
        let mut marks = Cow::Borrowed(&s.editor.marks);
        let caret = if composition.is_empty() {
            self.to_shown(s.editor.caret)
        } else {
            shown.to_mut().replace_range(chosen.clone(), composition);
            composed = chosen.start..chosen.start + composition.len();
            if !marks.is_empty() {
                marks = Cow::Owned(s.editor.marks_with(&shown, &chosen, composition.len()));
            }
            let at = ui.ctx.input.composition_caret.unwrap_or(composition.len());
            let mut at = at.min(composition.len());
            while !composition.is_char_boundary(at) {
                at -= 1;
            }
            chosen.start + at
        };
        let chosen = match composition.is_empty() {
            true => self.to_shown(chosen.start)..self.to_shown(chosen.end),
            false => 0..0,
        };
        let layout = lay_out_marked(ui, &shown, &marks, &form.style, form.wrap);
        Content { caret: layout.caret(caret), layout, chosen, composed }
    }

    /// Draws the field without its text, and returns what the text is drawn on.
    pub(super) fn draw_frame(
        &self,
        ui: &mut Ui,
        r: &Response,
        form: &Form,
        f: f32,
        clear: bool,
    ) -> Surface {
        let (area, corners, id) = (r.rect, form.corners, r.id);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let surface = field_surface(ui, id, area, corners, hover, self.rows == 1);
        let ring = if self.error.is_empty() {
            ui.ctx.theme.accent.alpha(0.55 * f)
        } else {
            ui.ctx.theme.danger.alpha(0.55 + 0.35 * f)
        };
        let lines = ui.ctx.theme.fields == FieldForm::Line;
        let mut painter = ui.painter();
        if ring.a > 0.0055 {
            if lines {
                let line = rect(area.min.x, area.max.y - 2.0, area.width(), 2.0);
                painter.fill(line, Corners::Sharp, ring);
            } else {
                painter.stroke(area.expand(2.0), outer(corners), 2.0, ring);
            }
        }
        if let Some(icon) = self.icon {
            let center = vec2(area.min.x + 22.0, form.icon_y);
            painter.icon(center, 16.0, icon, surface.secondary());
        }
        if clear {
            let center = vec2(area.max.x - 19.0, area.center().y);
            let disc = Rect::from_center_size(center, Vec2::splat(17.0));
            let ink = if surface.darkness > 0.5 { Color::BLACK } else { Color::WHITE };
            painter.fill(disc, Corners::Capsule, surface.tertiary());
            painter.icon(disc.center(), 12.0, Icon::Close, ink);
        }
        surface
    }

    /// Draws the hint or the text, with the selection and what the input method composes.
    pub(super) fn draw_text(
        &self,
        ui: &mut Ui,
        c: &Content,
        form: &Form,
        surface: Surface,
        at: Vec2,
        f: f32,
    ) {
        if c.layout.text().is_empty() {
            let style = form.style.max_lines(self.rows);
            let hint = ui.layout_text(&self.hint, &style, Some(form.inner.width()));
            ui.painter().text(form.inner.min, &hint, surface.tertiary());
        }
        for (at, words) in form.beside.iter().flatten() {
            ui.painter().text(*at, words, surface.secondary());
        }
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter().clipped(form.inner.expand(2.0));
        if f > 0.01 && !c.chosen.is_empty() {
            for part in c.layout.selection(c.chosen.start, c.chosen.end) {
                painter.fill(part.translate(at), Corners::Round(3.0), accent.alpha(0.30 * f));
            }
        }
        painter.text(at, &c.layout, surface.text());
        for part in c.layout.selection(c.composed.start, c.composed.end) {
            let part = part.translate(at);
            let line = rect(part.min.x, part.max.y - 2.0, part.width(), 1.4);
            painter.fill(line, Corners::Sharp, surface.text().fade(0.8));
        }
    }

    /// Lays out what is wrong, for a field of this width.
    pub(super) fn lay_out_error(&self, ui: &mut Ui, width: f32) -> Option<Arc<TextLayout>> {
        let style = ui.ctx.theme.caption();
        let room = (width - 28.0).max(10.0);
        (!self.error.is_empty()).then(|| ui.layout_text(&self.error, &style, Some(room)))
    }

    /// Writes what is wrong below the field.
    pub(super) fn draw_error(&self, ui: &mut Ui, id: Id, area: Rect, error: &Arc<TextLayout>) {
        let place =
            Rect::from_min_size(area.min + vec2(14.0, area.height() + ERROR_GAP), error.size);
        let ink = readable(ui, ui.ctx.theme.danger);
        ui.painter().text(place.min, error, ink);
        ui.describe(|| AccessNode::new(id.with("error"), Role::Label, place, &*self.error));
    }
}
