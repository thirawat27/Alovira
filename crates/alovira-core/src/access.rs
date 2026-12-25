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
    /// Replace its number.
    SetNumber(f64),
    /// One step up.
    Increment,
    /// One step down.
    Decrement,
}
