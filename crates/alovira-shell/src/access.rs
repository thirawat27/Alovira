//! Translates descriptions of widgets for the screen reader of the system.

use std::collections::{HashMap, HashSet};

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Node, NodeId, Rect, Role as Kind, TextPosition,
    TextSelection, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::context::{Order, Viewport};
use alovira_core::{Id, Rect as Area};
use unicode_segmentation::UnicodeSegmentation;

/// Connects a window with the screen reader of the system.
pub use nexaccess_winit::Adapter;

/// No widget has the id zero.
pub const ROOT: NodeId = NodeId(0);

fn kind(role: Role) -> Kind {
    match role {
        Role::Label => Kind::Label,
        Role::Heading => Kind::Heading,
        Role::Button => Kind::Button,
        Role::Link => Kind::Link,
        Role::Switch => Kind::Switch,
        Role::CheckBox => Kind::CheckBox,
        Role::Radio => Kind::RadioButton,
        Role::Slider => Kind::Slider,
        Role::SpinButton => Kind::SpinButton,
        Role::Tab => Kind::Tab,
        Role::MenuItem => Kind::MenuItem,
        Role::ComboBox => Kind::ComboBox,
        Role::TextInput => Kind::TextInput,
        Role::MultilineTextInput => Kind::MultilineTextInput,
        Role::SearchInput => Kind::SearchInput,
        Role::PasswordInput => Kind::PasswordInput,
        Role::Progress => Kind::ProgressIndicator,
        Role::Meter => Kind::Meter,
        Role::ColorWell => Kind::ColorWell,
        Role::Image => Kind::Image,
        Role::ListItem => Kind::ListItem,
        Role::Table => Kind::Table,
        Role::Row => Kind::Row,
        Role::Cell => Kind::Cell,
        Role::ColumnHeader => Kind::ColumnHeader,
        Role::Tree => Kind::Tree,
        Role::TreeItem => Kind::TreeItem,
        // A role that is new needs a line here.
        _ => Kind::Group,
    }
}

fn area(r: Area) -> Rect {
    Rect::new(r.min.x.into(), r.min.y.into(), r.max.x.into(), r.max.y.into())
}

fn node(n: &AccessNode) -> Node {
    let mut k = Node::new(kind(n.role));
    k.set_bounds(area(n.rect));
    match (n.role, &n.value) {
        // Plain text is read from the value.
        (Role::Label, None) => k.set_value(n.name.clone()),
        (_, value) => {
            k.set_label(n.name.clone());
            if let Some(v) = value {
                k.set_value(v.clone());
            }
        }
    }
    if let Some(v) = n.number {
        k.set_numeric_value(v.now);
        k.set_min_numeric_value(v.min);
        k.set_max_numeric_value(v.max);
        k.set_numeric_value_step(v.step);
    }
    if let Some(on) = n.toggled {
        k.set_toggled(Toggled::from(on));
    }
    if let Some(on) = n.selected {
        k.set_selected(on);
    }
    if let Some(hint) = &n.hint {
        k.set_description(hint.clone());
    }
    if let Some(on) = n.expanded {
        k.set_expanded(on);
    }
    if let Some(level) = n.level {
        // The system counts from zero, here and below.
        k.set_level(level.saturating_sub(1));
    }
    if let Some((rows, columns)) = n.size {
        k.set_row_count(rows);
        k.set_column_count(columns);
    }
    if let Some(row) = n.cell.0 {
        k.set_row_index(row);
    }
    if let Some(column) = n.cell.1 {
        k.set_column_index(column);
    }
    if n.disabled {
        k.set_disabled();
        return k;
    }
    actions(n).iter().for_each(|a| k.add_action(*a));
    if n.focusable {
        k.add_action(Action::Focus);
    }
    k
}

/// What a screen reader can do with a widget, besides giving it the focus.
fn actions(n: &AccessNode) -> &'static [Action] {
    match n.role {
        Role::Button
        | Role::Link
        | Role::Switch
        | Role::CheckBox
        | Role::Radio
        | Role::Tab
        | Role::MenuItem
        | Role::ComboBox
        | Role::ListItem
        | Role::Row
        | Role::TreeItem
        | Role::ColorWell => &[Action::Click],
        Role::ColumnHeader if n.focusable => &[Action::Click],
        Role::Slider | Role::SpinButton if n.number.is_some() => {
            &[Action::Increment, Action::Decrement, Action::SetValue]
        }
        Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::PasswordInput => {
            &[Action::SetValue, Action::SetTextSelection]
        }
        _ => &[],
    }
}

fn layer_kind(order: Order) -> Kind {
    match order {
        Order::Window => Kind::Window,
        Order::Dialog => Kind::Dialog,
        Order::Toast => Kind::Alert,
        Order::Tooltip => Kind::Tooltip,
        _ => Kind::GenericContainer,
    }
}

/// The paragraphs of a field with its caret, so that a screen reader can go through its letters and words.
fn paragraphs(n: &AccessNode, k: &mut Node, out: &mut Vec<(NodeId, Node)>) {
    /// Longer texts are only told as a whole, because all of it is told anew with every letter.
    const MOST: usize = 64 * 1024;
    let Some((text, (from, caret))) = n.value.as_deref().zip(n.selection) else { return };
    if text.len() > MOST {
        return;
    }
    let (mut start, mut ends) = (0, [None; 2]);
    // What ends with a new line has an empty paragraph after it, and an empty text has one.
    let last = if text.is_empty() || text.ends_with('\n') { Some("") } else { None };
    for (i, part) in text.split_inclusive('\n').chain(last).enumerate() {
        let id = part_id(n.id, i);
        let mut run = Node::new(Kind::TextRun);
        run.set_bounds(area(n.rect));
        run.set_value(part);
        // A letter with very many marks is told in pieces, because its length has to fit.
        let letters: Vec<u8> = part
            .graphemes(true)
            .flat_map(|g| match u8::try_from(g.len()) {
                Ok(len) => vec![len],
                Err(_) => g.chars().map(|c| c.len_utf8() as u8).collect(),
            })
            .collect();
        let letter_at = |byte: usize| {
            let mut end = 0;
            letters.iter().take_while(|l| (end += usize::from(**l), end <= byte).1).count()
        };
        let is_last = start + part.len() == text.len() && (part.is_empty() || last.is_none());
        for (end, at) in ends.iter_mut().zip([from, caret]) {
            if end.is_none() && at >= start && (at < start + part.len() || is_last) {
                let character_index = letter_at(at - start);
                *end = Some(TextPosition { node: id, character_index });
            }
        }
        let words = part.unicode_word_indices().map(|(at, _)| letter_at(at));
        // Only the first 256 letters have a number for it. To look for the others takes long.
        run.set_word_starts(words.map_while(|w| u8::try_from(w).ok()).collect::<Vec<_>>());
        run.set_character_lengths(letters);
        k.push_child(id);
        out.push((id, run));
        start += part.len();
    }
    if let [Some(anchor), Some(focus)] = ends {
        k.set_text_selection(TextSelection { anchor, focus });
    }
}

/// What a paragraph of a field is called.
fn part_id(field: Id, i: usize) -> NodeId {
    NodeId(field.with(("paragraph", i)).value())
}

/// The byte of the value of a field that a screen reader means.
fn byte_of(n: &AccessNode, p: TextPosition) -> Option<usize> {
    let text = n.value.as_deref()?;
    let mut start = 0;
    for (i, part) in text.split_inclusive('\n').chain([""]).enumerate() {
        if part_id(n.id, i) == p.node {
            let letters = part.graphemes(true).take(p.character_index);
            return Some(start + letters.map(str::len).sum::<usize>());
        }
        start += part.len();
    }
    None
}

/// What holds the tabs of a bar or the items of a menu. The system wants to know how many there are from there.
struct Holder {
    id: Id,
    kind: Kind,
    place: Area,
}

/// How the widgets of a frame belong together.
#[derive(Default)]
struct Family {
    /// What a widget lies in.
    parents: HashMap<Id, Id>,
    /// How many there are of what lies in it.
    sizes: HashMap<Id, usize>,
    /// Which one of them a widget is, from 0.
    places: HashMap<Id, usize>,
    /// What is made up, by the first widget that lies in it.
    holders: HashMap<Id, Holder>,
}

impl Family {
    fn of(nodes: &[AccessNode]) -> Self {
        let mut all = Self::default();
        all.take_parents(nodes);
        all.nest_lines(nodes);
        all.hold_sets(nodes);
        all
    }

    /// What the widgets say themselves, where it makes sense.
    fn take_parents(&mut self, nodes: &[AccessNode]) {
        let layers: HashMap<Id, (Order, Id)> = nodes.iter().map(|n| (n.id, n.layer)).collect();
        for n in nodes {
            let Some(p) = n.parent.filter(|p| layers.get(p) == Some(&n.layer)) else { continue };
            // Nothing may lie in itself, not even with others in between.
            let mut above = std::iter::successors(Some(p), |p| self.parents.get(p).copied());
            if !above.any(|a| a == n.id) {
                self.parents.entry(n.id).or_insert(p);
            }
        }
    }

    /// Puts the lines of a tree into those above them that are open.
    fn nest_lines(&mut self, nodes: &[AccessNode]) {
        // The tree, and its last line of every level.
        let (mut tree, mut above): (Option<Id>, Vec<Id>) = (None, Vec::new());
        for n in nodes.iter().filter(|n| n.role == Role::TreeItem) {
            let Some(level) = n.level.filter(|l| *l > 0) else { continue };
            let Some(own) = self.parents.get(&n.id).copied() else { continue };
            if tree.replace(own) != Some(own) {
                above.clear();
            }
            above.truncate(level - 1);
            // What it lies in may be out of sight, and then nobody can tell which one of how many it is.
            if above.len() < level - 1 || above.contains(&n.id) {
                continue;
            }
            let holder = above.last().copied().unwrap_or(own);
            self.parents.insert(n.id, holder);
            self.count(n, holder);
            above.push(n.id);
        }
    }

    fn count(&mut self, n: &AccessNode, holder: Id) {
        if let Some((this, of)) = n.place {
            self.places.insert(n.id, this.saturating_sub(1));
            self.sizes.insert(holder, of);
        }
    }

    /// Makes up what holds the tabs of a bar and the items of a menu.
    fn hold_sets(&mut self, nodes: &[AccessNode]) {
        /// A set that goes on.
        struct Set {
            kind: Kind,
            layer: (Order, Id),
            of: usize,
            last: usize,
            first: Id,
        }
        let mut open: Vec<Set> = Vec::new();
        for n in nodes {
            let kind = match n.role {
                Role::Tab => Kind::TabList,
                Role::MenuItem => Kind::Menu,
                _ => continue,
            };
            let Some((this, of)) = n.place else { continue };
            let goes_on =
                |s: &&mut Set| (s.kind, s.layer, s.of, s.last + 1) == (kind, n.layer, of, this);
            let first = match open.iter_mut().find(goes_on) {
                Some(s) => {
                    s.last = this;
                    s.first
                }
                None => {
                    open.push(Set { kind, layer: n.layer, of, last: this, first: n.id });
                    n.id
                }
            };
            let holder = self.holders.entry(first).or_insert_with(|| Holder {
                id: n.id.with("set"),
                kind,
                place: n.rect,
            });
            holder.place = holder.place.union(n.rect);
            let id = holder.id;
            if let Some(outer) = self.parents.insert(n.id, id) {
                self.parents.entry(id).or_insert(outer);
            }
            self.count(n, id);
        }
    }
}

/// The tree of a frame. Widgets are grouped by what they are a part of, and by the layer they lie on.
pub fn tree(
    title: &str,
    viewport: Viewport,
    nodes: &[AccessNode],
    focus: Option<Id>,
) -> TreeUpdate {
    let mut seen = HashSet::from([ROOT.0]);
    let mut out: Vec<(NodeId, Node)> = Vec::with_capacity(nodes.len() + 4);
    let mut layers: Vec<((Order, Id), Area, Vec<NodeId>)> = Vec::new();
    let mut order = Family::of(nodes);
    let mut parts: HashMap<Id, Vec<NodeId>> = HashMap::new();
    for n in nodes.iter().filter(|n| seen.insert(n.id.value())) {
        let mut told = node(n);
        paragraphs(n, &mut told, &mut out);
        if let Some(place) = order.places.get(&n.id) {
            told.set_position_in_set(*place);
        }
        let holder = order.holders.remove(&n.id).map(|h| {
            let mut k = Node::new(h.kind);
            k.set_bounds(area(h.place));
            (h.id, k)
        });
        for (id, told) in holder.into_iter().chain([(n.id, told)]) {
            let own = NodeId(id.value());
            if let Some(parent) = order.parents.get(&id) {
                parts.entry(*parent).or_default().push(own);
            } else {
                match layers.iter_mut().find(|l| l.0 == n.layer) {
                    Some(l) => {
                        l.1 = l.1.union(n.rect);
                        l.2.push(own);
                    }
                    None => layers.push((n.layer, n.rect, vec![own])),
                }
            }
            out.push((own, told));
        }
    }
    for (id, node) in &mut out {
        let id = Id::from_value(id.0);
        parts.remove(&id).into_iter().flatten().for_each(|p| node.push_child(p));
        if let Some(size) = order.sizes.get(&id) {
            node.set_size_of_set(*size);
        }
    }
    layers.sort_by_key(|l| l.0.0);

    let mut root = Node::new(Kind::Window);
    root.set_label(title);
    let (w, h) = (viewport.size.x, viewport.size.y);
    root.set_bounds(area(alovira_core::rect(0.0, 0.0, w, h)));
    root.set_transform(Affine::scale(viewport.pixels_per_point.into()));
    for (layer, bounds, children) in layers {
        let id = NodeId(layer.1.with(("layer", layer.0)).value());
        let mut k = Node::new(layer_kind(layer.0));
        k.set_bounds(area(bounds));
        k.set_children(children);
        root.push_child(id);
        out.push((id, k));
    }
    out.push((ROOT, root));
    let focus = focus.map(Id::value).filter(|f| seen.contains(f)).map_or(ROOT, NodeId);
    TreeUpdate { nodes: out, tree: Some(TreeInfo::new(ROOT)), tree_id: TreeId::ROOT, focus }
}

/// What a widget has to do for a request, when it is one that widgets know. `nodes` are those of the last frame.
pub fn request(r: ActionRequest, nodes: &[AccessNode]) -> Option<(u64, AccessRequest)> {
    let what = match (r.action, r.data) {
        (Action::Click | Action::Expand | Action::Collapse, _) => AccessRequest::Click,
        (Action::Focus, _) => AccessRequest::Focus,
        (Action::Increment, _) => AccessRequest::Increment,
        (Action::Decrement, _) => AccessRequest::Decrement,
        (Action::SetValue, Some(ActionData::Value(v))) => AccessRequest::SetText(v.into()),
        (Action::SetValue, Some(ActionData::NumericValue(v))) => AccessRequest::SetNumber(v),
        (Action::SetTextSelection, Some(ActionData::SetTextSelection(s))) => {
            let n = nodes.iter().find(|n| n.id.value() == r.target_node.0)?;
            AccessRequest::Select(byte_of(n, s.anchor)?, byte_of(n, s.focus)?)
        }
        _ => return None,
    };
    Some((r.target_node.0, what))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::{rect, vec2};

    fn view() -> Viewport {
        Viewport::new(vec2(100.0, 100.0), 1.0)
    }

    fn one(name: &str, role: Role) -> AccessNode {
        AccessNode::new(Id::new(name), role, rect(0.0, 0.0, 9.0, 9.0), name)
    }

    /// The node of a widget, and what lies in it.
    fn find(t: &TreeUpdate, id: Id) -> (&Node, &[NodeId]) {
        let n = &t.nodes.iter().find(|n| n.0.0 == id.value()).expect("it is there").1;
        (n, n.children())
    }

    /// Everything is reached from the root on one way, which the library that gets it relies on.
    fn check(t: &TreeUpdate) {
        let (mut reached, mut next) = (Vec::new(), vec![ROOT.0]);
        while let Some(id) = next.pop() {
            reached.push(id);
            assert!(reached.len() <= t.nodes.len(), "nothing is there twice, and there is no ring");
            next.extend(find(t, Id::from_value(id)).1.iter().map(|c| c.0));
        }
        let mut all: Vec<_> = t.nodes.iter().map(|n| n.0.0).collect();
        reached.sort_unstable();
        all.sort_unstable();
        assert_eq!(reached, all);
    }

    #[test]
    fn a_long_paragraph_is_told_in_time() {
        let field = Id::new("field");
        let text = "ab ".repeat(20_000);
        let mut n = one("field", Role::MultilineTextInput);
        (n.value, n.selection) = (Some(text), Some((0, 0)));
        let begin = std::time::Instant::now();
        let t = tree("", view(), &[n], None);
        let took = begin.elapsed();
        let run = find(&t, Id::from_value(part_id(field, 0).0)).0;
        // Later ones do not fit into what the system takes.
        assert_eq!(run.word_starts(), (0..=255).step_by(3).collect::<Vec<u8>>());
        assert!(took.as_millis() < 100, "{took:?}");
    }

    #[test]
    fn cells_lie_in_rows_and_rows_in_tables() {
        let (table, row, cell) = (Id::new("table"), Id::new("row"), Id::new("cell"));
        let nodes = [
            one("cell", Role::Cell).parent(row).cell(4, 1),
            one("row", Role::Row).parent(table).cell(4, None),
            one("table", Role::Table).size(100, 3),
            // Something that is not there, and a ring.
            one("lost", Role::Label).parent(Id::new("nobody")),
            one("a", Role::Group).parent(Id::new("b")),
            one("b", Role::Group).parent(Id::new("a")),
        ]
        .map(|mut n| {
            n.layer.1 = Id::new("page");
            n
        });
        let t = tree("", view(), &nodes, None);
        check(&t);
        assert_eq!(find(&t, table).1, [NodeId(row.value())]);
        assert_eq!(find(&t, row).1, [NodeId(cell.value())]);
        assert_eq!(find(&t, table).0.row_count(), Some(100));
        let cell = find(&t, cell).0;
        assert_eq!((cell.row_index(), cell.column_index()), (Some(4), Some(1)));
    }

    #[test]
    fn tabs_and_lines_of_trees_know_their_place() {
        let own = Id::new("tree");
        let line = |name, level, this, of| {
            one(name, Role::TreeItem).parent(own).level(level).place(this, of)
        };
        let nodes = [
            one("x", Role::Tab).place(1, 2),
            one("y", Role::Tab).place(2, 2),
            one("z", Role::Tab).place(1, 2),
            one("tree", Role::Tree),
            // What it lies in is out of sight.
            line("deep", 3, 2, 9),
            line("one", 1, 1, 2),
            line("in one", 2, 1, 1),
            line("two", 1, 2, 2),
        ]
        .map(|mut n| {
            n.layer.1 = Id::new("page");
            n
        });
        let t = tree("", view(), &nodes, None);
        check(&t);
        let bars: Vec<_> = t.nodes.iter().filter(|n| n.1.role() == Kind::TabList).collect();
        assert_eq!(bars.iter().map(|b| b.1.children().len()).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(bars[0].1.size_of_set(), Some(2));
        assert_eq!(find(&t, Id::new("y")).0.position_in_set(), Some(1));
        assert_eq!(find(&t, Id::new("one")).1, [NodeId(Id::new("in one").value())]);
        assert_eq!(find(&t, Id::new("in one")).0.level(), Some(1), "it begins with 0 there");
        assert_eq!(find(&t, own).0.size_of_set(), Some(2));
        assert_eq!(find(&t, Id::new("deep")).0.position_in_set(), None);
    }

    #[test]
    fn the_caret_of_a_field_is_told_and_moved() {
        let places =
            [("", 0), ("ab\n", 3), ("ab\ncé x\n\nกี่👨‍👩‍👧z", 4), ("one", 3), ("a\nb", 1), ("a\nb", 2)];
        for (text, caret) in places {
            let n = one("field", Role::MultilineTextInput).value(text).selection(0, caret);
            let t = tree("", view(), std::slice::from_ref(&n), None);
            check(&t);
            let (field, runs) = find(&t, n.id);
            let whole: String = runs
                .iter()
                .map(|r| t.nodes.iter().find(|n| n.0 == *r).unwrap().1.value().unwrap())
                .collect();
            assert_eq!(whole, text);
            let told = *field.text_selection().expect("it has one");
            let data = Some(ActionData::SetTextSelection(told));
            let action = Action::SetTextSelection;
            let asks = ActionRequest {
                action,
                target_tree: TreeId::ROOT,
                target_node: NodeId(n.id.value()),
                data,
            };
            let asks = request(asks, std::slice::from_ref(&n)).map(|r| r.1);
            assert_eq!(asks, Some(AccessRequest::Select(0, caret)), "{text:?}");
        }
    }

    #[test]
    fn the_tree_is_complete_and_has_no_duplicates() {
        let id = Id::new("a");
        let n = AccessNode::new(id, Role::Button, rect(0.0, 0.0, 9.0, 9.0), "Play");
        let view = Viewport::new(vec2(10.0, 10.0), 2.0);
        let t = tree("Player", view, &[n.clone(), n], Some(id));
        assert_eq!(t.nodes.len(), 3, "the widget, its layer and the window");
        assert_eq!(t.focus, NodeId(id.value()));
        let button = &t.nodes[0].1;
        assert_eq!(button.label(), Some("Play"));
        assert!(button.supports_action(Action::Click));
        let known: HashSet<_> = t.nodes.iter().map(|n| n.0).collect();
        assert!(t.nodes.iter().all(|n| n.1.children().iter().all(|c| known.contains(c))));
        assert_eq!(
            tree("Player", view, &[], Some(id)).focus,
            ROOT,
            "a lost focus goes to the root"
        );
    }
}
