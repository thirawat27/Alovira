//! A frame around the pages of a program, which follows the width of the window.

use alovira_core::{Icon, Rect, Response, Room, Ui, rect, vec2};

use crate::show::nav_entries;
use crate::tabs::TabBar;
use crate::util::changed;

/// How a [`NavFrame`] shows the ways to its pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NavStyle {
    /// Icons and names at the left side.
    List,
    /// Only the icons at the left side. The names show under the pointer.
    Rail,
    /// A bar of tabs at the lower edge.
    Bar,
}

/// The pages of a program and the ways to them: a list at the side of a wide region, only its icons where
/// there is less room, and a bar at the lower edge of a narrow one. The widths are those of
/// [`Theme::breakpoints`](alovira_core::Theme::breakpoints).
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::{NavFrame, Widgets};
///
/// fn program(ui: &mut Ui, page: &mut usize) {
///     let pages = [(Icon::Home, "Home"), (Icon::Mail, "Letters"), (Icon::Gear, "Settings")];
///     NavFrame::new(page, &pages).show(ui, |ui, page| {
///         ui.heading(pages[page].1);
///     });
/// }
/// ```
#[must_use = "it only appears with `show`"]
pub struct NavFrame<'a, S> {
    selected: &'a mut usize,
    pages: &'a [(Icon, S)],
    width: f32,
    style: Option<NavStyle>,
}

impl<'a, S: AsRef<str>> NavFrame<'a, S> {
    /// Width of the icons without names.
    const RAIL: f32 = 46.0;
    /// Between the ways and the page.
    const GAP: f32 = 20.0;
    /// What the bar takes with the space above and below it.
    const BAR: f32 = 82.0;

    /// A frame with these pages, of which the one at `selected` is open.
    pub fn new(selected: &'a mut usize, pages: &'a [(Icon, S)]) -> Self {
        Self { selected, pages, width: 200.0, style: None }
    }

    /// Width of the list with names. Otherwise it is 200 points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Always shows the ways like this, however much room there is.
    pub fn style(mut self, style: NavStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Shows the open page in all of the region that is left. The code gets its index. The response tells
    /// whether another one was chosen.
    pub fn show(self, ui: &mut Ui, mut page: impl FnMut(&mut Ui, usize)) -> Response {
        let id = ui.name("pages");
        let style = self.style.unwrap_or(match ui.room() {
            Room::Wide => NavStyle::List,
            Room::Medium => NavStyle::Rail,
            Room::Narrow => NavStyle::Bar,
        });
        let area = ui.available();
        let (ways, content) = Self::places(style, area, self.width);
        let was = *self.selected;
        match style {
            NavStyle::Bar => {
                let bar = TabBar::new(self.selected, self.pages).id(id);
                bar.center(ways.center()).within(ways.width()).show(ui);
            }
            _ => {
                ui.at(id.with("ways"), ways, |ui| {
                    nav_entries(ui, self.selected, self.pages, style == NavStyle::List)
                });
            }
        }
        let open = *self.selected;
        // The same name in every style, so the page keeps what it remembers.
        ui.at(id.with("page").with(open), content, |ui| page(ui, open));
        ui.allocate(area.size());
        changed(Response::idle(id, area), open != was)
    }

    /// Where the ways and the page go.
    fn places(style: NavStyle, area: Rect, width: f32) -> (Rect, Rect) {
        let side = match style {
            NavStyle::List => width.max(Self::RAIL),
            NavStyle::Rail => Self::RAIL,
            NavStyle::Bar => {
                let middle = (area.max.y - Self::BAR).max(area.min.y);
                let ways = Rect::from_min_max(vec2(area.min.x, middle), area.max);
                return (ways, Rect::from_min_max(area.min, vec2(area.max.x, middle)));
            }
        };
        let left = (area.min.x + side + Self::GAP).min(area.max.x);
        let ways = rect(area.min.x, area.min.y, side.min(area.width()), area.height());
        (ways, Rect::from_min_max(vec2(left, area.min.y), area.max))
    }
}
