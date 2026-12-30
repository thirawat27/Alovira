//! A question before a program does something.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Rect, Ui, vec2};

use crate::button::Button;
use crate::util::Text;
use crate::widgets::Widgets;

/// Asks whether something may be done, such as what an assistant wants to do. It stands between the messages
/// rather than above everything.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Approval;
///
/// fn ask(ui: &mut Ui, allowed: &mut Option<bool>) {
///     if allowed.is_none() {
///         let ask = Approval::new("Delete three files?").text("They are older than a year.");
///         *allowed = ask.detail("rm old/*.log").dangerous().show(ui);
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Approval<'a> {
    title: Text<'a>,
    text: Text<'a>,
    detail: Text<'a>,
    dangerous: bool,
}

impl<'a> Approval<'a> {
    /// A question.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), text: "".into(), detail: "".into(), dangerous: false }
    }

    /// Why it is asked.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Exactly what is done, such as a command. All of it is shown, in letters of one width.
    pub fn detail(mut self, detail: impl Into<Text<'a>>) -> Self {
        self.detail = detail.into();
        self
    }

    /// Something may be lost by it. The button is red then.
    pub fn dangerous(mut self) -> Self {
        self.dangerous = true;
        self
    }

    /// Shows the question. Returns whether it is allowed once the user has answered.
    pub fn show(self, ui: &mut Ui) -> Option<bool> {
        const PADDING: f32 = 14.0;
        let id = ui.name(("approval", &*self.title));
        let start = ui.cursor();
        let width = ui.available_width().min(560.0);
        // The plate lies below what is on it, so its height is the one of the last frame.
        let height: f32 = ui.ctx.get(id);
        let place = Rect::from_min_size(start, vec2(width, height));
        let (s, theme) = (ui.surface, &ui.ctx.theme);
        let (danger, words) = (theme.danger, &theme.words);
        let (allow, deny) = (words.allow, words.deny);
        let corners = theme.corners(Corners::Smooth(16.0), place.size());
        let line = if self.dangerous { danger.alpha(0.6) } else { s.separator() };
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill());
        painter.stroke(place, corners, 1.0, line);
        ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.title));

        let mut answer = None;
        let inside = Rect::from_min_size(
            start + vec2(PADDING, PADDING),
            vec2(width - 2.0 * PADDING, f32::MAX.min(1e6)),
        );
        let placed = ui.at(id.with("content"), inside, |ui| {
            ui.strong(&*self.title);
            if !self.text.is_empty() {
                ui.secondary(&*self.text);
            }
            if !self.detail.is_empty() {
                let style = ui.ctx.theme.body().monospace();
                let ink = ui.surface.text();
                ui.text(&self.detail, &style, ink);
            }
            ui.row(|ui| {
                let mut yes = Button::new(allow).icon(Icon::Check).prominent();
                if self.dangerous {
                    yes = yes.tint(danger);
                }
                if ui.add(yes).clicked {
                    answer = Some(true);
                }
                if ui.button(deny).clicked {
                    answer = Some(false);
                }
            });
        });
        let now = placed.rect.height() + 2.0 * PADDING;
        if (now - height).abs() > 0.5 {
            ui.ctx.set(id, now);
            ui.ctx.request_relayout();
        }
        ui.allocate(vec2(width, now));
        answer
    }
}
