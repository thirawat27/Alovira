//! What screen readers and the inspector learn of the widgets.

use std::sync::Arc;

use super::layers::Turned;
use super::{Context, Order};
use crate::access::{AccessNode, AccessRequest, Role};
use crate::geometry::{Rect, Vec2};
use crate::id::Id;
use crate::text::TextLayout;

/// The texts of a region in which the user can select them.
#[doc(hidden)]
pub struct Texts {
    layer: (Order, Id),
    turned: Option<Turned>,
    all: Vec<(Vec2, Arc<TextLayout>)>,
}

/// A part of the window of which the user can bring more into sight.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Movable {
    /// Where it is.
    pub area: Rect,
    /// Whether it goes on sideways, and up and down.
    pub moves: [bool; 2],
    /// How large the content is shown, which the user can change unless it is 1.
    pub zoom: f32,
}

impl Movable {
    /// An area that scrolls sideways, and up and down.
    pub fn new(area: Rect, moves: [bool; 2]) -> Self {
        Self { area, moves, zoom: 1.0 }
    }

    /// Lets the user zoom, and tells how large everything is now.
    pub fn zoomed(mut self, zoom: f32) -> Self {
        self.zoom = zoom;
        self
    }
}

impl Context {
    /// Whether somebody listens to the description.
    pub fn accessibility(&self) -> bool {
        self.access_on
    }

    /// Turns the description for screen readers on or off.
    pub fn set_accessibility(&mut self, on: bool) {
        self.access_on = on;
    }

    /// Whether the inspector is shown.
    pub fn inspecting(&self) -> bool {
        self.inspecting
    }

    /// Shows or hides the inspector, which tells developers what the pointer is on, how large it
    /// is, and how long the last frame took.
    pub fn set_inspecting(&mut self, on: bool) {
        if on != self.inspecting {
            self.inspecting = on;
            self.request_repaint();
        }
    }

    /// Adds a description, when somebody listens.
    pub fn describe(&mut self, node: impl FnOnce() -> AccessNode) {
        if (self.access_on || self.inspecting) && self.hidden == 0 {
            let mut n = node();
            n.layer = self.current;
            n.rect = self.in_window(n.rect);
            self.access_nodes.push(n);
        }
    }

    /// Number of descriptions so far in this frame.
    pub fn described(&self) -> usize {
        self.access_nodes.len()
    }

    /// Names everything that was described since then and has no name yet.
    pub fn name_described(&mut self, since: usize, name: &str) {
        let later = self.access_nodes.iter_mut().skip(since);
        later.filter(|n| n.name.is_empty()).for_each(|n| n.name = name.into());
    }

    /// The descriptions since then, to add what only the outside knows, such as
    /// [`AccessNode::parent`].
    pub fn described_since(&mut self, since: usize) -> &mut [AccessNode] {
        let since = since.min(self.access_nodes.len());
        &mut self.access_nodes[since..]
    }

    /// Makes what was described since then a part of something, unless it belongs elsewhere already or lies
    /// on another layer.
    pub fn describe_parts(&mut self, since: usize, of: Id) {
        let layer = self.current;
        for n in self.described_since(since) {
            if n.parent.is_none() && n.id != of && n.layer == layer {
                n.parent = Some(of);
            }
        }
    }

    /// Tells which one of how many each item of an open menu is.
    pub(super) fn count_items(&mut self) {
        let mut menus: Vec<((Order, Id), usize, usize)> = Vec::new();
        for at_end in [false, true] {
            for n in self.access_nodes.iter_mut().filter(|n| n.role == Role::MenuItem) {
                let at = menus.iter().position(|m| m.0 == n.layer).unwrap_or_else(|| {
                    menus.push((n.layer, 0, 0));
                    menus.len() - 1
                });
                let menu = &mut menus[at];
                if at_end {
                    menu.2 += 1;
                    n.place = n.place.or(Some((menu.2, menu.1)));
                } else {
                    menu.1 += 1;
                }
            }
        }
    }

    /// Descriptions of this frame so far.
    pub fn access_nodes(&self) -> &[AccessNode] {
        &self.access_nodes
    }

    /// Tells that the user can bring more of an area into sight, when somebody listens.
    pub fn describe_movable(&mut self, movable: Movable) {
        if self.access_on && self.hidden == 0 {
            let area = self.in_window(movable.area);
            self.movable.push(Movable { area, ..movable });
        }
    }

    /// The areas of this frame of which the user can bring more into sight.
    pub fn movable_areas(&self) -> &[Movable] {
        &self.movable
    }

    /// Notes the texts of what follows, until [`Context::end_texts`] gets what this returns.
    #[doc(hidden)]
    pub fn begin_texts(&mut self) -> Option<Texts> {
        let new = Texts { layer: self.current, turned: self.turned, all: Vec::new() };
        self.texts.replace(new)
    }

    /// Whether somebody wants to know the texts, also those out of sight.
    #[doc(hidden)]
    pub fn notes_texts(&self) -> bool {
        self.texts.is_some()
    }

    /// The texts since [`Context::begin_texts`], with their places.
    #[doc(hidden)]
    pub fn end_texts(&mut self, before: Option<Texts>) -> Vec<(Vec2, Arc<TextLayout>)> {
        std::mem::replace(&mut self.texts, before).map_or(Vec::new(), |t| t.all)
    }

    pub(crate) fn add_text(&mut self, origin: Vec2, text: &Arc<TextLayout>) {
        let (layer, turned, hidden) = (self.current, self.turned, self.hidden > 0);
        // What is turned within has places of its own, and what floats is read on its own.
        if let Some(t) = self.texts.as_mut().filter(|t| (t.layer, t.turned) == (layer, turned))
            && !hidden
        {
            t.all.push((origin, text.clone()));
        }
    }

    /// Hands a request of a screen reader to the next frame.
    pub fn access_request(&mut self, id: Id, request: AccessRequest) {
        self.access_requests.push((id, request));
    }

    /// Takes the first request for a widget that matches.
    pub fn take_access(
        &mut self,
        id: Id,
        wanted: impl Fn(&AccessRequest) -> bool,
    ) -> Option<AccessRequest> {
        let at = self.access_requests.iter().position(|(i, r)| *i == id && wanted(r))?;
        Some(self.access_requests.remove(at).1)
    }
}
