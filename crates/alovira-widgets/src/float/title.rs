//! The title bar of a window that has none of the system.

use alovira_core::context::Command;
use alovira_core::{Icon, Rect, Ui, rect, vec2};

use super::window_handle;
use crate::util::{Text, one_line, semibold};
use crate::window::corner_button;

/// Title bar for a window without the frame of the system. It moves the window, and a double
/// click lets it fill the screen.
#[derive(Clone, Debug)]
#[must_use = "a title bar only appears with `show`"]
pub struct TitleBar<'a> {
    title: Text<'a>,
    height: f32,
    maximize: bool,
}

impl<'a> TitleBar<'a> {
    /// A bar with a title and buttons to minimize, maximize and close.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), height: 44.0, maximize: true }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Leaves out what makes the window fill the screen, for windows of a fixed size.
    pub fn fixed_size(mut self) -> Self {
        self.maximize = false;
        self
    }

    /// Shows the bar over the whole width of the region. The content goes to its left end.
    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let width = ui.available_width();
        let bar = ui.allocate(vec2(width, self.height));
        let id = ui.name("title bar");
        let r = window_handle(ui, id, bar);
        if r.double_clicked && self.maximize {
            ui.ctx.command(Command::ToggleMaximized);
        }
        let words = ui.ctx.theme.words;
        let all = [
            (Icon::Close, words.close, Command::Close),
            (Icon::Maximize, words.maximize, Command::ToggleMaximized),
            (Icon::Minus, words.minimize, Command::Minimize),
        ];
        let mut x = bar.max.x - 0.5 * self.height;
        for (icon, name, command) in all {
            if icon == Icon::Maximize && !self.maximize {
                continue;
            }
            let at = vec2(x, bar.center().y);
            if corner_button(ui, id.with(icon.label()), at, icon, name).clicked {
                ui.ctx.command(command);
            }
            x -= 32.0;
        }
        // In the middle of the bar, or beside the buttons where that is too close to them.
        let (from, to) = (bar.min.x + 12.0, x + 12.0);
        let title = one_line(ui, &self.title, &semibold(13.0), to - from);
        let least = from + 0.5 * title.size.x;
        let middle = bar.center().x.min(to - 0.5 * title.size.x).max(least);
        let ink = ui.surface.text();
        let place = Rect::from_center_size(vec2(middle, bar.center().y), title.size);
        ui.painter().text_centered(place, &title, ink, 1.0);
        let left = rect(bar.min.x + 12.0, bar.min.y, (x - bar.min.x).max(0.0), self.height);
        ui.at(id.with("content"), left, content).inner
    }
}
