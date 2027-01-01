//! A line of text that goes past.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Response, Sense, TextStyle, Ui, Widget, vec2};

use crate::util::{Text, one_line};

/// Text in one line that goes past when it is longer than its room, and stands still when it fits or
/// while the pointer is on it. With [`Theme::reduce_motion`](alovira_core::Theme::reduce_motion) it ends
/// in dots instead.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Marquee;
///
/// fn news(ui: &mut Ui) {
///     ui.add(Marquee::new("The pier is closed on Monday, and the café opens at ten.").speed(30.0));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Marquee<'a> {
    text: Text<'a>,
    style: Option<TextStyle>,
    color: Option<Color>,
    speed: f32,
}

impl<'a> Marquee<'a> {
    /// A line of text.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self { text: text.into(), style: None, color: None, speed: 40.0 }
    }

    /// Size, weight and font. Otherwise it is like a label.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Color of the text.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Points in a second.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = if speed.is_finite() { speed.clamp(0.0, 1000.0) } else { 0.0 };
        self
    }
}

impl Widget for Marquee<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        /// Between the end of the text and its next beginning.
        const GAP: f32 = 48.0;
        let id = ui.name(("marquee", &*self.text));
        let style = self.style.unwrap_or(ui.ctx.theme.body()).max_lines(0);
        // More than one line has no place here.
        let text = self.text.replace(['\n', '\r'], " ");
        let whole = ui.layout_text(&text, &style, None);
        let room = ui.available_width();
        let size = vec2(whole.size.x.min(room), whole.size.y);
        let r = ui.allocate_response(id, size, Sense::Hover);
        let ink = self.color.unwrap_or(ui.surface.text());
        ui.describe(|| AccessNode::new(id, Role::Label, r.rect, text.as_str()));
        if whole.size.x <= room + 0.5 {
            ui.painter().text(r.rect.min, &whole, ink);
            return r;
        }
        if ui.ctx.theme.reduce_motion {
            let short = one_line(ui, &text, &style, room);
            ui.painter().text(r.rect.min, &short, ink);
            return r;
        }
        let mut at: f32 = ui.ctx.get(id);
        if !r.hovered && self.speed > 0.0 && r.rect.intersects(ui.clip()) {
            at = (at + self.speed * ui.ctx.dt()) % (whole.size.x + GAP);
            ui.ctx.set(id, at);
            ui.ctx.request_repaint();
        }
        let mut painter = ui.painter().clipped(r.rect);
        for start in [-at, whole.size.x + GAP - at] {
            painter.text(r.rect.min + vec2(start, 0.0), &whole, ink);
        }
        r
    }
}
