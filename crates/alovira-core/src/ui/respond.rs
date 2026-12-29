//! Layouts that follow the room they have.

use super::{Direction, Length, Ui};
use crate::geometry::{Rect, vec2};

/// How wide a region is, in the three steps that layouts are made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Room {
    /// A phone, a small window or a side bar.
    Narrow,
    /// A tablet or half of a screen.
    Medium,
    /// A large window.
    Wide,
}

impl Room {
    /// Chooses one of three values.
    ///
    /// ```
    /// use alovira_core::Room;
    ///
    /// assert_eq!(Room::Narrow.pick(1, 2, 4), 1);
    /// assert_eq!(Room::Wide.pick(1, 2, 4), 4);
    /// ```
    pub fn pick<T>(self, narrow: T, medium: T, wide: T) -> T {
        match self {
            Self::Narrow => narrow,
            Self::Medium => medium,
            Self::Wide => wide,
        }
    }
}

/// The widths in points at which layouts change, in [`Theme::breakpoints`](crate::Theme::breakpoints).
///
/// ```
/// use alovira_core::{Breakpoints, Room, Theme};
///
/// let mut theme = Theme::default();
/// theme.breakpoints = Breakpoints::new(480.0, 800.0);
/// assert_eq!(theme.breakpoints.room(500.0), Room::Medium);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breakpoints {
    /// From here on a region is [`Room::Medium`]. What is less wide is [`Room::Narrow`].
    pub medium: f32,
    /// From here on it is [`Room::Wide`].
    pub wide: f32,
}

impl Default for Breakpoints {
    fn default() -> Self {
        Self::new(600.0, 960.0)
    }
}

impl Breakpoints {
    /// Changes at these widths.
    pub const fn new(medium: f32, wide: f32) -> Self {
        Self { medium, wide }
    }

    /// What a width is.
    pub fn room(&self, width: f32) -> Room {
        if width >= self.wide {
            Room::Wide
        } else if width >= self.medium {
            Room::Medium
        } else {
            Room::Narrow
        }
    }
}

/// How many tiles that are at least `least` wide stand side by side, and how wide they are.
fn tiles_in(room: f32, least: f32, gap: f32, count: usize) -> (usize, f32) {
    let least = if least.is_finite() { least.max(1.0) } else { room.max(1.0) };
    let fit = ((room + gap) / (least + gap).max(1.0) + 1e-3) as usize;
    let columns = fit.clamp(1, count.max(1));
    (columns, ((room - gap * (columns - 1) as f32) / columns as f32).max(0.0))
}

impl Ui<'_> {
    /// How wide this region is. It counts what the region has and not the window, so the same code
    /// also fits into a side bar or a dialog. For the window there is
    /// `ui.ctx.theme.breakpoints.room(ui.ctx.screen().width())`.
    ///
    /// ```
    /// use alovira_core::{Room, Ui};
    ///
    /// fn page(ui: &mut Ui) {
    ///     let space = ui.room().pick(12.0, 20.0, 32.0);
    ///     ui.padded(space, |ui| {
    ///         if ui.room() > Room::Narrow {
    ///             // What only fits into a larger window.
    ///         }
    ///     });
    /// }
    /// ```
    pub fn room(&self) -> Room {
        self.ctx.theme.breakpoints.room(self.available_width())
    }

    /// Places `count` things of the same width, [`Ui::spacing`] apart: as many side by side as fit when
    /// each is at least `least` points wide, and the others below. Together they fill the width. The code
    /// runs once for each of them.
    ///
    /// ```
    /// use alovira_core::Ui;
    ///
    /// fn photos(ui: &mut Ui, names: &[&str]) {
    ///     ui.tiles(180.0, names.len(), |ui, i| {
    ///         let style = ui.ctx.theme.body();
    ///         ui.text(names[i], &style, ui.surface.text());
    ///     });
    /// }
    /// ```
    pub fn tiles(&mut self, least: f32, count: usize, mut f: impl FnMut(&mut Ui, usize)) -> Rect {
        let id = self.name("tiles");
        let (area, gap) = (self.part(id), self.spacing);
        let (columns, width) = tiles_in(area.width(), least, gap, count);
        let (mut top, mut height) = (area.min.y, 0.0f32);
        for i in 0..count {
            let column = i % columns;
            if column == 0 && i > 0 {
                top += height + gap;
                height = 0.0;
            }
            let min = vec2(area.min.x + (width + gap) * column as f32, top);
            let cell = Rect::from_min_max(min, vec2(min.x + width, area.max.y.max(top)));
            // Each keeps its name when the number of columns changes, and so what it remembers.
            let ((), size) = self.nested(id.with(i), cell, Direction::Down, 0.0, |ui| f(ui, i));
            height = height.max(size.y);
        }
        self.take_part(id, vec2(area.width(), top + height - area.min.y))
    }

    /// Like [`Ui::columns`] where there is room, and below each other where the region is
    /// [`Room::Narrow`]. There each has all of the width.
    ///
    /// ```
    /// use alovira_core::{Length, Ui};
    ///
    /// fn letter(ui: &mut Ui) {
    ///     ui.stacking(&[Length::Fixed(220.0), Length::Fill(1.0)], |ui, i| match i {
    ///         0 => ui.space(8.0), // The sender.
    ///         _ => ui.space(8.0), // The letter.
    ///     });
    /// }
    /// ```
    pub fn stacking(&mut self, widths: &[Length], f: impl FnMut(&mut Ui, usize)) -> Rect {
        self.stacking_below(self.ctx.theme.breakpoints.medium, widths, f)
    }

    /// Like [`Ui::stacking`], with an own width in points below which they go below each other.
    pub fn stacking_below(
        &mut self,
        width: f32,
        widths: &[Length],
        f: impl FnMut(&mut Ui, usize),
    ) -> Rect {
        let id = self.name("stacking");
        if self.available_width() < width {
            self.divide(id, Direction::Down, &vec![Length::Fit; widths.len()], f)
        } else {
            self.divide(id, Direction::Right, widths, f)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{Context, Repaint, Viewport};
    use crate::text::TextEngine;

    /// Runs some frames at each of these widths, and returns what the last one placed.
    fn at_widths<T: Default>(widths: &[f32], mut f: impl FnMut(&mut Ui) -> T) -> Vec<T> {
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let mut time = 0.0;
        let mut show = |width: f32| {
            let mut got = T::default();
            for frame in 0..4 {
                time += 1.0 / 60.0;
                let out = ctx.run(Viewport::new(vec2(width, 300.0), 1.0), time, [], |ctx| {
                    Ui::root(ctx, |ui| {
                        ui.spacing = 10.0;
                        got = f(ui);
                    });
                });
                assert!(frame < 2 || out.repaint == Repaint::Wait, "it comes to rest");
            }
            got
        };
        widths.iter().map(|w| show(*w)).collect()
    }

    #[test]
    fn the_theme_says_what_is_wide() {
        let rooms = at_widths(&[599.0, 600.0, 960.0, 0.0], |ui| Some(ui.room()));
        let rooms: Vec<_> = rooms.into_iter().flatten().collect();
        assert_eq!(rooms, [Room::Narrow, Room::Medium, Room::Wide, Room::Narrow]);
        let own = at_widths(&[599.0], |ui| {
            ui.ctx.theme.breakpoints = Breakpoints::new(100.0, 500.0);
            // Half of it is a region with less room.
            let mut inner = None;
            ui.grid(2, 0.0, |ui, _| inner = Some(ui.room()));
            (Some(ui.room()), inner)
        });
        assert_eq!(own, [(Some(Room::Wide), Some(Room::Medium))]);
        assert_eq!(Breakpoints::default().room(f32::NAN), Room::Narrow);
    }

    #[test]
    fn tiles_fill_the_width() {
        let shown = at_widths(&[400.0, 210.0, 90.0, 2000.0], |ui| {
            let mut cells = Vec::new();
            let whole = ui.tiles(100.0, 5, |ui, i| {
                cells.push((ui.available().min, ui.available_width()));
                ui.allocate(vec2(10.0, if i == 0 { 40.0 } else { 20.0 }));
            });
            (cells, whole)
        });
        // Three are 120 wide, and four would need 430. The highest one makes room for its line.
        let (cells, whole) = &shown[0];
        assert_eq!(cells[3], (vec2(0.0, 50.0), cells[0].1));
        assert!((cells[0].1 - 380.0 / 3.0).abs() < 0.01);
        assert_eq!(whole.size(), vec2(400.0, 70.0));
        assert_eq!(shown[1].0[1].0, vec2(110.0, 0.0), "just enough for two");
        assert_eq!(shown[2].0[4], (vec2(0.0, 140.0), 90.0), "less than one still shows");
        assert!((shown[3].0[0].1 - 392.0).abs() < 0.01, "few of them fill a line");
    }

    #[test]
    fn odd_tiles_do_no_harm() {
        let whole = at_widths(&[400.0], |ui| ui.tiles(100.0, 0, |_, _| {}));
        assert_eq!(whole[0].size(), vec2(400.0, 0.0));
        for least in [f32::NAN, f32::INFINITY, -5.0, 0.0] {
            for (room, gap) in [(0.0, 10.0), (300.0, -4.0), (1e6, 0.0)] {
                let (columns, width) = tiles_in(room, least, gap, 7);
                assert!((1..=7).contains(&columns) && width.is_finite(), "{least} {room}");
            }
        }
    }

    #[test]
    fn columns_go_below_each_other() {
        let widths = [Length::Fixed(200.0), Length::Fill(1.0)];
        let places = at_widths(&[700.0, 500.0, 700.0], |ui| {
            let mut cells = Vec::new();
            ui.stacking(&widths, |ui, _| {
                cells.push((ui.id(), ui.available().min, ui.available_width()));
                ui.allocate(vec2(10.0, 30.0));
            });
            cells
        });
        assert_eq!((places[0][1].1, places[0][1].2), (vec2(210.0, 0.0), 490.0));
        assert_eq!((places[1][1].1, places[1][1].2), (vec2(0.0, 40.0), 500.0));
        assert_eq!(places[0], places[2]);
        assert_eq!(places[0][1].0, places[1][1].0, "what a column remembers stays");
        let own = at_widths(&[500.0], |ui| ui.stacking_below(300.0, &widths, |_, _| {}).size().x);
        assert_eq!(own, [500.0]);
    }
}
