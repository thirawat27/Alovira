//! The head of a page, and ways to go from one to the next.

mod carousel;
mod tabs;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Rect, Ui, Vec2, vec2};

pub use self::carousel::Carousel;
pub use self::tabs::Tabs;
use crate::util::Text;

/// What stands above everything on a page: its title, a few words about it, and what one can do
/// there.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{PageHeader, Widgets};
///
/// fn projects(ui: &mut Ui, projects: &mut Vec<String>) {
///     let head = PageHeader::new("Projects").text("What you work on at the moment.");
///     if head.show(ui, |ui| ui.prominent_button("New project")).clicked() {
///         projects.push("Untitled".into());
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct PageHeader<'a> {
    title: Text<'a>,
    text: Text<'a>,
}

impl<'a> PageHeader<'a> {
    /// Between the title and the text.
    const GAP: f32 = 4.0;

    /// The head of a page with this title.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self { title: title.into(), text: "".into() }
    }

    /// A few words about the page, below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Shows it. `actions` puts widgets in a row at the end, or below the words in a narrow region.
    /// Returns what it returned.
    pub fn show<R>(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui) -> R) -> R {
        const BESIDE: f32 = 20.0;
        const BELOW: f32 = 12.0;
        /// With less than this for the words, the widgets go below them.
        const NARROW: f32 = 220.0;
        let id = ui.name(("page header", &*self.title));
        let width = ui.available_width();
        // The size of the actions is known from the last time.
        let size: Vec2 = ui.ctx.get(id);
        let beside = width - size.x - BESIDE;
        let stacked = size.x > 0.0 && beside < NARROW;
        let room = Some(if stacked { width } else { beside }.max(40.0));
        let title = ui.layout_text(&self.title, &ui.ctx.theme.title(), room);
        let text = ui.layout_text(&self.text, &ui.ctx.theme.body(), room);
        let has_text = !self.text.is_empty();
        let words = title.size.y + if has_text { Self::GAP + text.size.y } else { 0.0 };

        let height = if stacked { words + BELOW + size.y } else { words.max(size.y) };
        let area = ui.allocate(vec2(width, height));
        // Beside each other, both are in the middle of the height.
        let (top, start) = if stacked {
            (area.min.y, vec2(area.min.x, area.max.y - size.y))
        } else {
            let y = area.center().y;
            (y - 0.5 * words, vec2(area.max.x - size.x, y - 0.5 * size.y))
        };
        let s = ui.surface;
        let place = Rect::from_min_size(vec2(area.min.x, top), title.size);
        ui.painter().text(place.min, &title, s.text());
        ui.describe(|| AccessNode::new(id, Role::Heading, place, &*self.title));
        if has_text {
            let place = Rect::from_min_size(vec2(area.min.x, place.max.y + Self::GAP), text.size);
            ui.painter().text(place.min, &text, s.secondary());
            ui.describe(|| AccessNode::new(id.with("text"), Role::Label, place, &*self.text));
        }

        // They may use the whole width, or those that fit into their room would never grow again.
        let room = Rect::from_min_size(start, vec2(width, area.max.y - start.y));
        let placed = ui.at(id.with("actions"), room, |ui| ui.row(actions)).inner;
        let new = placed.rect.size();
        if new.distance(size) > 0.25 {
            ui.ctx.set(id, new);
            ui.ctx.request_relayout();
        }
        placed.inner
    }
}
