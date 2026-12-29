//! Names of pages in a row.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Corners, Icon, Id, Motion, Rect, Response, Sense, TextLayout, Ui, Vec2, Widget, rect, vec2,
};

use crate::numbers::steps;
use crate::scroll::Scroll;
use crate::util::{Text, fade, offer_hand, semibold, with};

/// Names of pages in a row, with a line that glides below the one that is open. They scroll when
/// there are too many.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::{Tabs, Widgets};
///
/// fn order(ui: &mut Ui, page: &mut usize, comments: usize) {
///     ui.add(Tabs::new(page).tab("Details").tab("Comments").icon(Icon::Mail).count(comments));
///     ui.label(["What was ordered", "What people say"][*page]);
/// }
/// ```
#[derive(Debug)]
#[must_use = "they only appear with `ui.add`"]
pub struct Tabs<'a> {
    selected: &'a mut usize,
    tabs: Vec<Tab<'a>>,
}

#[derive(Clone, Debug)]
pub(super) struct Tab<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    count: Option<usize>,
}

/// A tab as it is written, and where it is from the left end of the row.
struct Laid {
    label: Arc<TextLayout>,
    count: Option<Arc<TextLayout>>,
    x: f32,
    width: f32,
}

impl<'a> Tabs<'a> {
    const HEIGHT: f32 = 40.0;
    const PADDING: f32 = 14.0;
    /// Room for an icon.
    const ICON: f32 = 23.0;
    /// Between a label and the number behind it.
    const GAP: f32 = 6.0;

    /// The tab at `selected` is open. Add tabs with [`Tabs::tab`].
    pub fn new(selected: &'a mut usize) -> Self {
        Self { selected, tabs: Vec::new() }
    }

    /// Adds a tab.
    pub fn tab(mut self, label: impl Into<Text<'a>>) -> Self {
        self.tabs.push(Tab { label: label.into(), icon: None, count: None });
        self
    }

    /// Gives the last tab an icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        if let Some(tab) = self.tabs.last_mut() {
            tab.icon = Some(icon);
        }
        self
    }

    /// Puts a number on a plate behind the last tab, such as how many things wait there.
    pub fn count(mut self, count: usize) -> Self {
        if let Some(tab) = self.tabs.last_mut() {
            tab.count = Some(count);
        }
        self
    }

    fn lay_out(&self, ui: &mut Ui) -> Vec<Laid> {
        let style = semibold(ui.ctx.theme.body_size);
        let mut x = 0.0;
        let mut all = Vec::with_capacity(self.tabs.len());
        for tab in &self.tabs {
            let label = ui.layout_text(&tab.label, &style, None);
            let count = tab.count.map(|n| ui.layout_text(&n.to_string(), &semibold(11.0), None));
            let icon = if tab.icon.is_some() { Self::ICON } else { 0.0 };
            let plate = count.as_ref().map_or(0.0, |c| Self::GAP + plate_width(c));
            let width = icon + label.size.x + plate + 2.0 * Self::PADDING;
            all.push(Laid { label, count, x, width });
            x += width;
        }
        all
    }

    fn height(ui: &Ui) -> f32 {
        ui.ctx.theme.dense(Self::HEIGHT)
    }

    /// Shows all of them from a point on, and takes clicks and keys.
    fn show_row(&mut self, ui: &mut Ui, id: Id, start: Vec2, laid: &[Laid]) {
        let height = Self::height(ui);
        let place = |l: &Laid| rect(start.x + l.x, start.y, l.width, height);
        let mut hovered = None;
        for (i, l) in laid.iter().enumerate() {
            let own = id.with(i);
            let r = ui.interact(own, place(l), Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            if r.hovered {
                hovered = Some(i);
            }
            if r.clicked {
                *self.selected = i;
            }
            let way = if r.focused { steps(ui, [Key::Right, Key::Left]) } else { 0.0 };
            if way != 0.0 {
                let to = (i as f64 + way).clamp(0.0, (laid.len() - 1) as f64) as usize;
                *self.selected = to;
                ui.ctx.set_focus(Some(id.with(to)));
            }
        }
        for (i, (tab, l)) in self.tabs.iter().zip(laid).enumerate() {
            let on = i == *self.selected;
            tab.draw(ui, id.with(i), place(l), l, (on, hovered == Some(i)));
        }
        if let Some(open) = laid.get(*self.selected) {
            const THICK: f32 = 2.5;
            // From the start of the row, so that it does not lag behind while the row moves.
            let ends = vec2(open.x + Self::PADDING, open.width - 2.0 * Self::PADDING);
            let line = ui.ctx.animate_vec2(id.with("line"), ends, Motion::new(0.32, 0.86));
            let y = start.y + height - THICK;
            let place = rect(start.x + line.x, y, line.y.max(0.0), THICK);
            let accent = ui.ctx.theme.accent;
            ui.painter().fill(place, Corners::Capsule, accent);
        }
    }
}

impl Tab<'_> {
    fn draw(&self, ui: &mut Ui, id: Id, place: Rect, l: &Laid, (on, hovered): (bool, bool)) {
        let open = fade(ui.ctx, id.with("open"), on);
        let hover = fade(ui.ctx, id.with("hover"), hovered);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let ink = s.secondary().lerp(s.text(), open.max(hover));
        let y = place.center().y;
        let mut x = place.min.x + Tabs::PADDING;
        let corners = ui.ctx.theme.pill(vec2(18.0, 18.0));
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.icon(vec2(x + 8.0, y), 17.0, icon, ink.lerp(accent, open));
            x += Tabs::ICON;
        }
        painter.text(vec2(x, y - 0.5 * l.label.size.y), &l.label, ink);
        if let Some(count) = &l.count {
            x += l.label.size.x + Tabs::GAP;
            let plate = rect(x, y - 9.0, plate_width(count), 18.0);
            painter.fill(plate, corners, s.fill().lerp(accent, open));
            let ink = s.text().lerp(accent.contrasting(), open);
            painter.text_centered(plate, count, ink, 1.0);
        }
        ui.focus_ring(id, place.shrink(5.0), 8.0);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Tab, place, &*self.label).selected(on);
            match self.count {
                Some(n) => node.value(n.to_string()),
                None => node,
            }
        });
    }
}

/// Width of the plate below a number, which is round for a single digit.
fn plate_width(count: &TextLayout) -> f32 {
    (count.size.x + 11.0).max(18.0)
}

impl Widget for Tabs<'_> {
    /// The response is `changed` when the user opened another tab.
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name("tabs");
        let laid = self.lay_out(ui);
        let whole = laid.last().map_or(0.0, |l| l.x + l.width);
        let room = ui.available_width();
        let width = if ui.is_horizontal() { whole.min(room) } else { room };
        let height = Self::height(ui);
        let area = ui.allocate(vec2(width, height));
        let line = rect(area.min.x, area.max.y - 1.0, area.width(), 1.0);
        let color = ui.surface.separator();
        ui.painter().fill(line, Corners::Sharp, color);

        let before = *self.selected;
        ui.at(id.with("row"), area, |ui| {
            if whole <= width + 0.5 {
                return self.show_row(ui, id, area.min, &laid);
            }
            let scroll = Scroll::horizontal().width(width).height(height);
            // The open one comes into sight, whoever opened it.
            let shown = id.with("shown");
            if ui.ctx.try_get(shown) != Some(before) {
                ui.ctx.set(shown, before);
                if let Some(open) = laid.get(before) {
                    let middle = open.x + 0.5 * (open.width - width);
                    scroll.scroll_to(ui, vec2(middle.clamp(0.0, whole - width), 0.0));
                }
            }
            scroll.fade_sides(12.0, 12.0).show(ui, |ui| {
                let start = ui.allocate(vec2(whole, height)).min;
                self.show_row(ui, id, start, &laid);
            });
        });
        let changed = *self.selected != before;
        if changed {
            ui.ctx.request_repaint();
        }
        with(Response::idle(id, area), |r| r.changed = changed)
    }
}
