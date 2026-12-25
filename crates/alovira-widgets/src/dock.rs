//! Panes with tabs that the user arranges by dragging.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::spring::SpringRect;
use alovira_core::{
    Corners, Cursor, Icon, Id, Motion, Order, Rect, Sense, TextStyle, Ui, Vec2, rect, vec2,
};

use crate::numbers::Asked;
use crate::split::KEY_STEP;
use crate::util::{Text, entered, fade, glass, line_steps, medium, on_glass};

/// An arrangement of tabs in panes. [`DockArea`] shows it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Dock<T> {
    /// One pane.
    Tabs {
        /// What is in it.
        tabs: Vec<T>,
        /// Index of the tab that is shown.
        active: usize,
    },
    /// Two arrangements next to each other.
    Split {
        /// The second one is below the first one, and not beside it.
        stacked: bool,
        /// Share of the first one, from 0 to 1.
        part: f32,
        /// Both of them.
        panes: Box<[Dock<T>; 2]>,
    },
}

impl<T> Default for Dock<T> {
    fn default() -> Self {
        Self::tabs([])
    }
}

/// Where a tab goes in a pane.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// Before the tab with this index.
    Among(usize),
    /// Into a pane of its own, before or after this one.
    Beside { stacked: bool, first: bool },
}

impl<T> Dock<T> {
    /// One pane with tabs, of which the first one is shown.
    pub fn tabs(tabs: impl IntoIterator<Item = T>) -> Self {
        Self::Tabs { tabs: tabs.into_iter().collect(), active: 0 }
    }

    /// Two arrangements side by side. `part` is the share of the left one, from 0 to 1.
    pub fn beside(part: f32, left: Self, right: Self) -> Self {
        Self::Split { stacked: false, part, panes: Box::new([left, right]) }
    }

    /// Two arrangements, one above the other. `part` is the share of the upper one, from 0 to 1.
    pub fn stacked(part: f32, upper: Self, lower: Self) -> Self {
        Self::Split { stacked: true, part, panes: Box::new([upper, lower]) }
    }

    /// Every tab.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut found = Vec::new();
        self.collect(&mut found);
        found.into_iter()
    }

    /// Writes the arrangement down, so that it can be stored. `name` gives every tab a name that
    /// stays the same in later versions of the program.
    ///
    /// ```
    /// use alovira_widgets::Dock;
    ///
    /// let dock = Dock::beside(0.3, Dock::tabs(["files"]), Dock::tabs(["editor", "log"]));
    /// let text = dock.to_text(|tab| tab.to_string());
    /// let again = Dock::from_text(&text, |name| {
    ///     ["files", "editor", "log"].into_iter().find(|tab| *tab == name)
    /// });
    /// assert_eq!(again, Some(dock));
    /// ```
    pub fn to_text(&self, name: impl Fn(&T) -> String) -> String {
        let mut out = String::new();
        self.write(&name, &mut out);
        out
    }

    fn write(&self, name: &impl Fn(&T) -> String, out: &mut String) {
        match self {
            Self::Tabs { tabs, active } => {
                out.push_str(&format!("tabs {} {active}\n", tabs.len()));
                for tab in tabs {
                    out.push_str(&name(tab).replace('\\', "\\\\").replace('\n', "\\n"));
                    out.push('\n');
                }
            }
            Self::Split { stacked, part, panes } => {
                let kind = if *stacked { "stacked" } else { "beside" };
                out.push_str(&format!("{kind} {part}\n"));
                panes.iter().for_each(|p| p.write(name, out));
            }
        }
    }

    /// Reads what [`Dock::to_text`] wrote. `find` returns the tab with a name. Tabs that it does
    /// not know are left out. Returns nothing when the text is damaged or no tab is left.
    pub fn from_text(text: &str, mut find: impl FnMut(&str) -> Option<T>) -> Option<Self> {
        let mut lines = text.split('\n');
        let mut dock = Self::read(&mut lines, &mut find, 0)?;
        dock.tidy();
        dock.iter().next()?;
        Some(dock)
    }

    fn read<'t>(
        lines: &mut impl Iterator<Item = &'t str>,
        find: &mut impl FnMut(&str) -> Option<T>,
        depth: u32,
    ) -> Option<Self> {
        let mut words = lines.next()?.trim_end().split(' ');
        let kind = words.next()?;
        if kind == "tabs" {
            let count: usize = words.next()?.parse().ok()?;
            let wanted: usize = words.next()?.parse().ok()?;
            let mut active = wanted;
            let mut tabs = Vec::new();
            for i in 0..count {
                let name = lines.next()?.trim_end_matches('\r');
                let mut chars = name.chars();
                let mut plain = String::with_capacity(name.len());
                while let Some(c) = chars.next() {
                    plain.push(match c {
                        '\\' if chars.next()? == 'n' => '\n',
                        c => c,
                    });
                }
                match find(&plain) {
                    Some(tab) => tabs.push(tab),
                    // Those behind it move up.
                    None if i < wanted => active -= 1,
                    None => {}
                }
            }
            active = active.min(tabs.len().saturating_sub(1));
            return Some(Self::Tabs { tabs, active });
        }
        let stacked = match kind {
            "stacked" => true,
            "beside" => false,
            _ => return None,
        };
        let part: f32 = words.next()?.parse().ok()?;
        // Deeper than any path to a pane.
        if !part.is_finite() || depth >= 60 {
            return None;
        }
        let mut pane = || Self::read(lines, find, depth + 1);
        let panes = Box::new([pane()?, pane()?]);
        Some(Self::Split { stacked, part: part.clamp(0.0, 1.0), panes })
    }

    fn collect<'t>(&'t self, found: &mut Vec<&'t T>) {
        match self {
            Self::Tabs { tabs, .. } => found.extend(tabs),
            Self::Split { panes, .. } => panes.iter().for_each(|p| p.collect(found)),
        }
    }

    /// Adds a tab to the first pane and shows it.
    pub fn add(&mut self, tab: T) {
        match self {
            Self::Tabs { tabs, active } => {
                *active = tabs.len();
                tabs.push(tab);
            }
            Self::Split { panes, .. } => panes[0].add(tab),
        }
    }

    /// The pane at the end of a path. A path starts as 1, and every step doubles it and adds 1 for
    /// the second half.
    fn pane(&mut self, path: u64) -> Option<&mut Self> {
        let mut at = self;
        for step in (0..path.checked_ilog2()?).rev() {
            let Self::Split { panes, .. } = at else { return None };
            at = &mut panes[(path >> step & 1) as usize];
        }
        Some(at)
    }

    /// Where the first tab is that is wanted, below the pane at `path`.
    fn find(&self, path: u64, wanted: &dyn Fn(&T) -> bool) -> Option<(u64, usize)> {
        match self {
            Self::Tabs { tabs, .. } => Some((path, tabs.iter().position(wanted)?)),
            Self::Split { panes, .. } => {
                let [a, b] = &**panes;
                a.find(2 * path, wanted).or_else(|| b.find(2 * path + 1, wanted))
            }
        }
    }

    fn take(&mut self, path: u64, index: usize) -> Option<T> {
        let Self::Tabs { tabs, active } = self.pane(path)? else { return None };
        let tab = (index < tabs.len()).then(|| tabs.remove(index))?;
        if index < *active || *active >= tabs.len() {
            *active = active.saturating_sub(1);
        }
        Some(tab)
    }

    fn put(&mut self, path: u64, spot: Spot, tab: T) {
        let Some(pane) = self.pane(path) else { return self.add(tab) };
        match spot {
            Spot::Among(index) => {
                if let Self::Tabs { tabs, active } = pane {
                    *active = index.min(tabs.len());
                    tabs.insert(*active, tab);
                }
            }
            Spot::Beside { stacked, first } => {
                let old = std::mem::take(pane);
                let new = Self::tabs([tab]);
                let panes = Box::new(if first { [new, old] } else { [old, new] });
                *pane = Self::Split { stacked, part: 0.5, panes };
            }
        }
    }

    /// Moves a tab from one pane to another.
    fn move_tab(&mut self, (from, index): (u64, usize), (to, mut spot): (u64, Spot)) {
        let Some(tab) = self.take(from, index) else { return };
        if let Spot::Among(i) = &mut spot
            && from == to
            && *i > index
        {
            *i -= 1;
        }
        self.put(to, spot, tab);
        self.tidy();
    }

    /// Removes panes with nothing in them.
    fn tidy(&mut self) {
        let Self::Split { panes, .. } = self else { return };
        panes.iter_mut().for_each(Self::tidy);
        let empty = |p: &Self| matches!(p, Self::Tabs { tabs, .. } if tabs.is_empty());
        if let Some(i) = panes.iter().position(empty) {
            *self = std::mem::take(&mut panes[1 - i]);
        }
    }
}

/// Shows a [`Dock`]: panes with tabs that the user drags to other places, and lines between them
/// that change their size.
///
/// A tab that is dropped near an edge of a pane gets a pane of its own there. What is in a tab
/// keeps its state when it moves, because a tab is known by its hash.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Dock, DockArea, Widgets};
///
/// #[derive(Hash)]
/// enum Tool {
///     Files,
///     Editor,
/// }
///
/// fn start() -> Dock<Tool> {
///     Dock::beside(0.3, Dock::tabs([Tool::Files]), Dock::tabs([Tool::Editor]))
/// }
///
/// fn tools(ui: &mut Ui, dock: &mut Dock<Tool>) {
///     let name = |t: &Tool| match t {
///         Tool::Files => "Files".into(),
///         Tool::Editor => "Editor".into(),
///     };
///     DockArea::new("tools").show(ui, dock, name, |ui, tool| match tool {
///         Tool::Files => _ = ui.label("main.rs"),
///         Tool::Editor => _ = ui.label("fn main() {}"),
///     });
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct DockArea {
    name: Id,
    closable: bool,
}

/// The tab that is dragged.
struct Carried {
    area: Id,
    /// The program may move it meanwhile, so its place is not enough.
    tab: Id,
    title: String,
}

/// A pane that was shown, for finding out where a tab is dropped.
struct Shown {
    path: u64,
    place: Rect,
    /// Middle of every tab.
    middles: Vec<f32>,
}

/// Goes through all panes. `'t` is how long the titles live.
struct Walk<'f, 't, T> {
    id: Id,
    closable: bool,
    title: &'f dyn Fn(&T) -> Text<'t>,
    content: &'f mut dyn FnMut(&mut Ui, &mut T),
    shown: Vec<Shown>,
    closed: Option<(u64, usize)>,
}

/// A tab in the head of its pane.
struct Tab<'a> {
    id: Id,
    /// What it is known by, wherever it is.
    key: Id,
    name: &'a str,
    place: Rect,
    active: bool,
    hover: f32,
}

impl DockArea {
    const HEAD: f32 = 36.0;
    const GAP: f32 = 8.0;
    /// Smallest size of a pane.
    const LEAST: f32 = 120.0;

    /// An area with a name that no other one in the region has.
    pub fn new(name: impl Hash) -> Self {
        Self { name: Id::new(name), closable: false }
    }

    /// Puts a cross on every tab.
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    /// Shows the panes in all the space that is left. `title` names a tab, and `content` shows
    /// what is in the visible ones. Returns a tab that was closed.
    pub fn show<'t, T: Hash>(
        self,
        ui: &mut Ui,
        dock: &mut Dock<T>,
        title: impl Fn(&T) -> Text<'t>,
        mut content: impl FnMut(&mut Ui, &mut T),
    ) -> Option<T> {
        let id = ui.name(("dock", self.name));
        let area = ui.allocate(ui.available().size());
        let (title, content) = (&title, &mut content);
        let (closable, shown) = (self.closable, Vec::new());
        let mut walk = Walk { id, closable, title, content, shown, closed: None };
        walk.show_node(ui, dock, 1, area);

        let Walk { shown, closed, .. } = walk;
        self.carry(ui, id, dock, area, &shown);
        let (path, index) = closed?;
        let closed = dock.take(path, index);
        dock.tidy();
        ui.ctx.request_repaint();
        closed
    }

    /// Shows where the dragged tab would go, and puts it there once it is let go.
    fn carry<T: Hash>(&self, ui: &mut Ui, id: Id, dock: &mut Dock<T>, area: Rect, shown: &[Shown]) {
        let mark = id.with("mark");
        let own = ui.ctx.dragged::<Carried>().filter(|c| c.area == id);
        let Some((from, title)) = own.map(|c| (c.tab, c.title.clone())) else {
            ui.ctx.take::<SpringRect>(mark);
            return;
        };
        let from = dock.find(1, &|t| Id::new(t) == from);
        let Some(from) = from.filter(|_| !ui.ctx.input.take_key(Key::Escape)) else {
            ui.ctx.cancel_drag();
            return;
        };
        let pointer = ui.ctx.input.pointer.unwrap_or(Vec2::ZERO);
        let target = shown.iter().find(|s| s.place.contains(pointer)).and_then(|s| {
            let (spot, place) = Self::spot(s, pointer);
            // A pane with one tab cannot be parted from itself.
            let alone = s.path == from.0 && s.middles.len() == 1;
            (!alone).then_some((s.path, spot, place))
        });
        if ui.ctx.take_drop::<Carried>(area).is_some() {
            if let Some((to, spot, _)) = target {
                dock.move_tab(from, (to, spot));
            }
            ui.ctx.request_repaint();
            return;
        }
        ui.ctx.set_cursor(if target.is_some() { Cursor::Grab } else { Cursor::Forbidden });
        if let Some((_, _, place)) = target {
            let mut r: SpringRect =
                ui.ctx.try_get(mark).unwrap_or(SpringRect::new(place.scale(0.9)));
            let motion = ui.ctx.motion(Motion::new(0.24, 0.9));
            if r.step(place, motion, motion, ui.ctx.dt()) {
                ui.ctx.request_repaint();
            }
            ui.ctx.set(mark, r);
            let (accent, r) = (ui.ctx.theme.accent, r.value().shrink(3.0));
            let corners = ui.ctx.theme.corners(12.0, r.size());
            let mut painter = ui.painter();
            painter.fill(r, corners, accent.alpha(0.18));
            painter.stroke(r, corners, 2.0, accent.alpha(0.7));
        } else {
            ui.ctx.take::<SpringRect>(mark);
        }

        let text = ui.layout_text(&title, &medium(13.0), None);
        let pill = Rect::from_min_size(pointer + vec2(10.0, 8.0), text.size + vec2(24.0, 14.0));
        let surface = on_glass(&ui.ctx.theme);
        ui.layer(Order::Tooltip, id.with("carried"), pill, surface, |ui| {
            let g = glass(
                pill,
                ui.ctx.theme.corners(Corners::Capsule, pill.size()),
                ui.ctx.theme.regular,
            );
            let s = ui.glass(id.with("plate"), g, true);
            ui.painter().text_centered(pill, &text, s.text(), 1.0);
        });
    }

    /// Where a tab goes that is dropped at a point in a pane, and the space it gets.
    fn spot(s: &Shown, p: Vec2) -> (Spot, Rect) {
        let r = s.place;
        if p.y < r.min.y + Self::HEAD {
            return (Spot::Among(s.middles.iter().filter(|x| p.x > **x).count()), r);
        }
        let at = vec2((p.x - r.min.x) / r.width(), (p.y - r.min.y) / r.height());
        // Distance to each edge, as a share of the pane.
        let edges = [
            (at.x, Spot::Beside { stacked: false, first: true }),
            (1.0 - at.x, Spot::Beside { stacked: false, first: false }),
            (at.y, Spot::Beside { stacked: true, first: true }),
            (1.0 - at.y, Spot::Beside { stacked: true, first: false }),
        ];
        let nearest = edges.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest.filter(|e| e.0 < 0.25) {
            Some((_, spot @ Spot::Beside { stacked, first })) => {
                let [a, b] = halves(r, stacked, 0.5, 0.0);
                (spot, if first { a } else { b })
            }
            _ => (Spot::Among(s.middles.len()), r),
        }
    }
}

impl<T: Hash> Walk<'_, '_, T> {
    fn show_node(&mut self, ui: &mut Ui, dock: &mut Dock<T>, path: u64, area: Rect) {
        match dock {
            Dock::Tabs { tabs, active } => self.show_pane(ui, (tabs, active), path, area),
            Dock::Split { stacked, part, panes } => {
                let line = self.id.with(("line", path));
                let [first, second] = divide(ui, line, area, *stacked, part);
                let [a, b] = &mut **panes;
                self.show_node(ui, a, 2 * path, first);
                self.show_node(ui, b, 2 * path + 1, second);
            }
        }
    }

    fn show_pane(
        &mut self,
        ui: &mut Ui,
        (tabs, active): (&mut [T], &mut usize),
        path: u64,
        place: Rect,
    ) {
        *active = (*active).min(tabs.len().saturating_sub(1));
        let (s, corners) = (ui.surface, ui.ctx.theme.corners(Corners::Smooth(14.0), place.size()));
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill().fade(0.5));
        painter.stroke(place, corners, 1.0, s.separator());

        let head = rect(place.min.x + 4.0, place.min.y, place.width() - 8.0, DockArea::HEAD);
        let middles = self.show_head(ui, (tabs, active), path, head);
        self.shown.push(Shown { path, place, middles });

        let Some(tab) = tabs.get_mut(*active) else { return };
        let inner = Rect::from_min_max(vec2(place.min.x, head.max.y), place.max).shrink(1.0);
        let area = inner.expand2(vec2(-9.0, -5.0));
        let id = self.id.with(("content", Id::new(&*tab)));
        ui.clipped(inner, |ui| ui.at(id, area, |ui| (self.content)(ui, tab)));
    }

    /// Shows the tabs of a pane. Returns the middle of each.
    fn show_head(
        &mut self,
        ui: &mut Ui,
        (tabs, active): (&[T], &mut usize),
        path: u64,
        head: Rect,
    ) -> Vec<f32> {
        let most = head.width() / tabs.len().max(1) as f32;
        let (mut x, mut middles) = (head.min.x, Vec::new());
        for (i, tab) in tabs.iter().enumerate() {
            let (key, name) = (Id::new(tab), (self.title)(tab));
            let wide = ui.layout_text(&name, &tab_style(), None).size.x + 24.0 + self.cross();
            let space = rect(x, head.min.y, wide.min(most), head.height());
            x = space.max.x;
            middles.push(space.center().x);
            let id = self.id.with(("tab", key));
            let place = space.expand2(vec2(-1.0, -4.0));
            let mut tab = Tab { id, key, name: &name, place, active: i == *active, hover: 0.0 };
            if self.use_tab(ui, &mut tab) {
                *active = i;
                ui.ctx.request_repaint();
            }
            self.draw_tab(ui, &tab);
            if self.closable && close_button(ui, &tab) {
                self.closed = Some((path, i));
            }
        }
        middles
    }

    /// Width of the cross on a tab.
    fn cross(&self) -> f32 {
        if self.closable { 20.0 } else { 0.0 }
    }

    /// Lets the user choose and drag a tab. Returns whether it was chosen.
    fn use_tab(&self, ui: &mut Ui, tab: &mut Tab) -> bool {
        let r = ui.interact(tab.id, tab.place, Sense::Drag);
        ui.focusable(&r);
        let chosen = (r.pressed && !ui.ctx.has_finger()) || r.clicked || entered(ui, &r);
        let far = ui.ctx.input.press_origin.distance(r.pointer.unwrap_or(Vec2::ZERO)) > 6.0;
        if r.held && far && ui.ctx.drag_source().is_none() {
            let carried = Carried { area: self.id, tab: tab.key, title: tab.name.to_owned() };
            ui.ctx.start_drag(tab.id, carried);
        }
        tab.active |= chosen;
        tab.hover = fade(ui.ctx, tab.id.with("hover"), r.hovered && !tab.active);
        chosen
    }

    fn draw_tab(&self, ui: &mut Ui, tab: &Tab) {
        let (s, place) = (ui.surface, tab.place);
        let (ink, fill) = match tab.active {
            true => (s.text(), s.strong_fill()),
            false => (s.secondary(), s.fill().fade(tab.hover)),
        };
        let room = (place.width() - 22.0 - self.cross()).max(6.0);
        let text = ui.layout_text(tab.name, &tab_style(), Some(room));
        let corners = |ui: &Ui, radius| ui.ctx.theme.corners(radius, place.size());
        let (outer, inner) = (corners(ui, 10.0), corners(ui, 6.5));
        let mut painter = ui.painter();
        painter.fill(place, outer, fill);
        let at = vec2(place.min.x + 11.0, place.center().y - text.size.y * 0.5);
        painter.text(at, &text, ink);
        ui.focus_ring(tab.id, place.shrink(3.5), inner);
        ui.describe(|| AccessNode::new(tab.id, Role::Tab, place, tab.name).selected(tab.active));
    }
}

fn tab_style() -> TextStyle {
    medium(13.0).max_lines(1)
}

/// Shows the cross on a tab. Returns whether it was clicked.
fn close_button(ui: &mut Ui, tab: &Tab) -> bool {
    let center = vec2(tab.place.max.x - 14.0, tab.place.center().y);
    let place = Rect::from_center_size(center, Vec2::splat(20.0));
    let r = ui.interact(tab.id.with("close"), place, Sense::Click);
    ui.focusable(&r);
    ui.focus_ring(r.id, place, Corners::Capsule);
    let hover = fade(ui.ctx, r.id, r.hovered);
    let s = ui.surface;
    let mut painter = ui.painter();
    painter.fill(place, Corners::Capsule, s.fill().fade(hover));
    painter.icon(center, 11.0, Icon::Close, s.secondary());
    let close = ui.ctx.theme.words.close;
    ui.describe(|| AccessNode::new(r.id, Role::Button, place, format!("{close} {}", tab.name)));
    r.clicked
}

/// Both parts of a rectangle, with a gap between them.
fn halves(r: Rect, stacked: bool, part: f32, gap: f32) -> [Rect; 2] {
    if stacked {
        let y = r.min.y + (r.height() - gap) * part;
        [
            Rect::from_min_max(r.min, vec2(r.max.x, y)),
            Rect::from_min_max(vec2(r.min.x, y + gap), r.max),
        ]
    } else {
        let x = r.min.x + (r.width() - gap) * part;
        [
            Rect::from_min_max(r.min, vec2(x, r.max.y)),
            Rect::from_min_max(vec2(x + gap, r.min.y), r.max),
        ]
    }
}

/// Divides an area in two and lets the user drag the line between them.
fn divide(ui: &mut Ui, id: Id, area: Rect, stacked: bool, part: &mut f32) -> [Rect; 2] {
    let along = |v: Vec2| if stacked { v.y } else { v.x };
    let total = (along(area.size()) - DockArea::GAP).max(1.0);
    // Both halves shrink alike when there is no room for their smallest size.
    let least = (DockArea::LEAST / total).min(0.5);
    let kept = if part.is_finite() { *part } else { 0.5 };
    let fit = |v: f32| v.clamp(least, 1.0 - least);

    let [a, b] = halves(area, stacked, fit(kept), DockArea::GAP);
    let line = if stacked {
        Rect::from_min_max(vec2(area.min.x, a.max.y), vec2(area.max.x, b.min.y))
    } else {
        Rect::from_min_max(vec2(a.max.x, area.min.y), vec2(b.min.x, area.max.y))
    };
    let r = ui.interact(id, line, Sense::Drag);
    ui.focusable(&r);
    let grab = id.with("grab");
    let mut now = fit(kept);
    if let Some(p) = r.pointer.filter(|_| r.held) {
        let at = (along(p) - along(area.min)) / total;
        if r.pressed {
            ui.ctx.set(grab, now - at);
        } else if along(r.delta) != 0.0 {
            now = fit(at + ui.ctx.get::<f32>(grab));
        }
    }
    let step = KEY_STEP / total;
    if r.focused {
        now = fit(now + line_steps(ui, stacked) * step);
    }
    now = fit(Asked::take(ui, id).apply(now.into(), step.into()) as f32);
    // A small window does not change the share that the user chose.
    if now != fit(kept) {
        *part = now;
        ui.ctx.request_repaint();
    }
    let strong = r.hovered || r.held;
    if strong {
        ui.ctx.set_cursor(if stacked { Cursor::ResizeVertical } else { Cursor::ResizeHorizontal });
    }
    let seen = fade(ui.ctx, id, strong || ui.ctx.shows_focus(id));
    let (across, accent) = (line.size(), ui.ctx.theme.accent);
    let size = if stacked { vec2(across.x.min(48.0), 3.0) } else { vec2(3.0, across.y.min(48.0)) };
    let grip = Rect::from_center_size(line.center(), size);
    ui.painter().fill(grip, Corners::Capsule, accent.fade(seen));
    let name = ui.ctx.theme.words.divider;
    ui.describe(|| {
        let node = AccessNode::new(id, Role::Slider, line, name);
        node.number(now.into(), least.into(), (1.0 - least).into(), step.into())
    });
    halves(area, stacked, now, DockArea::GAP)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock() -> Dock<char> {
        Dock::beside(
            0.5,
            Dock::tabs(['a', 'b']),
            Dock::stacked(0.5, Dock::tabs(['c']), Dock::tabs(['d'])),
        )
    }

    #[test]
    fn a_tab_that_leaves_an_empty_pane_takes_it_along() {
        let mut d = dock();
        d.move_tab((6, 0), (2, Spot::Among(1)));
        let left = Dock::Tabs { tabs: vec!['a', 'c', 'b'], active: 1 };
        assert_eq!(d, Dock::beside(0.5, left, Dock::tabs(['d'])));
    }

    #[test]
    fn a_tab_gets_a_pane_of_its_own() {
        let mut d = dock();
        d.move_tab((2, 0), (7, Spot::Beside { stacked: false, first: true }));
        let lower = Dock::beside(0.5, Dock::tabs(['a']), Dock::tabs(['d']));
        let right = Dock::stacked(0.5, Dock::tabs(['c']), lower);
        assert_eq!(d, Dock::beside(0.5, Dock::tabs(['b']), right));
        assert_eq!(d.iter().collect::<String>(), "bcad");
    }

    #[test]
    fn a_tab_moves_within_its_pane() {
        let mut d = Dock::tabs(['a', 'b', 'c']);
        d.move_tab((1, 0), (1, Spot::Among(2)));
        assert_eq!(d.iter().collect::<String>(), "bac");
        d.move_tab((1, 2), (1, Spot::Among(0)));
        assert_eq!(d, Dock::Tabs { tabs: vec!['c', 'b', 'a'], active: 0 });
    }

    #[test]
    fn nothing_gets_lost_when_all_tabs_leave() {
        let mut d = dock();
        for _ in 0..4 {
            // The first tab, wherever it is.
            let path =
                (0..4).map(|n| 1 << n).find(|p| matches!(d.pane(*p), Some(Dock::Tabs { .. })));
            assert!(d.take(path.expect("a pane"), 0).is_some());
            d.tidy();
        }
        assert_eq!(d, Dock::default());
        d.add('x');
        assert_eq!(d.iter().count(), 1);
    }

    #[test]
    fn paths_that_lead_nowhere_do_nothing() {
        let mut d = dock();
        for path in [0, 4, 24, u64::MAX] {
            assert!(d.pane(path).is_none());
            d.move_tab((path, 0), (2, Spot::Among(0)));
        }
        assert_eq!(d, dock());
    }
}
