//! What screen readers and other assistive technology see.

use crate::context::Order;
use crate::geometry::Rect;
use crate::id::Id;

/// What kind of thing a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
#[non_exhaustive]
pub enum Role {
    Label,
    Heading,
    Button,
    Link,
    Switch,
    CheckBox,
    Radio,
    Slider,
    SpinButton,
    Tab,
    MenuItem,
    ComboBox,
    TextInput,
    MultilineTextInput,
    SearchInput,
    PasswordInput,
    Progress,
    Meter,
    ColorWell,
    Image,
    ListItem,
    Group,
    /// Its rows lie in it, see [`AccessNode::parent`].
    Table,
    /// A row of a table, with its cells in it.
    Row,
    Cell,
    /// The title of a column.
    ColumnHeader,
    Tree,
    /// A line of a tree, which tells how deep it lies with [`AccessNode::level`].
    TreeItem,
}

/// Number of a control together with its limits.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct NumericValue {
    /// Current number.
    pub now: f64,
    /// Smallest number.
    pub min: f64,
    /// Largest number.
    pub max: f64,
    /// Change of one step.
    pub step: f64,
}

impl NumericValue {
    /// A number, its limits, and how far one step goes.
    pub const fn new(now: f64, min: f64, max: f64, step: f64) -> Self {
        Self { now, min, max, step }
    }
}

/// Description of one widget.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AccessNode {
    /// The widget.
    pub id: Id,
    /// What it is.
    pub role: Role,
    /// Place in the window.
    pub rect: Rect,
    /// Name that is read out.
    pub name: String,
    /// Value in words.
    pub value: Option<String>,
    /// Value as a number.
    pub number: Option<NumericValue>,
    /// On or off.
    pub toggled: Option<bool>,
    /// Chosen among its neighbours.
    pub selected: Option<bool>,
    /// Open or closed.
    pub expanded: Option<bool>,
    /// Cannot be used now.
    pub disabled: bool,
    /// Can get the keyboard focus.
    pub focusable: bool,
    /// The layer it lies on.
    pub layer: (Order, Id),
    /// What it is a part of, such as the table of a row. That has to be described in the same frame.
    pub parent: Option<Id>,
    /// How important a heading is, or how deep a line of a tree lies. Both begin with 1.
    pub level: Option<usize>,
    /// Which one of how many it is, such as `(3, 10)`. The first one is 1.
    pub place: Option<(usize, usize)>,
    /// How many rows and columns a table has, also those out of sight.
    pub size: Option<(usize, usize)>,
    /// The row and the column of a cell. Both begin with 0. Rows and titles have only one of them.
    pub cell: (Option<usize>, Option<usize>),
    /// Where the selection in the value begins, and where the caret is, in bytes.
    pub selection: Option<(usize, usize)>,
    /// What else there is to say about it, such as the text of its tooltip.
    pub hint: Option<String>,
}

impl AccessNode {
    /// A node without any state.
    pub fn new(id: Id, role: Role, rect: Rect, name: impl Into<String>) -> Self {
        Self {
            id,
            role,
            rect,
            name: name.into(),
            value: None,
            number: None,
            toggled: None,
            selected: None,
            expanded: None,
            disabled: false,
            focusable: false,
            layer: (Order::Content, id),
            parent: None,
            level: None,
            place: None,
            size: None,
            cell: (None, None),
            selection: None,
            hint: None,
        }
    }

    /// Sets the value in words.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = Some(v.into());
        self
    }

    /// Sets the value as a number.
    pub fn number(mut self, now: f64, min: f64, max: f64, step: f64) -> Self {
        self.number = Some(NumericValue::new(now, min, max, step));
        self
    }

    /// Sets whether it is on.
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    /// Sets whether it is the chosen one.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = Some(on);
        self
    }

    /// Sets whether it cannot be used now.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }

    /// Sets whether it is open.
    pub fn expanded(mut self, on: bool) -> Self {
        self.expanded = Some(on);
        self
    }

    /// Sets what it is a part of.
    pub fn parent(mut self, id: Id) -> Self {
        self.parent = Some(id);
        self
    }

    /// Sets how important a heading is, or how deep a line of a tree lies, from 1.
    pub fn level(mut self, level: usize) -> Self {
        self.level = Some(level);
        self
    }

    /// Sets which one of how many it is, from 1.
    pub fn place(mut self, this: usize, of: usize) -> Self {
        self.place = Some((this, of));
        self
    }

    /// Sets how many rows and columns a table has.
    pub fn size(mut self, rows: usize, columns: usize) -> Self {
        self.size = Some((rows, columns));
        self
    }

    /// Sets the row and the column, from 0.
    pub fn cell(mut self, row: impl Into<Option<usize>>, column: impl Into<Option<usize>>) -> Self {
        self.cell = (row.into(), column.into());
        self
    }

    /// Sets where the selection in the value begins, and where the caret is, in bytes.
    pub fn selection(mut self, from: usize, caret: usize) -> Self {
        self.selection = Some((from, caret));
        self
    }

    /// Sets what else there is to say about it.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// Something a screen reader asks a widget to do.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AccessRequest {
    /// Press it.
    Click,
    /// Give it the keyboard focus.
    Focus,
    /// Replace its text.
    SetText(String),
    /// Select its text from the first byte to the second, where the caret goes.
    Select(usize, usize),
    /// Replace its number.
    SetNumber(f64),
    /// One step up.
    Increment,
    /// One step down.
    Decrement,
}
