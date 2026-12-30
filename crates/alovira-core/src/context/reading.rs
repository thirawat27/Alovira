//! What screen readers and the inspector learn of the widgets.

use super::Context;
use crate::access::{AccessNode, AccessRequest};
use crate::geometry::Rect;
use crate::id::Id;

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

    /// Descriptions of this frame so far.
    pub fn access_nodes(&self) -> &[AccessNode] {
        &self.access_nodes
    }

    /// Tells that the content of an area can be moved into sight sideways, and up and down.
    pub fn describe_scrolling(&mut self, area: Rect, moves: [bool; 2]) {
        if self.access_on && self.hidden == 0 {
            let area = self.in_window(area);
            self.scrolled.push((area, moves));
        }
    }

    /// Areas of this frame that scroll sideways, and up and down.
    pub fn scrolling_areas(&self) -> &[(Rect, [bool; 2])] {
        &self.scrolled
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
