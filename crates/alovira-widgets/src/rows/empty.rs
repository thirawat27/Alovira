//! What is shown where there is nothing yet.

use alovira_core::{Align, Corners, Icon, Response, Ui, Vec2, Widget};

use crate::button::Button;
use crate::util::{Text, centered_text, semibold};

/// What stands on a page that has nothing to show yet, and how to change that.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::EmptyState;
///
/// fn no_notes(ui: &mut Ui, notes: &mut Vec<String>) {
///     let empty = EmptyState::new(Icon::Pencil, "No notes yet").text("What is on your mind?");
///     if ui.add(empty.action("Write one")).clicked() {
///         notes.push(String::new());
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct EmptyState<'a> {
    icon: Icon,
    title: Text<'a>,
    text: Text<'a>,
    action: Option<Text<'a>>,
}

impl<'a> EmptyState<'a> {
    /// A large icon, and a title that says what is not there.
    pub fn new(icon: Icon, title: impl Into<Text<'a>>) -> Self {
        Self { icon, title: title.into(), text: "".into(), action: None }
    }

    /// A few words more, below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Adds a button below.
    pub fn action(mut self, label: impl Into<Text<'a>>) -> Self {
        self.action = Some(label.into());
        self
    }
}

impl Widget for EmptyState<'_> {
    /// The response is `clicked` when the button was.
    fn show(self, ui: &mut Ui) -> Response {
        const WIDEST: f32 = 360.0;
        const PLATE: f32 = 64.0;
        const AROUND: f32 = 20.0;
        let id = ui.name(("empty state", &*self.title));
        let placed = ui.centered(WIDEST, |ui| {
            (ui.align, ui.spacing) = (Align::Center, 6.0);
            ui.space(AROUND);
            let (plate, s) = (ui.allocate(Vec2::splat(PLATE)), ui.surface);
            let mut painter = ui.painter();
            painter.fill(plate, Corners::Capsule, s.fill());
            painter.icon(plate.center(), 0.45 * PLATE, self.icon, s.secondary());
            ui.space(6.0);
            centered_text(ui, &self.title, &semibold(17.0), s.text());
            if !self.text.is_empty() {
                let style = ui.ctx.theme.body();
                centered_text(ui, &self.text, &style, s.secondary());
            }
            let button = self.action.map(|label| {
                ui.space(10.0);
                ui.add(Button::new(label).prominent())
            });
            ui.space(AROUND);
            button
        });
        placed.inner.unwrap_or(Response::idle(id, placed.rect))
    }
}
