//! Things that lie in each other, such as files in folders.

use std::hash::Hash;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::{Input, Key};
use alovira_core::{Context, Corners, Icon, Id, Rect, Response, Sense, Ui, Vec2, rect, vec2};

use crate::palette::scroll_to_row;
use crate::scroll::Scroll;
use crate::util::{Text, fade, medium, turning_arrow};

/// A list of things that lie in each other. Only the visible rows are drawn, so it can have any
/// number of them.
///
/// The arrow keys go up and down, and open and close what has something in it. A double click or
/// Enter does the same, and opens what has nothing in it.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::Tree;
///
/// fn files(ui: &mut Ui, selected: &mut Option<&'static str>) {
///     let opened = Tree::new("Files").show(ui, selected, |t| {
///         t.branch("src", Icon::Folder, "src", |t| {
///             t.leaf("src/main.rs", Icon::Code, "main.rs");
///         });
///         t.leaf("README.md", Icon::Document, "README.md");
///     });
///     if let Some(path) = opened {
///         println!("{path}");
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a tree only appears with `show`"]
pub struct Tree<'a> {
    name: Text<'a>,
    height: Option<f32>,
    open: bool,
}

struct Row<'a, K> {
    key: K,
    id: Id,
    icon: Icon,
    label: Text<'a>,
    depth: usize,
    /// Whether it is open, for one that can have something in it.
    open: Option<bool>,
}

/// Takes what lies in a [`Tree`].
pub struct TreeRows<'a, 'c, K> {
    ctx: &'c mut Context,
    id: Id,
    depth: usize,
    open_at_first: bool,
    rows: Vec<Row<'a, K>>,
}

impl<'a, K: Hash> TreeRows<'a, '_, K> {
    /// Adds something with nothing in it. No other key in the tree may be the same.
    pub fn leaf(&mut self, key: K, icon: Icon, label: impl Into<Text<'a>>) {
        self.add(key, icon, label.into(), None);
    }

    /// Adds something that opens and closes. `content` only runs while it is open.
    pub fn branch(
        &mut self,
        key: K,
        icon: Icon,
        label: impl Into<Text<'a>>,
        content: impl FnOnce(&mut Self),
    ) {
        let id = self.id.with(&key);
        let open = self.ctx.try_get(id).unwrap_or(self.open_at_first);
        // Kept as long as the tree is shown, also while it is scrolled out of sight.
        self.ctx.set(id, open);
        self.add(key, icon, label.into(), Some(open));
        if open {
            self.depth += 1;
            content(self);
            self.depth -= 1;
        }
    }

    fn add(&mut self, key: K, icon: Icon, label: Text<'a>, open: Option<bool>) {
        let id = self.id.with(&key);
        self.rows.push(Row { key, id, icon, label, depth: self.depth, open });
    }
}

impl<'a> Tree<'a> {
    const ROW: f32 = 30.0;
    const STEP: f32 = 18.0;
    /// Width of the arrow that opens a row.
    const ARROW: f32 = 24.0;

    /// A tree. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), height: None, open: false }
    }

    /// Height in points. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Opens everything at first.
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }

    /// Shows what `content` adds. Returns the key of a leaf that was opened.
    pub fn show<'t, K: Hash + PartialEq + Clone>(
        self,
        ui: &mut Ui,
        selected: &mut Option<K>,
        content: impl FnOnce(&mut TreeRows<'t, '_, K>),
    ) -> Option<K> {
        self.show_with_click(ui, selected, content).0
    }

    /// The same, and whether a leaf was clicked.
    pub(crate) fn show_with_click<'t, K: Hash + PartialEq + Clone>(
        self,
        ui: &mut Ui,
        selected: &mut Option<K>,
        content: impl FnOnce(&mut TreeRows<'t, '_, K>),
    ) -> (Option<K>, bool) {
        let mut on_leaf = false;
        let id = ui.name(("tree", &*self.name));
        let tall = ui.ctx.theme.dense(Self::ROW);
        let height = self.height.unwrap_or(ui.available_height()).max(tall);
        let area = ui.allocate(vec2(ui.available_width(), height));
        // As many as last time, so that a long list does not move while it grows.
        let known = id.with("known");
        let count: usize = ui.ctx.get(known);
        let mut collected = TreeRows {
            ctx: &mut *ui.ctx,
            id: id.with("item"),
            depth: 0,
            open_at_first: self.open,
            rows: Vec::with_capacity(count),
        };
        content(&mut collected);
        let rows = collected.rows;
        ui.ctx.set(known, rows.len());
        ui.describe(|| AccessNode::new(id, Role::Tree, area, &*self.name));
        let since = ui.ctx.described();
        let places = if ui.ctx.accessibility() { places(&rows) } else { Vec::new() };

        let r = ui.interact(id, area, Sense::Click);
        ui.focusable(&r);
        let at = |s: &Option<K>| s.as_ref().and_then(|k| rows.iter().position(|r| r.key == *k));
        let before = at(selected);
        let mut opened = use_keys(ui, &r, &rows, selected, before, height);

        ui.at(id, area, |ui| {
            ui.spacing = 0.0;
            let scroll = Scroll::vertical().id("rows").height(height);
            let now = at(selected);
            if now != before
                && let Some(row) = now
            {
                scroll_to_row(ui, &scroll, (row, tall, 0.0), height);
            }
            scroll.show_rows(ui, tall, rows.len(), |ui, visible| {
                for i in visible {
                    let row = &rows[i];
                    let chosen = selected.as_ref() == Some(&row.key);
                    let clicked = show_row(ui, row, chosen);
                    if let (Some(n), Some(place)) =
                        (ui.ctx.described_since(since).last_mut(), places.get(i))
                    {
                        n.place = Some(*place);
                    }
                    if clicked.is_some() {
                        *selected = Some(row.key.clone());
                        ui.ctx.set_focus(Some(id));
                        ui.ctx.request_repaint();
                    }
                    on_leaf |= clicked.is_some() && row.open.is_none();
                    if clicked == Some(true) {
                        opened = open(ui.ctx, row).or(opened.take());
                    }
                }
            });
        });
        ui.focus_ring(id, area.shrink(3.5), 8.5);
        ui.ctx.describe_parts(since, id);
        (opened, on_leaf)
    }
}

/// Which one of how many each row is among those that lie in the same branch, for screen readers.
fn places<K>(rows: &[Row<K>]) -> Vec<(usize, usize)> {
    let mut places = vec![(0, 0); rows.len()];
    // The rows so far of each branch that is not over.
    let mut open: Vec<Vec<usize>> = Vec::new();
    let mut end = |branch: Vec<usize>| {
        for (i, row) in branch.iter().enumerate() {
            places[*row] = (i + 1, branch.len());
        }
    };
    for (i, row) in rows.iter().enumerate() {
        open.drain((row.depth + 1).min(open.len())..).for_each(&mut end);
        open.resize_with(row.depth + 1, Vec::new);
        open[row.depth].push(i);
    }
    open.into_iter().for_each(end);
    places
}

/// Opens or closes a branch. Returns the key of a leaf.
fn open<K: Clone>(ctx: &mut Context, row: &Row<K>) -> Option<K> {
    let Some(open) = row.open else { return Some(row.key.clone()) };
    ctx.set(row.id, !open);
    ctx.request_repaint();
    None
}

/// The row that the keys go to. A page has some rows.
fn step(input: &mut Input, mut at: Option<usize>, last: usize, page: usize) -> Option<usize> {
    type Step = fn(usize, usize) -> usize;
    let keys: [(Key, Step, usize); 6] = [
        (Key::Up, usize::saturating_sub, 1),
        (Key::Down, usize::saturating_add, 1),
        (Key::PageUp, usize::saturating_sub, page),
        (Key::PageDown, usize::saturating_add, page),
        (Key::Home, usize::saturating_sub, last),
        (Key::End, usize::saturating_add, last),
    ];
    for (key, step, by) in keys {
        while input.take_key(key) {
            // The first key only selects the first row.
            at = Some(at.map_or(0, |i| step(i, by).min(last)));
        }
    }
    at
}

/// Moves the selection with the keys. Returns the key of a leaf that Enter opened.
fn use_keys<K: Clone + PartialEq>(
    ui: &mut Ui,
    r: &Response,
    rows: &[Row<K>],
    selected: &mut Option<K>,
    before: Option<usize>,
    height: f32,
) -> Option<K> {
    // Enter comes as a click once the tree got the focus from the keyboard.
    let entered = r.clicked && !r.released;
    if rows.is_empty() || (!r.focused && !entered) {
        return None;
    }
    let last = rows.len() - 1;
    let page = ((height / ui.ctx.theme.dense(Tree::ROW)) as usize).max(1);
    let input = &mut ui.ctx.input;
    let mut at = step(input, before, last, page);
    let (left, right) = (input.take_key(Key::Left), input.take_key(Key::Right));
    let entered = entered || input.take_key(Key::Enter);
    let mut result = None;
    if let Some(i) = at {
        let row = &rows[i];
        if left && row.open != Some(true) {
            at = rows[..i].iter().rposition(|r| r.depth < row.depth).or(at);
        } else if right && row.open == Some(true) {
            // What lies in it comes right after it, if there is anything.
            at = Some(i + 1).filter(|n| rows.get(*n).is_some_and(|r| r.depth > row.depth)).or(at);
        } else if entered || left || (right && row.open == Some(false)) {
            result = open(ui.ctx, row);
        }
    }
    if at != before {
        *selected = at.map(|i| rows[i].key.clone());
        ui.ctx.request_repaint();
    }
    result
}

/// Shows a row. Returns whether it was clicked, and then whether that opens or closes it.
fn show_row<K>(ui: &mut Ui, row: &Row<K>, chosen: bool) -> Option<bool> {
    let id = row.id.with("row");
    let size = vec2(ui.available_width(), ui.ctx.theme.dense(Tree::ROW));
    let r = ui.allocate_response(id, size, Sense::Click);
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let hover = fade(ui.ctx, id.with("hover"), r.hovered);
    let turned = fade(ui.ctx, id.with("open"), row.open == Some(true));
    let light = r.rect.expand2(vec2(0.0, -1.0));
    let fill = if chosen { accent.alpha(0.2) } else { s.fill().fade(0.8 * hover) };
    let corners = ui.ctx.theme.corners(Corners::Round(8.0), light.size());
    let y = r.rect.center().y;
    let mut x = r.rect.min.x + 4.0 + row.depth as f32 * Tree::STEP;
    let arrow = rect(x, r.rect.min.y, Tree::ARROW, size.y);
    let mut painter = ui.painter();
    painter.fill(light, corners, fill);
    if row.open.is_some() {
        turning_arrow(&mut painter, arrow.center(), turned, (4.0, 1.8), s.secondary());
    }
    x += Tree::ARROW;
    let ink = if chosen { s.text() } else { s.secondary() };
    painter.icon(vec2(x + 9.0, y), 17.0, row.icon, ink);
    x += 26.0;
    let style = medium(ui.ctx.theme.body_size).max_lines(1);
    let label = ui.layout_text(&row.label, &style, Some((r.rect.max.x - x - 8.0).max(8.0)));
    ui.painter().text(vec2(x, y - label.size.y * 0.5), &label, s.text());
    ui.describe(|| {
        let node = AccessNode::new(id, Role::TreeItem, r.rect, &*row.label).selected(chosen);
        let node = node.level(row.depth + 1);
        match row.open {
            Some(open) => node.expanded(open),
            None => node,
        }
    });

    // The second press of a double click opens it when it ends.
    let mut double: bool = ui.ctx.get(id);
    if r.pressed {
        double = r.double_clicked;
        ui.ctx.set(id, double);
    }
    let on_arrow = |p: Vec2| row.open.is_some() && Rect::contains(arrow, p);
    // A screen reader clicks without the pointer.
    let by_hand = r.released;
    r.clicked.then(|| !by_hand || double || r.pointer.is_some_and(on_arrow))
}
