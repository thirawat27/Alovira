//! What a person sees and does, found by the names that screen readers say.

use alovira_core::access::AccessNode;
use alovira_core::context::Repaint;
use alovira_core::input::{Event, Key};
use alovira_core::{Context, Rect, Ui};

use crate::common::Sim;

// Not every test uses all of it.
#[allow(dead_code)]
impl<S> Sim<S> {
    pub fn new(state: S, page: fn(&mut Ui, &mut S)) -> Self {
        let mut ctx = Context::default();
        ctx.set_accessibility(true);
        // Long enough for everything that opens or closes.
        Self::start(ctx, 60, state, page)
    }

    pub fn key(&mut self, key: Key) {
        self.frame([Event::Key(key)]);
        self.idle(60);
    }

    pub fn find(&self, name: &str) -> Option<&AccessNode> {
        self.out.access.as_ref().expect("it is on").iter().find(|n| n.name == name)
    }

    pub fn rect(&self, name: &str) -> Rect {
        self.find(name).unwrap_or_else(|| panic!("no {name:?}")).rect
    }

    /// Nothing moves any more, so the window may sleep.
    pub fn rests(&mut self) {
        self.idle(180);
        assert_eq!(self.out.repaint, Repaint::Wait);
    }
}
