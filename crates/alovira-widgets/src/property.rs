//! Names and values that can be changed, for the side of an editor.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Cursor, Icon, Id, Rect, Response, Sense, Ui, Vec2, rect, vec2};

use crate::button::Button;
use crate::choice::Toggle;
use crate::color::ColorPicker;
use crate::combo::ComboBox;
use crate::field::TextField;
use crate::fold::collapsing;
use crate::numbers::{DragValue, Number};
use crate::tooltip::tooltip;
use crate::util::{Text, changed, one_line};

/// The part of the width that the names have at first.
const NAMES: f32 = 0.42;

/// A table with the name of each property and a widget to change it, for what is selected in an
/// editor. Groups can be folded, a field finds properties, and the line in the middle can be moved.
///
/// ```
/// use alovira_core::{Color, Ui};
/// use alovira_widgets::PropertyGrid;
///
/// struct Shape {
///     name: String,
///     x: f32,
///     visible: bool,
///     fill: Color,
/// }
///
/// fn inspect(ui: &mut Ui, s: &mut Shape) {
///     let changed = PropertyGrid::new("Shape").search().show(ui, |p| {
///         p.text("Name", &mut s.name);
///         p.group("Look", |p| {
///             p.toggle("Visible", &mut s.visible);
///             p.color("Fill", &mut s.fill);
///             // A button takes it back to 0.
///             p.usual("X", &mut s.x, &0.0, |ui, x| ui.add(alovira_widgets::DragValue::new("X", x)));
///         });
///     });
///     if changed.changed() {
///         // Draw the shape again.
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct PropertyGrid<'a> {
    name: Text<'a>,
    search: bool,
}

/// The rows of a [`PropertyGrid`].
#[non_exhaustive]
pub struct Properties<'p, 'c> {
    /// For what is no property.
    pub ui: &'p mut Ui<'c>,
    names: f32,
    /// What the user looks for, in small letters.
    wanted: String,
    /// Rows so far, for the color of every second one.
    rows: usize,
    changed: bool,
}

impl<'a> PropertyGrid<'a> {
    /// A grid. Screen readers read its name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self { name: name.into(), search: false }
    }

    /// Adds a field at the top that finds properties by their names.
    pub fn search(mut self) -> Self {
        self.search = true;
        self
    }

    /// Shows the properties. The response tells whether the user changed one.
    pub fn show(self, ui: &mut Ui, rows: impl FnOnce(&mut Properties<'_, '_>)) -> Response {
        let id = ui.name(("properties", &*self.name));
        let start = ui.cursor();
        let width = ui.available_width();
        let mut wanted: String = ui.ctx.take(id.with("wanted")).unwrap_or_default();
        if self.search {
            let words = ui.ctx.theme.words;
            ui.add(TextField::new(words.search, &mut wanted).search().width(width));
        }
        let top = ui.cursor().y;
        let part = ui.ctx.try_get::<f32>(id.with("part")).unwrap_or(NAMES);
        let spacing = std::mem::replace(&mut ui.spacing, 0.0);
        let mut p = Properties {
            ui,
            names: (part * width).round(),
            wanted: wanted.trim().to_lowercase(),
            rows: 0,
            changed: false,
        };
        rows(&mut p);
        let Properties { ui, rows, changed: new, wanted: small, .. } = p;
        ui.spacing = spacing;
        if rows == 0 && !small.is_empty() {
            let ink = ui.surface.secondary();
            let (style, words) = (ui.ctx.theme.body(), ui.ctx.theme.words);
            ui.text(words.nothing_found, &style, ink);
        }
        let end = ui.cursor();
        let all = Rect::from_min_max(start, vec2(start.x + width, end.y));
        let line = Rect::from_min_max(vec2(start.x, top), all.max);
        move_line(ui, id.with("part"), line, part);
        ui.ctx.set(id.with("wanted"), wanted);
        ui.describe(|| AccessNode::new(id, Role::Group, all, &*self.name));
        changed(Response::idle(id, all), new)
    }
}

/// The line between names and values, which can be dragged.
fn move_line(ui: &mut Ui, id: Id, area: Rect, part: f32) {
    let x = area.min.x + (part * area.width()).round();
    let grip = rect(x - 8.0, area.min.y, 8.0, area.height());
    let r = ui.interact(id, grip, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.set_cursor(Cursor::ResizeHorizontal);
        let ink = ui.surface.separator();
        ui.painter().fill(rect(x - 5.0, area.min.y, 1.0, area.height()), Corners::Sharp, ink);
    }
    if r.double_clicked {
        ui.ctx.set(id, NAMES);
    } else if r.held && r.delta.x != 0.0 {
        // From the place where it was, so that the line does not run away at the ends.
        let now = r.pointer.map_or(part, |p| (p.x + 4.0 - area.min.x) / area.width().max(1.0));
        ui.ctx.set(id, now.clamp(0.2, 0.7));
        ui.ctx.request_repaint();
    }
}

impl Properties<'_, '_> {
    /// Properties below a title that folds them. All are shown while the user looks for something.
    pub fn group(&mut self, title: &str, rows: impl FnOnce(&mut Properties<'_, '_>)) {
        let (names, wanted) = (self.names, self.wanted.clone());
        let before = (self.rows, self.changed);
        let run = |ui: &mut Ui, wanted: String| {
            let spacing = std::mem::replace(&mut ui.spacing, 0.0);
            let mut p = Properties { ui, names, wanted, rows: before.0, changed: before.1 };
            rows(&mut p);
            let after = (p.rows, p.changed);
            ui.spacing = spacing;
            after
        };
        let after = if wanted.is_empty() {
            collapsing(self.ui, title, true, |ui| run(ui, wanted))
        } else {
            // All in a group that has the name.
            let inside = title.to_lowercase().contains(&wanted);
            Some(run(self.ui, if inside { String::new() } else { wanted }))
        };
        (self.rows, self.changed) = after.unwrap_or(before);
    }

    /// Any widget as the value.
    pub fn row(&mut self, name: &str, value: impl FnOnce(&mut Ui) -> Response) -> Response {
        self.show_row(name, None, value)
    }

    fn show_row(
        &mut self,
        name: &str,
        reset: Option<&mut bool>,
        value: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        let ui = &mut *self.ui;
        let id = ui.name(("property", name));
        if !name.to_lowercase().contains(&self.wanted) {
            return Response::idle(id, Rect::from_min_size(ui.cursor(), Vec2::ZERO));
        }
        let height = ui.ctx.theme.control_height + 8.0;
        let place = ui.allocate(vec2(ui.available_width(), height));
        if self.rows % 2 == 1 {
            let ink = ui.surface.fill().fade(0.5);
            ui.painter().fill(place, Corners::Round(6.0), ink);
        }
        self.rows += 1;
        let style = ui.ctx.theme.body();
        let text = one_line(ui, name, &style, self.names - 20.0);
        let ink = ui.surface.secondary();
        let at = vec2(place.min.x + 8.0, place.center().y - 0.5 * text.size.y);
        ui.painter().text(at, &text, ink);
        let side = if reset.is_some() { height - 6.0 } else { 0.0 };
        let field = Rect::from_min_max(
            vec2(place.min.x + self.names, place.min.y + 4.0),
            vec2(place.max.x - 4.0 - side, place.max.y - 4.0),
        );
        let described = ui.ctx.described();
        let r = ui.at(id.with("value"), field, |ui| ui.row(value).inner).inner;
        ui.ctx.name_described(described, name);
        if let Some(reset) = reset {
            let words = ui.ctx.theme.words;
            let spot = rect(field.max.x + 4.0, field.min.y, side, field.height());
            let button = Button::icon_only(Icon::Undo).plain().small();
            let r = ui.at(id.with("reset"), spot, |ui| {
                let r = ui.add(button.name(format!("{}, {name}", words.reset)));
                tooltip(ui, &r, words.reset);
                r
            });
            *reset = r.inner.clicked;
        }
        self.changed |= r.changed;
        r
    }

    /// A value with a button that takes it back to the usual one while it differs.
    pub fn usual<T: PartialEq + Clone>(
        &mut self,
        name: &str,
        value: &mut T,
        usual: &T,
        widget: impl FnOnce(&mut Ui, &mut T) -> Response,
    ) -> Response {
        let mut reset = false;
        let ask = (*value != *usual).then_some(&mut reset);
        let r = self.show_row(name, ask, |ui| widget(ui, value));
        if reset {
            value.clone_from(usual);
            self.changed = true;
            self.ui.ctx.request_repaint();
        }
        changed(r, r.changed || reset)
    }

    /// A line of text.
    pub fn text(&mut self, name: &str, text: &mut String) -> Response {
        self.row(name, |ui| ui.add(TextField::new("", text).name(name.to_owned())))
    }

    /// A number that is dragged or typed.
    pub fn number<T: Number>(&mut self, name: &str, value: &mut T) -> Response {
        self.row(name, |ui| ui.add(DragValue::new(name, value).width(ui.available_width())))
    }

    /// A switch.
    pub fn toggle(&mut self, name: &str, on: &mut bool) -> Response {
        self.row(name, |ui| ui.add(Toggle::new(name, on).hide_label()))
    }

    /// One of some options.
    pub fn choice<S: AsRef<str>>(
        &mut self,
        name: &str,
        selected: &mut usize,
        options: &[S],
    ) -> Response {
        self.row(name, |ui| {
            let width = ui.available_width();
            ui.add(ComboBox::new(name, selected, options).width(width))
        })
    }

    /// A color.
    pub fn color(&mut self, name: &str, color: &mut Color) -> Response {
        self.row(name, |ui| ui.add(ColorPicker::new(name, color).alpha().hex_field()))
    }

    /// A text that cannot be changed.
    pub fn value(&mut self, name: &str, text: &str) -> Response {
        self.row(name, |ui| {
            let id = ui.name("value");
            let style = ui.ctx.theme.body();
            let text = one_line(ui, text, &style, ui.available_width());
            let height = ui.ctx.theme.control_height;
            let place = ui.allocate(vec2(text.size.x, height));
            let ink = ui.surface.text();
            let at = vec2(place.min.x, place.center().y - 0.5 * text.size.y);
            ui.painter().text(at, &text, ink);
            ui.describe(|| AccessNode::new(id, Role::Label, place, name).value(text.text()));
            Response::idle(id, place)
        })
    }
}
