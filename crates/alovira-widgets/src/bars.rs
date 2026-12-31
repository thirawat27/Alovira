//! Bars at the edges of a window.

mod ribbon;
mod status;
mod tools;

pub use self::ribbon::Ribbon;
pub use self::status::StatusBar;
pub use self::tools::Toolbar;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Id, Rect};

/// What a screen reader says about a tool. One that stays on tells whether it is.
fn tool_node(id: Id, spot: Rect, name: &str, (on, disabled): (Option<bool>, bool)) -> AccessNode {
    let node = AccessNode::new(id, Role::Button, spot, name).disabled(disabled);
    match on {
        Some(on) => node.toggled(on),
        None => node,
    }
}
