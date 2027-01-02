//! The page of a month, whose days can be chosen.

use std::ops::RangeInclusive;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    CalendarNames, Color, Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, vec2,
};

use super::day::{Date, days_in, say};
use super::{Page, turn_id};
use crate::popup::MenuButton;
use crate::tooltip::tooltip;
use crate::util::{fade, medium, semibold};
use crate::window::corner_button;

/// What a calendar shows, without what is picked.
#[derive(Clone, Debug)]
pub(super) struct Calendar {
    pub(super) range: RangeInclusive<Date>,
    pub(super) today: Option<Date>,
    pub(super) names: Option<CalendarNames>,
    pub(super) from_sunday: bool,
    /// Width of the button.
    pub(super) width: f32,
}

/// How a day looks.
#[derive(Clone, Default)]
pub(super) struct Look {
    pub(super) chosen: bool,
    /// Whether the days before and after it lie in the same range.
    pub(super) joined: [bool; 2],
    /// Colors of the dots below the number.
    pub(super) dots: Vec<Color>,
    /// What is on that day.
    pub(super) about: String,
    /// The Tab key stops there.
    pub(super) stop: bool,
}

/// The place of a day in the calendar with this id.
pub(super) fn day_id(id: Id, d: Date) -> Id {
    id.with(("day", d))
}

/// Size of a day in the calendar.
pub(super) const CELL: Vec2 = vec2(39.0, 36.0);

impl Calendar {
    /// The button that opens the calendar and shows what is chosen.
    pub(super) fn button<'n>(&self, name: &'n str, label: String) -> MenuButton<'n> {
        const MENU: f32 = 292.0;
        let button = MenuButton::new(label).name(name).icon(Icon::Calendar);
        button.min_width(self.width).exact_menu_width(MENU)
    }

    pub(super) fn names(&self, ui: &Ui) -> CalendarNames {
        self.names.unwrap_or(ui.ctx.theme.words.calendar)
    }

    pub(super) fn new() -> Self {
        Self {
            range: Date::MIN..=Date::MAX,
            today: None,
            names: None,
            from_sunday: false,
            width: 0.0,
        }
    }

    /// Shows a month, at first the one of `date`, and again when that was moved by the keys.
    /// Returns the days that were clicked and hovered.
    pub(super) fn show(
        &self,
        ui: &mut Ui,
        id: Id,
        date: Date,
        moved: bool,
        look: impl Fn(Date) -> Look,
    ) -> (Option<Date>, Option<Date>) {
        let mut month = Self::page(ui, id, date, moved);
        let names = self.names(ui);
        let year = month.year + names.year_offset;
        let title = format!("{} {year}", names.months[usize::from(month.month) - 1]);
        Self::draw_head(ui, id, &title, (1, names.turn), &mut month);
        let left = ui.cursor().x + (ui.available_width() - 7.0 * CELL.x) * 0.5;
        self.draw_weekdays(ui, left);
        let area = ui.allocate(vec2(ui.available_width(), 6.0 * CELL.y));
        let blank = (i64::from(month.weekday()) + i64::from(self.from_sunday)) % 7;
        let (mut clicked, mut hovered) = (None, None);
        for n in 0..i64::from(days_in(month.year, month.month)) {
            let d = Date { day: n as u8 + 1, ..month };
            let (column, line) = ((n + blank) % 7, (n + blank) / 7);
            let min = vec2(left + column as f32 * CELL.x, area.min.y + line as f32 * CELL.y);
            let r = self.day(ui, id, d, Rect::from_min_size(min, CELL), look(d));
            let allowed = self.range.contains(&d);
            clicked = clicked.or((r.clicked && allowed).then_some(d));
            hovered = hovered.or((r.hovered && allowed).then_some(d));
        }
        Self::keep_page(ui, id, month);
        (clicked, hovered)
    }

    /// Keeps the month that is shown for [`Calendar::page`].
    pub(super) fn keep_page(ui: &mut Ui, id: Id, month: Date) {
        let seen = ui.ctx.try_get::<Page>(id).map_or(0, |p| p.seen);
        let seen = if ui.is_enabled() { ui.ctx.frame() } else { seen };
        ui.ctx.set(id, Page { month, seen });
    }

    /// The first day of the month that is shown: that of `date` at first and when the keys moved it,
    /// and then the one the user turned to.
    pub(super) fn page(ui: &mut Ui, id: Id, date: Date, moved: bool) -> Date {
        // One that closes is on its way out, and starts anew when it opens again.
        let (frame, usable) = (ui.ctx.frame(), ui.is_enabled());
        let kept = ui.ctx.try_get::<Page>(id);
        let page = kept.filter(|p| (!usable || p.seen + 1 >= frame) && !moved);
        page.map_or(date.first_of_month(), |p| p.month)
    }

    /// A title between two buttons, with their names, that turn the page by so many months to either side.
    pub(super) fn draw_head(
        ui: &mut Ui,
        id: Id,
        title: &str,
        (step, names): (i32, [&str; 2]),
        month: &mut Date,
    ) {
        let head = ui.allocate(vec2(ui.available_width(), 38.0));
        let title = ui.layout_text(title, &semibold(15.0), None);
        let ink = ui.surface.text();
        ui.painter().text_centered(head, &title, ink, 1.0);
        let y = head.center().y;
        let sides = [
            (head.min.x + 20.0, Icon::ChevronLeft, -step, names[0]),
            (head.max.x - 20.0, Icon::ChevronRight, step, names[1]),
        ];
        for (x, icon, step, name) in sides {
            if corner_button(ui, turn_id(id, step), vec2(x, y), icon, name).clicked {
                *month = month.add_months(step).first_of_month();
                ui.ctx.request_repaint();
            }
        }
    }

    fn draw_weekdays(&self, ui: &mut Ui, left: f32) {
        let row = ui.allocate(vec2(ui.available_width(), 24.0));
        let names = self.names(ui);
        let (small, soft) = (ui.ctx.theme.caption(), ui.surface.secondary());
        let shift = usize::from(self.from_sunday) * 6;
        for i in 0..7 {
            let name = ui.layout_text(names.weekdays[(i + shift) % 7], &small, None);
            let min = vec2(left + i as f32 * CELL.x, row.min.y);
            let place = Rect::from_min_size(min, vec2(CELL.x, row.height()));
            ui.painter().text_centered(place, &name, soft, 1.0);
        }
    }

    fn day(&self, ui: &mut Ui, id: Id, d: Date, cell: Rect, look: Look) -> Response {
        const DOT: f32 = 4.0;
        let Look { chosen, joined, dots, about, stop } = look;
        let id = day_id(id, d);
        let allowed = self.range.contains(&d);
        let r = ui.interact(id, cell, if allowed { Sense::Click } else { Sense::Hover });
        let disc = Rect::from_center_size(cell.center(), Vec2::splat(33.0));
        let hover = fade(ui.ctx, id.with("hover"), r.hovered && allowed);
        if r.hovered && allowed {
            ui.ctx.set_cursor(Cursor::Hand);
        }
        let (style, color) = match (chosen, allowed) {
            (true, _) => (semibold(14.0), ui.ctx.theme.accent.contrasting()),
            (_, true) => (medium(14.0), ui.surface.text()),
            (_, false) => (medium(14.0), ui.surface.tertiary()),
        };
        let number = ui.layout_text(&d.day.to_string(), &style, None);
        let accent = ui.ctx.theme.accent;
        let fill = if chosen { accent } else { ui.surface.fill().fade(hover) };
        let mut painter = ui.painter();
        // The band of a range goes from the middle of its first day to that of its last one.
        for (side, joined) in joined.into_iter().enumerate() {
            let half = match side {
                0 => Rect::from_min_max(cell.min, vec2(cell.center().x, cell.max.y)),
                _ => Rect::from_min_max(vec2(cell.center().x, cell.min.y), cell.max),
            };
            if joined {
                let band = half.expand2(vec2(0.0, 0.5 * (disc.height() - cell.height())));
                painter.fill(band, Corners::Sharp, accent.alpha(0.2));
            }
        }
        painter.fill(disc, Corners::Capsule, fill);
        if self.today == Some(d) && !chosen {
            painter.stroke(disc.shrink(1.0), Corners::Capsule, 1.5, accent);
        }
        painter.text_centered(disc, &number, color, 1.0);
        let step = DOT + 2.0;
        let first = disc.center().x - 0.5 * step * (dots.len() as f32 - 1.0);
        for (i, dot) in dots.iter().enumerate() {
            let center = vec2(first + step * i as f32, disc.max.y - 5.0);
            let place = Rect::from_center_size(center, Vec2::splat(DOT));
            painter.fill(place, Corners::Capsule, if chosen { color } else { *dot });
        }
        if stop {
            ui.focusable(&r);
            ui.focus_ring(id, disc, Corners::Capsule);
        }
        tooltip(ui, &r, &about);
        let names = self.names(ui);
        ui.describe(|| {
            let name = say(&names, d, &names.months);
            let within = joined != [false; 2];
            let node = AccessNode::new(id, Role::Button, cell, name).selected(chosen || within);
            let node = if about.is_empty() { node } else { node.value(about) };
            node.disabled(!allowed)
        });
        r
    }

    pub(super) fn fit(&self, d: Date) -> Date {
        d.min(*self.range.end()).max(*self.range.start())
    }
}
