//! Tools in named groups, on pages with a title each.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Motion, Rect, Sense, TextStyle, Ui, Widget, rect, vec2};

use crate::pages::Tabs;
use crate::popup::{close_shown, popover};
use crate::scroll::Scroll;
use crate::util::{Text, fade, medium, offer_hand, turning_arrow};

#[derive(Clone, Debug)]
struct Tool<'a, K> {
    key: K,
    icon: Icon,
    name: Text<'a>,
    /// Whether it stays down, for one that can.
    on: Option<bool>,
    disabled: bool,
    large: bool,
}

#[derive(Clone, Debug)]
struct Group<'a, K> {
    name: Text<'a>,
    tools: Vec<Tool<'a, K>>,
}

#[derive(Clone, Debug)]
struct Page<'a, K> {
    title: Text<'a>,
    groups: Vec<Group<'a, K>>,
}

/// Tools for a program with many of them: pages with titles, on which the tools stand in named
/// groups. Large tools have their name below the icon, and small ones stand in threes above each
/// other. Groups that find no room fold into a button that opens them, the last ones first.
///
/// Every tool has a key, which `show` returns when it was clicked.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::Ribbon;
///
/// #[derive(Clone, Copy)]
/// enum Do { Paste, Copy, Grid }
///
/// fn tools(ui: &mut Ui, page: &mut usize, grid: &mut bool, copied: bool) {
///     let ribbon = Ribbon::new("Tools", page)
///         .tab("Home")
///         .group("Clipboard")
///         .large(Do::Paste, Icon::Plus, "Paste")
///         .enabled(copied)
///         .small(Do::Copy, Icon::Copy, "Copy")
///         .tab("View")
///         .group("Show")
///         .large(Do::Grid, Icon::Eye, "Grid")
///         .on(*grid);
///     match ribbon.show(ui) {
///         Some(Do::Paste) => { /* Paste */ }
///         Some(Do::Copy) => { /* Copy */ }
///         Some(Do::Grid) => *grid = !*grid,
///         None => {}
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Ribbon<'a, K> {
    name: Text<'a>,
    selected: &'a mut usize,
    pages: Vec<Page<'a, K>>,
}

/// Height of a small tool.
const ROW: f32 = 26.0;
/// How many small tools stand above each other.
const ROWS: usize = 3;
/// Height of the name of a group.
const CAPTION: f32 = 18.0;
/// On both sides of the tools of a group.
const PAD: f32 = 8.0;
const LEAST_LARGE: f32 = 54.0;

/// Where a tool is in its group.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: f32,
    row: usize,
    width: f32,
}

impl<'a, K: Clone> Ribbon<'a, K> {
    /// A ribbon without tools, whose page at `selected` is open. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, selected: &'a mut usize) -> Self {
        Self { name: name.into(), selected, pages: Vec::new() }
    }

    /// Adds a page. A ribbon that has groups before the first one shows no titles for them.
    pub fn tab(mut self, title: impl Into<Text<'a>>) -> Self {
        self.pages.push(Page { title: title.into(), groups: Vec::new() });
        self
    }

    /// Adds a group to the last page. Its name stands below the tools.
    pub fn group(mut self, name: impl Into<Text<'a>>) -> Self {
        let group = Group { name: name.into(), tools: Vec::new() };
        self.last_page().groups.push(group);
        self
    }

    /// Adds a tool to the last group, with its name below a large icon.
    pub fn large(self, key: K, icon: Icon, name: impl Into<Text<'a>>) -> Self {
        self.tool(key, icon, name.into(), true)
    }

    /// Adds a tool to the last group, with its name beside a small icon.
    pub fn small(self, key: K, icon: Icon, name: impl Into<Text<'a>>) -> Self {
        self.tool(key, icon, name.into(), false)
    }

    /// The last tool stays down while it is on.
    pub fn on(mut self, on: bool) -> Self {
        if let Some(t) = self.last_tool() {
            t.on = Some(on);
        }
        self
    }

    /// Whether the last tool can be used.
    pub fn enabled(mut self, enabled: bool) -> Self {
        if let Some(t) = self.last_tool() {
            t.disabled = !enabled;
        }
        self
    }

    fn last_page(&mut self) -> &mut Page<'a, K> {
        if self.pages.is_empty() {
            self.pages.push(Page { title: "".into(), groups: Vec::new() });
        }
        self.pages.last_mut().expect("there is one")
    }

    fn last_tool(&mut self) -> Option<&mut Tool<'a, K>> {
        self.pages.last_mut()?.groups.last_mut()?.tools.last_mut()
    }

    fn tool(mut self, key: K, icon: Icon, name: Text<'a>, large: bool) -> Self {
        let groups = &mut self.last_page().groups;
        if groups.is_empty() {
            groups.push(Group { name: "".into(), tools: Vec::new() });
        }
        let group = groups.last_mut().expect("there is one");
        group.tools.push(Tool { key, icon, name, on: None, disabled: false, large });
        self
    }

    /// Shows the open page. Returns the key of the tool that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<K> {
        let id = ui.name(("ribbon", &*self.name));
        let titled = self.pages.iter().any(|p| !p.title.is_empty());
        let width = ui.available_width();
        let top = ui.cursor();
        let clicked = ui.at(id, rect(top.x, top.y, width, ui.available_height()), |ui| {
            ui.spacing = 6.0;
            if titled {
                let titles = Tabs::new(self.selected);
                let titles = self.pages.iter().fold(titles, |t, p| t.tab(&*p.title));
                titles.show(ui);
            }
            let open = (*self.selected).min(self.pages.len().saturating_sub(1));
            let height = ROWS as f32 * ROW + CAPTION + 2.0 * PAD;
            let place = ui.allocate(vec2(width, height));
            ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.name));
            let clicked = self.pages.get(open).and_then(|p| p.show(ui, id.with(open), place));
            (clicked, place.max.y)
        });
        let (clicked, bottom) = clicked.inner;
        ui.allocate(vec2(width, bottom - top.y));
        clicked
    }
}

impl<K: Clone> Page<'_, K> {
    fn show(&self, ui: &mut Ui, id: Id, place: Rect) -> Option<K> {
        let fill = ui.surface.fill().fade(0.55);
        let corners = ui.ctx.theme.corners(Corners::Smooth(14.0), place.size());
        ui.painter().fill(place, corners, fill);
        let laid: Vec<_> = self.groups.iter().map(|g| g.lay_out(ui)).collect();
        let folded: Vec<_> = self.groups.iter().map(|g| g.folded_width(ui)).collect();
        let open: Vec<_> = laid.iter().map(|(_, width)| *width).collect();
        let opened = open_groups(&open, &folded, place.width());
        let widths: Vec<_> =
            (0..open.len()).map(|i| if opened[i] { open[i] } else { folded[i] }).collect();
        let wide: f32 = widths.iter().sum();

        let all = |ui: &mut Ui, start: Rect| {
            let (mut clicked, mut x) = (None, start.min.x);
            for (i, group) in self.groups.iter().enumerate() {
                let own = id.with(i);
                let spot = rect(x, place.min.y, widths[i], place.height());
                let chosen = if opened[i] {
                    group.show(ui, own, spot, &laid[i].0)
                } else {
                    group.show_folded(ui, own, spot, &laid[i])
                };
                clicked = clicked.or(chosen);
                x += widths[i];
                if i + 1 < self.groups.len() {
                    let line = rect(x - 0.5, place.min.y + 12.0, 1.0, place.height() - 24.0);
                    let ink = ui.surface.separator();
                    ui.painter().fill(line, Corners::Sharp, ink);
                }
            }
            clicked
        };
        if wide <= place.width() + 0.5 {
            return all(ui, place);
        }
        // Even folded they are too many.
        ui.at(id.with("row"), place, |ui| {
            let scroll = Scroll::horizontal().width(place.width()).height(place.height());
            scroll.fade_sides(12.0, 12.0).show(ui, |ui| {
                let start = ui.allocate(vec2(wide, place.height()));
                all(ui, start)
            })
        })
        .inner
    }
}

/// Which groups are open. The last ones fold first, unless a group is even wider then.
fn open_groups(open: &[f32], folded: &[f32], room: f32) -> Vec<bool> {
    let mut wide: f32 = open.iter().sum();
    let mut opened = vec![true; open.len()];
    for i in (0..open.len()).rev() {
        if wide > room + 0.5 && folded[i] < open[i] {
            wide += folded[i] - open[i];
            opened[i] = false;
        }
    }
    opened
}

fn caption() -> TextStyle {
    medium(11.0).max_lines(1)
}

impl<K: Clone> Group<'_, K> {
    /// Where the tools are, and how wide the group is.
    fn lay_out(&self, ui: &mut Ui) -> (Vec<Spot>, f32) {
        let style = medium(ui.ctx.theme.body_size - 1.5);
        let sizes: Vec<_> = self
            .tools
            .iter()
            .map(|t| (t.large, ui.layout_text(&t.name, &style, None).size.x))
            .collect();
        let (mut spots, end) = columns(&sizes);
        let tools = end + 2.0 * PAD;
        let name = ui.layout_text(&self.name, &caption(), None).size.x;
        let width = tools.max(name + 2.0 * PAD + 4.0);
        // Few tools stand in the middle above a long name.
        for spot in &mut spots {
            spot.x += PAD + 0.5 * (width - tools);
        }
        (spots, width)
    }

    fn folded_width(&self, ui: &mut Ui) -> f32 {
        let name = ui.layout_text(&self.name, &medium(ui.ctx.theme.body_size - 1.5), None);
        (name.size.x + 12.0).max(LEAST_LARGE) + 2.0 * PAD
    }

    fn show(&self, ui: &mut Ui, id: Id, place: Rect, spots: &[Spot]) -> Option<K> {
        ui.describe(|| AccessNode::new(id, Role::Group, place, &*self.name));
        let mut clicked = None;
        for (i, (tool, spot)) in self.tools.iter().zip(spots).enumerate() {
            let rows = if tool.large { ROWS } else { 1 };
            let y = place.min.y + PAD + spot.row as f32 * ROW;
            let at = rect(place.min.x + spot.x, y, spot.width, rows as f32 * ROW);
            if ui.enabled(!tool.disabled, |ui| tool.show(ui, id.with(("tool", i)), at)) {
                clicked = Some(tool.key.clone());
            }
        }
        let name = ui.layout_text(&self.name, &caption(), Some(place.width() - 4.0));
        let row = rect(place.min.x, place.max.y - CAPTION - 4.0, place.width(), CAPTION);
        let ink = ui.surface.secondary();
        ui.painter().text_centered(row, &name, ink, 1.0);
        clicked
    }

    /// A button that shows the group in a bubble.
    fn show_folded(
        &self,
        ui: &mut Ui,
        id: Id,
        place: Rect,
        (spots, width): &(Vec<Spot>, f32),
    ) -> Option<K> {
        let own = id.with("folded");
        let r = ui.interact(own, place.expand2(vec2(-PAD, -PAD)), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let open = ui.ctx.is_open(own.with("popover"));
        let lit = fade(ui.ctx, own.with("hover"), r.hovered || open);
        let s = ui.surface;
        let corners = ui.ctx.theme.corners(Corners::Smooth(9.0), r.rect.size());
        ui.painter().fill(r.rect, corners, s.fill().fade(lit));
        let icon = self.tools.first().map_or(Icon::More, |t| t.icon);
        let style = medium(ui.ctx.theme.body_size - 1.5);
        let name = ui.layout_text(&self.name, &style, None);
        let (center, top) = (r.rect.center().x, r.rect.min.y);
        let mut painter = ui.painter();
        painter.icon(vec2(center, top + 24.0), 24.0, icon, s.text());
        painter.text(vec2(center - 0.5 * name.size.x, top + 42.0), &name, s.text());
        let turned = fade(ui.ctx, own.with("turned"), open);
        let arrow = vec2(center, r.rect.max.y - 14.0);
        turning_arrow(&mut ui.painter(), arrow, 1.0 - 2.0 * turned, (4.0, 1.8), s.secondary());
        ui.focus_ring(own, r.rect, corners);
        ui.describe(|| AccessNode::new(own, Role::Button, r.rect, &*self.name).expanded(open));
        popover(ui, &r, width + 32.0, |ui| {
            let place = ui.allocate(vec2(*width, ROWS as f32 * ROW + CAPTION + 2.0 * PAD));
            let clicked = self.show(ui, id.with("inside"), place, spots);
            if clicked.is_some() {
                close_shown(ui);
            }
            clicked
        })
        .flatten()
    }
}

/// Puts tools side by side. Small ones that follow each other share a column. Each is large or
/// not, and has a name of some width. Returns where the last one ends as well.
fn columns(tools: &[(bool, f32)]) -> (Vec<Spot>, f32) {
    let (mut spots, mut x) = (Vec::with_capacity(tools.len()), 0.0);
    for run in tools.chunk_by(|a, b| !a.0 && !b.0) {
        for column in run.chunks(ROWS) {
            let (large, _) = column[0];
            let name = column.iter().map(|t| t.1).fold(0.0, f32::max);
            let width = if large { (name + 14.0).max(LEAST_LARGE) } else { name + ROW + 10.0 };
            spots.extend((0..column.len()).map(|row| Spot { x, row, width }));
            x += width;
        }
    }
    (spots, x)
}

impl<K> Tool<'_, K> {
    /// Draws it, and returns whether it was clicked.
    fn show(&self, ui: &mut Ui, id: Id, spot: Rect) -> bool {
        let r = ui.interact(id, spot, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let lit = fade(ui.ctx, id.with("on"), self.on == Some(true));
        let held = ui.ctx.animate(id.with("held"), if r.held { 1.0 } else { 0.0 }, Motion::SNAP);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let plate = spot.shrink(1.0);
        let corners = ui.ctx.theme.corners(Corners::Smooth(8.0), plate.size());
        let fill = s.fill().fade(hover * (1.0 + 0.4 * held)).lerp(accent.alpha(0.22), lit);
        let ink = s.text().fade(if self.disabled { 0.4 } else { 1.0 });
        ui.painter().fill(plate, corners, fill);
        let label = ui.layout_text(&self.name, &medium(ui.ctx.theme.body_size - 1.5), None);
        let center = spot.center();
        let mut painter = ui.painter();
        if self.large {
            painter.icon(vec2(center.x, spot.min.y + 28.0), 27.0, self.icon, ink);
            let y = spot.max.y - 7.0 - label.size.y;
            painter.text(vec2(center.x - 0.5 * label.size.x, y), &label, ink);
        } else {
            painter.icon(vec2(spot.min.x + 0.5 * ROW + 1.0, center.y), 16.0, self.icon, ink);
            let y = center.y - 0.5 * label.size.y;
            painter.text(vec2(spot.min.x + ROW + 2.0, y), &label, ink);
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
    use super::*;

    #[test]
    fn small_tools_stand_in_threes() {
        let small = (false, 20.0);
        let (spots, end) = columns(&[(true, 10.0), small, small, small, small, (true, 90.0)]);
        let places: Vec<_> = spots.iter().map(|s| (s.x, s.row)).collect();
        let (a, b) = (LEAST_LARGE, LEAST_LARGE + 56.0);
        assert_eq!(places, [(0.0, 0), (a, 0), (a, 1), (a, 2), (b, 0), (b + 56.0, 0)]);
        assert_eq!(end, b + 56.0 + 104.0);
        assert_eq!(columns(&[]), (vec![], 0.0));
    }

    #[test]
    fn the_last_groups_fold_first() {
        let (open, folded) = ([200.0, 100.0, 150.0], [60.0; 3]);
        let opened = |room| open_groups(&open, &folded, room);
        assert_eq!(opened(450.0), [true; 3]);
        assert_eq!(opened(449.0), [true, true, false]);
        assert_eq!(opened(330.0), [true, false, false]);
        assert_eq!(opened(10.0), [false; 3]);
        assert_eq!(open_groups(&[80.0, 50.0], &[60.0; 2], 100.0), [false, true]);
    }
}
