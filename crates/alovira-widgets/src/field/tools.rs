//! The buttons above a field that change how marked text looks.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Corners, Cursor, Mark, Rect, Response, Sense, Span, Surface, Ui, Words, rect, vec2,
};

use super::{State, TextField};
use crate::editor::Editor;

/// Height of the row with the styles, in points.
pub(super) const TOOLS: f32 = 36.0;

/// A button above a text with styles.
pub(super) struct Tool {
    name: fn(&Words) -> &'static str,
    sign: &'static str,
    mark: Mark,
}

const ALL_TOOLS: [Tool; 5] = [
    Tool { name: |w| w.bold, sign: "B", mark: Mark::BOLD },
    Tool { name: |w| w.italic, sign: "I", mark: Mark::ITALIC },
    Tool { name: |w| w.underline, sign: "U", mark: Mark::UNDERLINE },
    Tool { name: |w| w.strikethrough, sign: "S", mark: Mark::STRIKE },
    Tool { name: |w| w.code, sign: "</>", mark: Mark::MONOSPACE },
];

impl TextField<'_> {
    /// The buttons above the text, each with its place.
    pub(super) fn tools(area: Rect) -> impl Iterator<Item = (Rect, &'static Tool)> {
        let size = vec2(30.0, 26.0);
        let place = move |i: usize| {
            let left = area.min.x + 9.0 + i as f32 * (size.x + 3.0);
            Rect::from_min_size(vec2(left, area.min.y + 0.5 * (TOOLS - size.y)), size)
        };
        // A narrow field has room for the first ones only.
        let fits = move |r: &Rect| r.max.x <= area.max.x - 9.0;
        ALL_TOOLS
            .iter()
            .enumerate()
            .map(move |(i, t)| (place(i), t))
            .take_while(move |t| fits(&t.0))
    }

    /// Lets the user press the buttons above the text. Returns the one the pointer is on.
    pub(super) fn use_tools(
        &self,
        ui: &mut Ui,
        s: &mut State,
        field: &mut Response,
    ) -> Option<&'static str> {
        let mut hovered = None;
        for (place, tool) in Self::tools(field.rect) {
            let id = field.id.with(tool.sign);
            let r = ui.interact(id, place, Sense::Click);
            ui.focusable(&r);
            if r.hovered {
                hovered = Some(tool.sign);
                ui.ctx.set_cursor(Cursor::Arrow);
            }
            let on = s.editor.has_mark(self.text, tool.mark);
            let name = (tool.name)(ui.ctx.theme.words);
            ui.describe(|| AccessNode::new(id, Role::Button, place, name).selected(on));
            if r.clicked {
                s.editor.toggle_mark(self.text, tool.mark);
                s.active = ui.ctx.time();
            }
            // The user goes on writing.
            if r.pressed || r.clicked {
                ui.ctx.set_focus(Some(field.id));
                field.focused = true;
            }
        }
        hovered
    }

    pub(super) fn draw_tools(
        &self,
        ui: &mut Ui,
        e: &Editor,
        field: &Response,
        hovered: Option<&str>,
        surface: Surface,
    ) {
        let (id, area) = (field.id, field.rect);
        for (place, tool) in Self::tools(area) {
            let on = e.has_mark(self.text, tool.mark);
            if on || hovered == Some(tool.sign) {
                let fill = if on { surface.strong_fill() } else { surface.fill() };
                let corners = ui.ctx.theme.corners(Corners::Round(8.0), place.size());
                ui.painter().fill(place, corners, fill);
            }
            let style = ui.ctx.theme.body();
            let all = [Span::new(0..tool.sign.len(), tool.mark)];
            let sign = ui.layout_marked(tool.sign, &all, &style, None);
            let ink = if on { surface.text() } else { surface.secondary() };
            ui.painter().text_centered(place, &sign, ink, 1.0);
            let corners = ui.ctx.theme.corners(Corners::Round(8.0), place.size());
            ui.focus_ring(id.with(tool.sign), place, corners);
        }
        let line = rect(area.min.x + 1.0, area.min.y + TOOLS, area.width() - 2.0, 1.0);
        ui.painter().fill(line, Corners::Sharp, surface.separator());
    }
}
