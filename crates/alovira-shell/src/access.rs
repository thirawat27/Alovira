//! Translates descriptions of widgets for the screen reader of the system.

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
mod linux;

use std::collections::HashSet;

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Node, NodeId, Rect, Role as Kind, Toggled, TreeId,
    TreeInfo, TreeUpdate,
};
use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::context::{Order, Viewport};
use alovira_core::{Id, Rect as Area};

/// Connects a window with the screen reader of the system.
#[cfg(not(all(
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
)))]
pub use accesskit_winit::Adapter;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
pub use linux::Adapter;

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
    if let Some(on) = n.expanded {
        k.set_expanded(on);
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
        | Role::ColorWell => &[Action::Click],
        Role::Slider | Role::SpinButton if n.number.is_some() => {
            &[Action::Increment, Action::Decrement, Action::SetValue]
        }
        Role::TextInput | Role::MultilineTextInput | Role::SearchInput | Role::PasswordInput => {
            &[Action::SetValue]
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

/// The tree of a frame. Widgets are grouped by the layer they lie on.
pub fn tree(
    title: &str,
    viewport: Viewport,
    nodes: &[AccessNode],
    focus: Option<Id>,
) -> TreeUpdate {
    let mut seen = HashSet::from([ROOT.0]);
    let mut out: Vec<(NodeId, Node)> = Vec::with_capacity(nodes.len() + 4);
    let mut layers: Vec<((Order, Id), Area, Vec<NodeId>)> = Vec::new();
    for n in nodes.iter().filter(|n| seen.insert(n.id.value())) {
        let id = NodeId(n.id.value());
        match layers.iter_mut().find(|l| l.0 == n.layer) {
            Some(l) => {
                l.1 = l.1.union(n.rect);
                l.2.push(id);
            }
            None => layers.push((n.layer, n.rect, vec![id])),
        }
        out.push((id, node(n)));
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

/// What a widget has to do for a request, when it is one that widgets know.
pub fn request(r: ActionRequest) -> Option<(u64, AccessRequest)> {
    let what = match (r.action, r.data) {
        (Action::Click | Action::Expand | Action::Collapse, _) => AccessRequest::Click,
        (Action::Focus, _) => AccessRequest::Focus,
        (Action::Increment, _) => AccessRequest::Increment,
        (Action::Decrement, _) => AccessRequest::Decrement,
        (Action::SetValue, Some(ActionData::Value(v))) => AccessRequest::SetText(v.into()),
        (Action::SetValue, Some(ActionData::NumericValue(v))) => AccessRequest::SetNumber(v),
        _ => return None,
    };
    Some((r.target_node.0, what))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::{rect, vec2};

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
