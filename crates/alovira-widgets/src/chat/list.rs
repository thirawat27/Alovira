//! Messages below each other, of which the newest is seen.

use alovira_core::{Icon, Ui, rect, vec2};

use crate::button::Button;
use crate::scroll::Scroll;
use crate::util::{Text, fade};

/// The messages of a conversation. It goes along while the last one grows, until the user scrolls up to read.
/// A round button then leads back to the newest one.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{ChatBubble, ChatList, Widgets};
///
/// fn talk(ui: &mut Ui, question: &str, answer: &str) {
///     ChatList::new("Talk").height(400.0).show(ui, |ui| {
///         ui.add(ChatBubble::new(question).mine());
///         // It may get longer in every frame.
///         ui.markdown(answer);
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct ChatList<'a> {
    name: Text<'a>,
    height: Option<f32>,
}

impl<'a> ChatList<'a> {
    /// A list, whose name tells it from others.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), height: None }
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Shows the messages.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        const BUTTON: f32 = 40.0;
        /// Farther from the end than this, the button appears.
        const FAR: f32 = 60.0;
        let id = ui.name(("chat list", &*self.name));
        let height = self.height.unwrap_or(ui.available_height()).max(BUTTON);
        let place = ui.allocate(vec2(ui.available_width(), height));
        ui.at(id, place, |ui| {
            let scroll =
                Scroll::vertical().id("messages").height(height).fade(18.0, 8.0).stick_to_end();
            let result = scroll.clone().show(ui, content);
            let far = scroll.below(ui) > FAR;
            let seen = fade(ui.ctx, id.with("far"), far);
            if seen > 0.01 {
                let x = place.center().x - 0.5 * BUTTON;
                let spot = rect(x, place.max.y - BUTTON - 10.0, BUTTON, BUTTON);
                let name = ui.ctx.theme.words.newest;
                let clicked = ui.faded(seen, |ui| {
                    let button = Button::icon_only(Icon::ArrowDown).name(name);
                    ui.at(id.with("newest"), spot, |ui| ui.add(button)).inner.clicked
                });
                if clicked {
                    scroll.scroll_to_end(ui);
                }
            }
            result
        })
        .inner
    }
}
