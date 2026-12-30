//! Buttons in a bar, of which those without room are in a menu.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Rect, Sense, Ui, rect, vec2};

use crate::popup::{MenuButton, MenuItem};
use crate::tooltip::tooltip;
use crate::util::{Text, fade, medium, offer_hand};

#[derive(Clone, Debug)]
struct Tool<'a> {
    icon: Icon,
    name: Text<'a>,
    /// Whether it stays down, for one that can.
    on: Option<bool>,
    labeled: bool,
    disabled: bool,
    /// A line stands before it.
    line: bool,
}

/// The tools of a window side by side. Those that find no room go into a menu at the end.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::Toolbar;
///
/// fn tools(ui: &mut Ui, grid: &mut bool, changed: bool) {
///     let bar = Toolbar::new("Tools")
///         .item(Icon::Undo, "Undo")
///         .enabled(changed)
///         .separator()
///         .item(Icon::Plus, "New")
///         .labeled()
///         .item(Icon::Eye, "Grid")
///         .on(*grid);
///     match bar.show(ui) {
///         Some(0) => { /* Undo */ }
///         Some(2) => *grid = !*grid,
///         _ => {}
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct Toolbar<'a> {
    name: Text<'a>,
    tools: Vec<Tool<'a>>,
    line: bool,
}

impl<'a> Toolbar<'a> {
    const LINE: f32 = 13.0;

    /// A bar without tools. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), tools: Vec::new(), line: false }
    }

    /// Adds a tool. Its name shows when the pointer rests on it.
    pub fn item(mut self, icon: Icon, name: impl Into<Text<'a>>) -> Self {
        let line = std::mem::take(&mut self.line) && !self.tools.is_empty();
        let name = name.into();
        self.tools.push(Tool { icon, name, on: None, labeled: false, disabled: false, line });
        self
    }

    /// Writes the name of the last tool beside its icon.
    pub fn labeled(mut self) -> Self {
        if let Some(t) = self.tools.last_mut() {
            t.labeled = true;
        }
        self
    }

    /// The last tool stays down while it is on.
    pub fn on(mut self, on: bool) -> Self {
        if let Some(t) = self.tools.last_mut() {
            t.on = Some(on);
        }
        self
    }

    /// Whether the last tool can be used.
    pub fn enabled(mut self, enabled: bool) -> Self {
        if let Some(t) = self.tools.last_mut() {
            t.disabled = !enabled;
        }
        self
    }

    /// Puts a line between the last tool and the next one.
    pub fn separator(mut self) -> Self {
        self.line = true;
        self
    }

    /// Shows the tools. Returns the index of the one that was clicked, without counting lines.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let id = ui.name(("toolbar", &*self.name));
        let height = ui.ctx.theme.control_height;
        let widths: Vec<f32> = self.tools.iter().map(|t| t.width(ui, height)).collect();
        let place = ui.allocate(vec2(ui.available_width(), height));
        ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.name));
        let shown = fitting(&widths, place.width(), height);
        let mut clicked = None;
        let mut x = place.min.x;
        for (i, (tool, width)) in self.tools.iter().zip(&widths).enumerate().take(shown) {
            if tool.line {
                let line = ui.surface.separator();
                let at = rect(x + 6.0, place.min.y + 7.0, 1.0, height - 14.0);
                ui.painter().fill(at, 0.0, line);
            }
            let left = if tool.line { Self::LINE } else { 0.0 };
            let spot = rect(x + left, place.min.y, width - left, height);
            if ui.enabled(!tool.disabled, |ui| tool.show(ui, id.with(i), spot)) {
                clicked = Some(i);
            }
            x += width;
        }
        if shown < self.tools.len() {
            let spot = rect(place.max.x - height, place.min.y, height, height);
            let rest = self.tools.iter().enumerate().skip(shown);
            let chosen = ui.at(id.with("more"), spot, |ui| {
                MenuButton::icon_only(Icon::More).show(ui, |ui| {
                    let mut chosen = None;
                    for (i, t) in rest {
                        let item = MenuItem::new(&*t.name).icon(t.icon).checked(t.on == Some(true));
                        if ui.enabled(!t.disabled, |ui| ui.add(item)).clicked {
                            chosen = Some(i);
                        }
                    }
                    chosen
                })
            });
            clicked = clicked.or(chosen.inner.flatten());
        }
        clicked
    }
}

/// How many of the tools are in the bar. Where some are missing, `more` is kept free for the menu.
fn fitting(widths: &[f32], room: f32, more: f32) -> usize {
    if widths.iter().sum::<f32>() <= room + 0.5 {
        return widths.len();
    }
    let mut left = room - more;
    widths
        .iter()
        .take_while(|w| {
            left -= **w;
            left >= 0.0
        })
        .count()
}

impl Tool<'_> {
    /// Its width together with the line before it.
    fn width(&self, ui: &mut Ui, height: f32) -> f32 {
        let line = if self.line { Toolbar::LINE } else { 0.0 };
        if !self.labeled {
            return line + height;
        }
        let style = medium(ui.ctx.theme.body_size - 1.0);
        line + height + ui.layout_text(&self.name, &style, None).size.x + 8.0
    }

    /// Draws it, and returns whether it was clicked.
    fn show(&self, ui: &mut Ui, id: Id, spot: Rect) -> bool {
        let r = ui.interact(id, spot, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let lit = fade(ui.ctx, id.with("on"), self.on == Some(true));
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let plate = spot.shrink(1.5);
        let corners = ui.ctx.theme.corners(Corners::Smooth(9.0), plate.size());
        let fill = s.fill().fade(hover).lerp(accent.alpha(0.22), lit);
        let faint = if self.disabled { 0.4 } else { 1.0 };
        let ink = s.text().fade(faint);
        let half = 0.5 * spot.height();
        let mut painter = ui.painter();
        painter.fill(plate, corners, fill);
        painter.icon(vec2(spot.min.x + half, spot.center().y), 18.0, self.icon, ink);
        if self.labeled {
            let style = medium(ui.ctx.theme.body_size - 1.0);
            let label = ui.layout_text(&self.name, &style, None);
            let y = spot.center().y - 0.5 * label.size.y;
            ui.painter().text(vec2(spot.min.x + 2.0 * half - 2.0, y), &label, ink);
        } else {
            tooltip(ui, &r, &self.name);
        }
        ui.focus_ring(id, plate, corners);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Button, spot, &*self.name).disabled(self.disabled);
            match self.on {
                Some(on) => node.toggled(on),
                None => node,
            }
        });
        r.clicked
    }
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn the_menu_only_takes_room_when_it_is_needed() {
        assert_eq!(fitting(&[30.0; 4], 120.0, 30.0), 4);
        assert_eq!(fitting(&[30.0; 4], 119.0, 30.0), 2);
        assert_eq!(fitting(&[30.0; 4], 10.0, 30.0), 0);
        assert_eq!(fitting(&[], 0.0, 30.0), 0);
    }
}
