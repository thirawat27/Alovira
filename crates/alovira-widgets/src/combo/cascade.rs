//! A choice in steps.

use alovira_core::{Id, Response, Ui, rect, vec2};

use crate::popup::{MenuButton, MenuItem, close_shown};
use crate::scroll::Scroll;
use crate::util::Text;

/// A button that opens columns to choose from step by step, such as a province, a district in it, and a
/// subdistrict in that.
///
/// The choice is a path: the place in the first column, in the second, and so on. The code tells what comes
/// after a path, so that long lists are only made when they are needed.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Cascade;
///
/// fn area(ui: &mut Ui, path: &mut Vec<usize>) {
///     Cascade::new("Area", path).hint("Choose an area").show(ui, |path| match path {
///         [] => &["Bangkok", "Chiang Mai"][..],
///         [0] => &["Bang Rak", "Pathum Wan"],
///         [1] => &["Mueang", "Mae Rim"],
///         _ => &[],
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Cascade<'a> {
    name: Text<'a>,
    path: &'a mut Vec<usize>,
    hint: Text<'a>,
    width: f32,
}

/// The part of a path that exists, and its names.
fn known<'s, S: AsRef<str> + 's>(
    path: &[usize],
    options: &mut impl FnMut(&[usize]) -> &'s [S],
) -> Vec<&'s str> {
    let mut names = Vec::new();
    while let Some(i) = path.get(names.len()) {
        let Some(name) = options(&path[..names.len()]).get(*i) else { break };
        names.push(name.as_ref());
    }
    names
}

impl<'a> Cascade<'a> {
    /// A choice that is kept in `path`, which is empty while nothing is chosen.
    pub fn new(name: impl Into<Text<'a>>, path: &'a mut Vec<usize>) -> Self {
        Self { name: name.into(), path, hint: "".into(), width: 260.0 }
    }

    /// What stands on the button while nothing is chosen. Otherwise it is the name.
    pub fn hint(mut self, hint: impl Into<Text<'a>>) -> Self {
        self.hint = hint.into();
        self
    }

    /// Width of the button in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(80.0);
        self
    }

    /// Shows it. `options` returns what there is after a path, and nothing where the path ends. The response
    /// tells whether the choice changed. It also does while it is still on its way to the last column.
    pub fn show<'s, S: AsRef<str> + 's>(
        self,
        ui: &mut Ui,
        mut options: impl FnMut(&[usize]) -> &'s [S],
    ) -> Response {
        const COLUMN: f32 = 190.0;
        let id = ui.name(("cascade", &*self.name));
        let names = known(self.path, &mut options);
        let mut path = self.path[..names.len()].to_vec();
        let label = names.join(" / ");
        let hint = if self.hint.is_empty() { &*self.name } else { &*self.hint };
        let label = if label.is_empty() { hint.to_owned() } else { label };
        let depth = names.len() + usize::from(!options(&path).is_empty());
        // Where there is no room for all of them, the last ones are the ones to choose from.
        let fit = ((ui.ctx.safe_area().width() - 40.0) / COLUMN).max(1.0) as usize;
        let shown = depth.clamp(1, fit);
        let width = self.width.min(ui.available_width());
        let button = MenuButton::new(label).name(&*self.name).chevron().min_width(width);
        let button = button.menu_width((shown as f32 * COLUMN).max(width));
        let (mut r, chosen) = button.show_with_button(ui, |ui| {
            show_columns(ui, id, &path, depth.saturating_sub(shown)..depth, &mut options)
        });
        if let Some((column, i)) = chosen.flatten() {
            path.truncate(column);
            path.push(i);
            r.changed = path != *self.path;
            *self.path = path;
            ui.ctx.request_repaint();
        }
        r
    }
}

/// Shows some of the columns, and returns what was chosen in which one.
fn show_columns<'s, S: AsRef<str> + 's>(
    ui: &mut Ui,
    id: Id,
    path: &[usize],
    columns: std::ops::Range<usize>,
    options: &mut impl FnMut(&[usize]) -> &'s [S],
) -> Option<(usize, usize)> {
    const HEIGHT: f32 = 280.0;
    let area = ui.available();
    let wide = area.width() / columns.len().max(1) as f32;
    let row = ui.ctx.theme.dense(36.0);
    let first = columns.start;
    let most = columns.clone().map(|c| options(&path[..c]).len()).max().unwrap_or(0);
    let height = (most as f32 * row).clamp(row, HEIGHT);
    let mut chosen = None;
    for column in columns {
        let list = options(&path[..column]);
        let left = area.min.x + (column - first) as f32 * wide;
        let place = rect(left, area.min.y, wide - 4.0, height);
        // A list of its own for each path, or the next one would begin somewhere in the middle.
        let id = id.with((column, &path[..column]));
        ui.at(id, place, |ui| {
            ui.spacing = 0.0;
            Scroll::vertical().id(id).height(height).show_rows(ui, row, list.len(), |ui, rows| {
                for i in rows {
                    let mut next = path[..column].to_vec();
                    next.push(i);
                    let more = !options(&next).is_empty();
                    let on = path.get(column) == Some(&i);
                    let mut item = MenuItem::new(list[i].as_ref()).checked(on && !more).keep_open();
                    if more {
                        item = item.shortcut(if on { "\u{25CF} \u{203A}" } else { "\u{203A}" });
                    }
                    if ui.keyed(i, |ui| ui.add(item)).inner.clicked {
                        chosen = Some((column, i));
                        if !more {
                            close_shown(ui);
                        }
                    }
                }
            });
        });
        if column > first {
            let line = ui.surface.separator();
            ui.painter().fill(rect(left - 3.0, area.min.y, 1.0, height), 0.0, line);
        }
    }
    ui.allocate(vec2(area.width(), height));
    chosen
}

#[cfg(test)]
mod tests {
    use super::known;

    #[test]
    fn a_path_ends_where_nothing_is() {
        let mut options = |path: &[usize]| match path {
            [] => &["a", "b"][..],
            [0] => &["c"],
            _ => &[],
        };
        assert_eq!(known(&[0, 0, 5], &mut options), ["a", "c"]);
        assert_eq!(known(&[1, 0], &mut options), ["b"]);
        assert!(known(&[7], &mut options).is_empty());
    }
}
