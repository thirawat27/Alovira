//! Lets screen readers see into a page.
//!
//! They only know the elements of a page, and a canvas has none. So elements that nobody sees lie over the
//! canvas, one for each widget. Presses of the pointer go through them, and what a screen reader does with one goes
//! to the widget. A browser does not tell whether there is a screen reader, and for everybody else they would only
//! cost time. That is why they come after a button that only screen readers meet.

use std::collections::{HashMap, HashSet};

use accesskit::{Action, Node, NodeId, Role, Toggled, TreeUpdate};

use crate::access::ROOT;

#[cfg(target_family = "wasm")]
pub use self::page::{Reader, Wish};

/// An element that stands for a widget.
#[derive(Clone, Debug, PartialEq)]
struct Part {
    id: u64,
    /// What it lies in. The root has nothing.
    parent: Option<u64>,
    tag: &'static str,
    text: String,
    attributes: Vec<(&'static str, String)>,
    /// From the left and the top of what it lies in, its width and its height.
    place: [f64; 4],
}

/// What a press on an element does.
const ACT: &str = "data-act";

fn name_of(id: u64) -> String {
    format!("alovira-{id:x}")
}

fn id_of(name: &str) -> Option<u64> {
    u64::from_str_radix(name.strip_prefix("alovira-")?, 16).ok()
}

/// What browsers call it. Nothing says that it is only there to hold others.
fn role(n: &Node, chosen: bool) -> Option<&'static str> {
    Some(match n.role() {
        Role::Heading => "heading",
        Role::Button | Role::ColorWell => "button",
        Role::Link => "link",
        Role::Switch => "switch",
        Role::CheckBox => "checkbox",
        Role::RadioButton => "radio",
        // An `input` of this kind says it itself, and a phone can change it.
        Role::Slider | Role::SpinButton if n.numeric_value().is_some() => return None,
        Role::Slider => "slider",
        Role::SpinButton => "spinbutton",
        Role::Tab => "tab",
        Role::TabList => "tablist",
        Role::MenuItem if n.is_selected().is_some() => "menuitemcheckbox",
        Role::MenuItem => "menuitem",
        Role::Menu => "menu",
        Role::ComboBox => "combobox",
        Role::TextInput | Role::MultilineTextInput | Role::PasswordInput => "textbox",
        Role::SearchInput => "searchbox",
        Role::ProgressIndicator => "progressbar",
        Role::Meter => "meter",
        Role::Image => "img",
        Role::ListItem if n.is_selected().is_some() => "option",
        Role::ListItem => "listitem",
        Role::Table if chosen => "grid",
        Role::Table => "table",
        Role::Row => "row",
        Role::Cell if chosen => "gridcell",
        Role::Cell => "cell",
        Role::ColumnHeader => "columnheader",
        Role::Tree => "tree",
        Role::TreeItem => "treeitem",
        Role::Dialog => "dialog",
        Role::Alert => "alert",
        Role::Tooltip => "tooltip",
        Role::Group => "group",
        _ => return None,
    })
}

/// The element of a widget, without its place. `chosen` tells that it belongs to a table in which the user selects.
fn part(id: NodeId, n: &Node, chosen: bool) -> Part {
    let mut all: Vec<(&'static str, String)> = vec![("id", name_of(id.0))];
    let mut say = |name, value: Option<String>| all.extend(value.map(|v| (name, v)));
    let kind = n.role();
    let writes = matches!(
        kind,
        Role::TextInput | Role::MultilineTextInput | Role::PasswordInput | Role::SearchInput
    );
    // What is read as a text is one, and everything else has a name.
    let text = match kind {
        Role::Label => n.value().or(n.label()),
        Role::Heading => n.label(),
        _ if writes => n.value(),
        Role::ComboBox | Role::Cell => n.value(),
        _ => None,
    };
    say("role", role(n, chosen).map(Into::into));
    // The canvas has the name of the window.
    if !matches!(kind, Role::Label | Role::Heading | Role::Window) {
        let value = n.value().filter(|v| text.is_none() && !v.is_empty());
        let name = n.label().unwrap_or_default();
        let number = n.numeric_value().is_some();
        say("aria-valuetext", value.filter(|_| number).map(Into::into));
        let name = match value.filter(|_| !number) {
            Some(v) if !name.is_empty() => format!("{name}, {v}"),
            Some(v) => v.into(),
            None => name.into(),
        };
        say("aria-label", Some(name).filter(|n| !n.is_empty()));
    }

    let mut tag = "div";
    if let Some(now) = n.numeric_value() {
        let (min, max) = (n.min_numeric_value(), n.max_numeric_value());
        if matches!(kind, Role::Slider | Role::SpinButton) {
            tag = "input";
            let step = n.numeric_value_step().filter(|s| *s > 0.0);
            say("type", Some("range".into()));
            // The limits come first, because the browser keeps the value between them.
            say("min", min.map(|v| v.to_string()));
            say("max", max.map(|v| v.to_string()));
            say("step", Some(step.map_or("any".into(), |v| v.to_string())));
            say("value", Some(now.to_string()));
        } else {
            say("aria-valuemin", min.map(|v| v.to_string()));
            say("aria-valuemax", max.map(|v| v.to_string()));
            say("aria-valuenow", Some(now.to_string()));
        }
    }
    let toggled = n.toggled().map(|t| match t {
        Toggled::True => "true",
        Toggled::False => "false",
        Toggled::Mixed => "mixed",
    });
    let selected = n.is_selected().map(|on| on.to_string());
    match kind {
        Role::RadioButton | Role::MenuItem => {
            say("aria-checked", selected.or(toggled.map(Into::into)));
        }
        Role::Button => {
            say("aria-pressed", toggled.map(Into::into).or(selected));
        }
        _ => {
            say("aria-checked", toggled.map(Into::into));
            say("aria-selected", selected);
        }
    }
    say("aria-description", n.description().map(Into::into));
    say("aria-expanded", n.is_expanded().map(|on| on.to_string()));
    let leads_on = kind == Role::ComboBox || (kind == Role::MenuItem && n.is_expanded().is_some());
    say("aria-haspopup", leads_on.then(|| "menu".into()));
    say("aria-multiline", (kind == Role::MultilineTextInput).then(|| "true".into()));
    // Here all of them count from one, and in the tree only some do not.
    let one_more = |v: usize| (v + 1).to_string();
    say("aria-level", n.level().map(one_more));
    say("aria-posinset", n.position_in_set().map(one_more));
    say("aria-rowcount", n.row_count().map(|v| v.to_string()));
    say("aria-colcount", n.column_count().map(|v| v.to_string()));
    say("aria-rowindex", n.row_index().map(one_more));
    say("aria-colindex", n.column_index().map(one_more));
    if n.is_disabled() {
        say("aria-disabled", Some("true".into()));
        say("disabled", (tag == "input").then(String::new));
    }
    // A press leads into a field of text.
    let act = [(Action::Click, "click"), (Action::SetTextSelection, "focus")];
    let act = act.iter().find(|(a, _)| n.supports_action(*a));
    say(ACT, act.map(|a| a.1.into()));
    say("tabindex", n.supports_action(Action::Focus).then(|| "-1".into()));
    let text = text.unwrap_or_default().into();
    Part { id: id.0, parent: None, tag, text, attributes: all, place: [0.0; 4] }
}

/// The elements for a tree, each after what it lies in, and which of them has the focus. `zoom` is how many units of
/// the page a point has.
fn parts(tree: &TreeUpdate, zoom: f64) -> (Vec<Part>, Option<u64>) {
    let nodes: HashMap<NodeId, &Node> = tree.nodes.iter().map(|(id, n)| (*id, n)).collect();
    let mut out = Vec::with_capacity(nodes.len());
    let mut seen = HashSet::new();
    let mut next = vec![(ROOT, None, [0.0; 2], false)];
    while let Some((id, parent, corner, chosen)) = next.pop() {
        let Some(n) = nodes.get(&id).filter(|_| seen.insert(id)) else { continue };
        // Browsers find the letters of a text themselves.
        if n.role() == Role::TextRun {
            continue;
        }
        let of_child = |id: &NodeId| nodes.get(id).is_some_and(|n| n.is_selected().is_some());
        let chosen = chosen || (n.role() == Role::Table && n.children().iter().any(of_child));
        let mut part = part(id, n, chosen);
        let mut at = corner;
        if let Some(b) = n.bounds() {
            at = [b.x0, b.y0];
            part.place = [b.x0 - corner[0], b.y0 - corner[1], b.x1 - b.x0, b.y1 - b.y0]
                .map(|v| (v * zoom).round());
        }
        // How many there are is said by what holds them in the tree, and by each of them in a page.
        if let Some(holder) = parent.and_then(|p| nodes.get(&p))
            && n.position_in_set().is_some()
            && let Some(of) = holder.size_of_set()
        {
            part.attributes.push(("aria-setsize", of.to_string()));
        }
        part.parent = parent.map(|p| p.0);
        out.push(part);
        next.extend(n.children().iter().rev().map(|c| (*c, Some(id), at, chosen)));
    }
    let focus = Some(tree.focus).filter(|f| *f != ROOT && seen.contains(f));
    (out, focus.map(|f| f.0))
}

#[cfg(target_family = "wasm")]
mod page {
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet};
    use std::rc::Rc;
    use std::sync::Arc;

    use accesskit::TreeUpdate;
    use alovira_core::access::AccessRequest;
    use wasm_bindgen::JsCast;
    use web_sys::{Element, FocusOptions, HtmlCanvasElement, HtmlElement, HtmlInputElement};
    use winit::platform::web::WindowExtWebSys;
    use winit::window::Window;

    use super::super::typing::Listener;
    use super::{ACT, Part, ROOT, id_of, name_of, parts};

    /// How every element lies in the one that holds it. Nobody sees it, and still it has to be at its place, where
    /// a finger looks for it on a phone. Some browsers leave out what is fully transparent, so its color is as well.
    const LOOK: &str = "position:absolute;margin:0;padding:0;border:0;overflow:hidden;white-space:nowrap;\
                        color:transparent;background:none;pointer-events:none;outline:none;";

    /// What holds all of them.
    const ROOT_NAME: &str = "alovira-widgets";

    /// What a screen reader wants.
    pub enum Wish {
        /// That there are elements.
        Begin,
        Act(u64, AccessRequest),
    }

    struct State {
        canvas: HtmlCanvasElement,
        new: RefCell<Vec<Wish>>,
        wake: Box<dyn Fn()>,
    }

    impl State {
        fn push(&self, wish: Wish) {
            self.new.borrow_mut().push(wish);
            (self.wake)();
        }

        fn focus_canvas(&self) {
            let quietly = FocusOptions::new();
            quietly.set_prevent_scroll(true);
            // It only fails when the page is going away.
            _ = self.canvas.focus_with_options(&quietly);
        }
    }

    /// The widget that an event of the page is for, and what the press on it does.
    fn target(e: &web_sys::Event) -> Option<(u64, String)> {
        let on: Element = e.target()?.dyn_into().ok()?;
        let on = on.closest(&format!("[{ACT}]")).ok()??;
        Some((id_of(&on.id())?, on.get_attribute(ACT)?))
    }

    /// The elements of a page that stand for the widgets.
    pub struct Reader {
        state: Rc<State>,
        /// Lets screen readers begin.
        button: Option<HtmlElement>,
        root: HtmlElement,
        shown: HashMap<u64, (HtmlElement, Part)>,
        /// What lies in which element, in its order.
        order: HashMap<u64, Vec<u64>>,
        focus: Option<u64>,
        _listeners: Vec<Listener>,
    }

    impl Reader {
        /// Puts the button before the canvas. `wake` is called when a screen reader wants something.
        pub fn new(window: &Arc<Window>, label: &str, wake: impl Fn() + 'static) -> Option<Self> {
            let canvas = window.canvas()?;
            let (document, place) = (canvas.owner_document()?, canvas.parent_node()?);
            let make = |tag: &str| -> Option<HtmlElement> {
                document.create_element(tag).ok()?.dyn_into().ok()
            };
            let (button, root) = (make("button")?, make("div")?);
            let hidden = format!("{LOOK}position:fixed;left:0;top:0;width:1px;height:1px;");
            button.set_attribute("style", &hidden).ok()?;
            button.set_attribute("aria-label", label).ok()?;
            // Who uses the keyboard alone never gets there.
            button.set_tab_index(-1);
            place.insert_before(&button, Some(&canvas)).ok()?;
            place.insert_before(&root, canvas.next_sibling().as_ref()).ok()?;

            let state = Rc::new(State { canvas, new: RefCell::default(), wake: Box::new(wake) });
            let on = |to: &HtmlElement, name, what: fn(&State, &web_sys::Event)| {
                let state = state.clone();
                Listener::new(to, name, move |e: web_sys::Event| what(&state, &e))
            };
            let listeners = vec![
                on(&button, "click", |s, _| {
                    s.push(Wish::Begin);
                    s.focus_canvas();
                }),
                on(&root, "click", |s, e| {
                    let Some((id, act)) = target(e) else { return };
                    let what =
                        if act == "click" { AccessRequest::Click } else { AccessRequest::Focus };
                    s.push(Wish::Act(id, what));
                }),
                on(&root, "input", |s, e| {
                    let input = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok());
                    let Some(input) = input else { return };
                    let (id, value) = (id_of(&input.id()), input.value_as_number());
                    if let Some(id) = id.filter(|_| value.is_finite()) {
                        s.push(Wish::Act(id, AccessRequest::SetNumber(value)));
                    }
                }),
                // The program has the keyboard, and the canvas tells which widget has the focus.
                on(&root, "focus", |s, e| {
                    let on = e.target().and_then(|t| t.dyn_into::<Element>().ok());
                    if let Some(id) = on.and_then(|e| id_of(&e.id())) {
                        s.push(Wish::Act(id, AccessRequest::Focus));
                    }
                    s.focus_canvas();
                }),
            ];
            let (shown, order) = (HashMap::new(), HashMap::new());
            let button = Some(button);
            Some(Self { state, button, root, shown, order, focus: None, _listeners: listeners })
        }

        /// What was wanted since the last time.
        pub fn take(&self) -> Vec<Wish> {
            self.state.new.take()
        }

        /// Makes the elements like the widgets. Returns whether another widget has the focus.
        pub fn follow(&mut self, tree: &TreeUpdate, zoom: f32) -> bool {
            if let Some(button) = self.button.take() {
                button.remove();
                // A group may tell which of its elements has the focus, if it owns them.
                _ = self.state.canvas.set_attribute("role", "group");
                _ = self.state.canvas.set_attribute("aria-owns", ROOT_NAME);
                self.root.set_id(ROOT_NAME);
                let title = tree.nodes.iter().find(|(id, _)| *id == ROOT).and_then(|r| r.1.label());
                _ = self.state.canvas.set_attribute("aria-label", title.unwrap_or_default());
            }
            let (parts, focus) = parts(tree, zoom.into());
            self.lie_over_canvas();
            let mut order: HashMap<u64, Vec<u64>> = HashMap::new();
            for p in &parts {
                if let Some(parent) = p.parent {
                    order.entry(parent).or_default().push(p.id);
                }
            }
            let here: HashSet<u64> = parts.iter().map(|p| p.id).collect();
            self.shown.retain(|id, (e, _)| {
                let stays = here.contains(id);
                if !stays {
                    e.remove();
                }
                stays
            });
            self.order.retain(|id, _| here.contains(id));
            let ids: Vec<u64> = parts.iter().map(|p| p.id).collect();
            parts.into_iter().for_each(|p| _ = self.sync(p));
            for id in ids {
                let children = order.remove(&id).unwrap_or_default();
                if self.order.get(&id) != Some(&children) {
                    _ = self.arrange(id, &children);
                    self.order.insert(id, children);
                }
            }
            let moved = self.focus != focus;
            if moved {
                self.focus = focus;
                let canvas = &self.state.canvas;
                _ = match focus {
                    Some(id) => canvas.set_attribute("aria-activedescendant", &name_of(id)),
                    None => canvas.remove_attribute("aria-activedescendant"),
                };
            }
            moved
        }

        /// The page may have moved the canvas.
        fn lie_over_canvas(&self) {
            let r = self.state.canvas.get_bounding_client_rect();
            let (x, y, w, h) = (r.left(), r.top(), r.width(), r.height());
            let place = format!("position:fixed;left:{x}px;top:{y}px;width:{w}px;height:{h}px;");
            let style = format!("{LOOK}{place}");
            if self.root.get_attribute("style").as_ref() != Some(&style) {
                _ = self.root.set_attribute("style", &style);
            }
        }

        /// Makes one element like its widget.
        fn sync(&mut self, p: Part) -> Option<()> {
            let old = self.shown.get(&p.id);
            if old.is_some_and(|(_, old)| *old == p) {
                return Some(());
            }
            let old = match old {
                Some((e, old)) if old.tag == p.tag => Some((e.clone(), old)),
                Some((e, _)) => {
                    e.remove();
                    None
                }
                None => None,
            };
            let (e, old) = match old {
                Some((e, old)) => (e, Some(old)),
                None => {
                    let made = self.root.owner_document()?.create_element(p.tag).ok()?;
                    (made.dyn_into::<HtmlElement>().ok()?, None)
                }
            };
            for (name, value) in &p.attributes {
                let before = old.and_then(|o| o.attributes.iter().find(|a| a.0 == *name));
                if before.is_none_or(|b| b.1 != *value) {
                    _ = e.set_attribute(name, value);
                }
            }
            // The attribute is only the value at first.
            if let Some(input) = e.dyn_ref::<HtmlInputElement>()
                && let Some((_, value)) = p.attributes.iter().find(|a| a.0 == "value")
            {
                input.set_value(value);
            }
            for (name, _) in old.iter().flat_map(|o| &o.attributes) {
                if !p.attributes.iter().any(|a| a.0 == *name) {
                    _ = e.remove_attribute(name);
                }
            }
            let mut empty = old.is_none();
            if old.map_or("", |o| &o.text) != p.text {
                // It takes away what lies in it as well.
                e.set_text_content(Some(&p.text));
                empty = true;
            }
            if old.is_none_or(|o| o.place != p.place) {
                let [x, y, w, h] = p.place;
                let place = format!("left:{x}px;top:{y}px;width:{w}px;height:{h}px;");
                _ = e.set_attribute("style", &format!("{LOOK}{place}"));
            }
            if empty {
                self.order.remove(&p.id);
            }
            if p.parent.is_none() {
                _ = self.root.append_child(&e);
            } else if old.is_none()
                && let Some(parent) = p.parent
            {
                // A new one lies nowhere yet, even if its name was there before.
                self.order.remove(&parent);
            }
            self.shown.insert(p.id, (e, p));
            Some(())
        }

        /// Puts the elements into the one that holds them.
        fn arrange(&self, parent: u64, children: &[u64]) -> Option<()> {
            let parent = &self.shown.get(&parent)?.0;
            let mut next = parent.first_element_child();
            for child in children {
                let Some((e, _)) = self.shown.get(child) else { continue };
                if next.as_ref().is_some_and(|n| n == e.as_ref()) {
                    next = next.and_then(|n| n.next_element_sibling());
                } else {
                    parent.insert_before(e, next.as_deref()).ok()?;
                }
            }
            Some(())
        }
    }

    impl Drop for Reader {
        fn drop(&mut self) {
            self.root.remove();
            if let Some(button) = &self.button {
                button.remove();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alovira_core::access::{AccessNode, Role as Kind};
    use alovira_core::context::Viewport;
    use alovira_core::{Id, rect, vec2};

    fn elements(nodes: &[AccessNode], focus: Option<Id>) -> (Vec<Part>, Option<u64>) {
        let view = Viewport::new(vec2(100.0, 100.0), 3.0);
        parts(&crate::access::tree("Page", view, nodes, focus), 1.5)
    }

    fn find<'a>(all: &'a [Part], id: &str) -> &'a Part {
        all.iter().find(|p| p.id == Id::new(id).value()).expect("it is there")
    }

    fn says<'a>(p: &'a Part, name: &str) -> Option<&'a str> {
        p.attributes.iter().find(|a| a.0 == name).map(|a| a.1.as_str())
    }

    fn one(name: &str, role: Kind) -> AccessNode {
        let mut new = AccessNode::new(Id::new(name), role, rect(10.0, 20.0, 30.0, 40.0), name);
        new.layer.1 = Id::new("page");
        new
    }

    #[test]
    fn every_widget_has_an_element_that_says_what_it_is() {
        let mut save = one("save", Kind::Button);
        save.focusable = true;
        let nodes = [
            one("text", Kind::Label),
            one("title", Kind::Heading).level(2),
            save,
            one("wifi", Kind::Switch).toggled(true),
            one("volume", Kind::Slider).number(3.0, 0.0, 10.0, 0.5).value("3 of 10"),
            one("name", Kind::TextInput).value("Ada").selection(1, 1),
            one("old", Kind::Button).disabled(true),
        ];
        let (all, focus) = elements(&nodes, Some(Id::new("save")));
        assert_eq!(focus, Some(Id::new("save").value()));
        assert_eq!(id_of(&name_of(7)), Some(7));
        let text = find(&all, "text");
        assert_eq!((says(text, "role"), &*text.text, says(text, ACT)), (None, "text", None));
        assert_eq!(
            text.place,
            [0.0, 0.0, 45.0, 60.0],
            "it lies in its layer, in units of the page"
        );
        let title = find(&all, "title");
        assert_eq!((says(title, "aria-level"), &*title.text), (Some("2"), "title"));
        let save = find(&all, "save");
        assert_eq!((says(save, ACT), says(save, "tabindex")), (Some("click"), Some("-1")));
        assert_eq!(says(find(&all, "wifi"), "aria-checked"), Some("true"));
        let volume = find(&all, "volume");
        assert_eq!((volume.tag, says(volume, "value")), ("input", Some("3")));
        assert_eq!(says(volume, "aria-valuetext"), Some("3 of 10"));
        let name = find(&all, "name");
        assert_eq!((says(name, "aria-label"), &*name.text), (Some("name"), "Ada"));
        assert_eq!(says(name, ACT), Some("focus"));
        let old = find(&all, "old");
        assert_eq!((says(old, ACT), says(old, "aria-disabled")), (None, Some("true")));
        assert!(all.iter().skip(1).all(|p| all.iter().any(|a| Some(a.id) == p.parent)));
    }

    #[test]
    fn tables_and_tabs_tell_how_many_there_are() {
        let (table, row) = (Id::new("table"), Id::new("row"));
        let nodes = [
            one("table", Kind::Table).size(100, 3),
            one("row", Kind::Row).parent(table).cell(4, None).selected(true),
            one("cell", Kind::Cell).parent(row).cell(4, 1),
            one("first", Kind::Tab).selected(true).place(1, 2),
            one("second", Kind::Tab).selected(false).place(2, 2),
        ];
        let (all, _) = elements(&nodes, None);
        let (table, row, cell) = (find(&all, "table"), find(&all, "row"), find(&all, "cell"));
        assert_eq!(
            (says(table, "role"), says(table, "aria-rowcount")),
            (Some("grid"), Some("100"))
        );
        assert_eq!((says(row, "aria-rowindex"), row.parent), (Some("5"), Some(table.id)));
        assert_eq!(
            (says(cell, "role"), says(cell, "aria-colindex")),
            (Some("gridcell"), Some("2"))
        );
        let second = find(&all, "second");
        let told = (says(second, "aria-posinset"), says(second, "aria-setsize"));
        assert_eq!((told, says(second, "aria-selected")), ((Some("2"), Some("2")), Some("false")));
        let bar = all.iter().find(|p| Some(p.id) == second.parent).expect("there is a bar");
        assert_eq!(says(bar, "role"), Some("tablist"));
    }
}
