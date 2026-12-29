//! Choosing a font or an icon.

use std::sync::Arc;

use alovira_core::{Icon, Id, Rect, Response, Sense, Ui, Vec2, Widget, vec2};

use crate::combo::ComboBox;
use crate::field::TextField;
use crate::palette::say_empty;
use crate::popup::{MenuButton, close_shown};
use crate::scroll::Scroll;
use crate::search::{Found, LOOSE};
use crate::util::{Text, fade, offer_hand};

/// Chooses one of the font families of the system and of the program. It fits to
/// [`Theme::font`](alovira_core::Theme::font), and to [`Font::named`](alovira_core::Font::named).
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::FontPicker;
///
/// fn look(ui: &mut Ui) {
///     let mut font = ui.ctx.theme.font.clone();
///     if ui.add(FontPicker::new("Font", &mut font)).changed {
///         ui.ctx.theme.font = font;
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct FontPicker<'a> {
    name: Text<'a>,
    font: &'a mut Option<String>,
    width: f32,
}

impl<'a> FontPicker<'a> {
    /// A choice of a font, or of the usual one, which is `None`.
    pub fn new(name: impl Into<Text<'a>>, font: &'a mut Option<String>) -> Self {
        Self { name: name.into(), font, width: 240.0 }
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl Widget for FontPicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        /// Looking through all fonts takes a moment, so all pickers share the list.
        type Names = Arc<Vec<String>>;
        let key = Id::new("font families");
        let usual = ui.ctx.theme.words.usual_font;
        let names = ui.ctx.try_get::<Names>(key).filter(|n| n[0] == usual);
        let names = names.unwrap_or_else(|| {
            let mut all = vec![usual.to_owned()];
            all.extend(ui.ctx.text.families());
            Arc::new(all)
        });
        ui.ctx.set(key, names.clone());
        let now = self.font.as_ref();
        // One that is not there has the look of the usual one.
        let place = now.and_then(|f| names[1..].iter().position(|n| n == f)).map_or(0, |i| i + 1);
        let mut chosen = place;
        let r = ComboBox::new(self.name, &mut chosen, &names).width(self.width).show(ui);
        if r.clicked {
            // It opens. Fonts may have been added since the list was made.
            ui.ctx.take::<Names>(key);
        }
        if r.changed {
            *self.font = (chosen > 0).then(|| names[chosen].clone());
        }
        r
    }
}

/// Chooses an icon from a list that is searched by typing, such as `alovira_icons::ALL`.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::IconPicker;
///
/// const ICONS: &[(&str, Icon)] = &[("HOME", Icon::Home), ("MAIL", Icon::Mail)];
///
/// fn folder(ui: &mut Ui, icon: &mut Icon) {
///     ui.add(IconPicker::new("Icon", icon, ICONS));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct IconPicker<'a> {
    name: Text<'a>,
    icon: &'a mut Icon,
    icons: &'a [(&'a str, Icon)],
}

#[derive(Clone, Default)]
struct Search {
    query: String,
    found: Found,
}

impl<'a> IconPicker<'a> {
    /// Side of the square of an icon.
    const CELL: f32 = 40.0;
    const COLUMNS: usize = 7;

    /// A choice from these icons, each with a name to find it by.
    pub fn new(
        name: impl Into<Text<'a>>,
        icon: &'a mut Icon,
        icons: &'a [(&'a str, Icon)],
    ) -> Self {
        Self { name: name.into(), icon, icons }
    }

    /// Shows the field and the icons that were found. Returns the one that was clicked.
    fn show_icons(&self, ui: &mut Ui, id: Id) -> Option<Icon> {
        let mut s: Search = ui.ctx.take(id).unwrap_or_default();
        let width = ui.available_width();
        let hint = ui.ctx.theme.words.search;
        ui.add(TextField::new(hint, &mut s.query).search().width(width));
        ui.space(4.0);
        // The names of constants have lines where one types spaces.
        s.found.search(self.icons, &s.query, |(name, icon)| (icon.label(), *name), LOOSE - 1);
        let found = &s.found.places;
        let mut chosen = None;
        if found.is_empty() {
            let empty = ui.ctx.theme.words.nothing_found;
            say_empty(ui, vec2(width, Self::CELL), empty);
        } else {
            let rows = found.len().div_ceil(Self::COLUMNS);
            ui.spacing = 0.0;
            let height = Self::CELL * rows.min(6) as f32;
            let area = Scroll::vertical().id("icons").height(height).bar_inset(1.0);
            area.show_rows(ui, Self::CELL, rows, |ui, rows| {
                for row in rows {
                    let line = ui.allocate(vec2(ui.available_width(), Self::CELL));
                    let from = row * Self::COLUMNS;
                    let cells = found[from..].iter().take(Self::COLUMNS).enumerate();
                    for (column, place) in cells {
                        let at = line.min + vec2(Self::CELL * column as f32, 0.0);
                        let cell = Rect::from_min_size(at, Vec2::splat(Self::CELL));
                        if self.show_icon(ui, id.with(place), cell, self.icons[*place].1) {
                            chosen = Some(self.icons[*place].1);
                        }
                    }
                }
            });
        }
        ui.ctx.set(id, s);
        chosen
    }

    /// Returns whether it was clicked.
    fn show_icon(&self, ui: &mut Ui, id: Id, cell: Rect, icon: Icon) -> bool {
        use alovira_core::access::{AccessNode, Role};
        let r = ui.interact(id, cell, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let on = *self.icon == icon;
        let hover = fade(ui.ctx, id, r.hovered || on);
        let (s, place) = (ui.surface, cell.shrink(2.0));
        let corners = ui.ctx.theme.corners(9.0, place.size());
        let ink = if on { ui.ctx.theme.accent } else { s.text() };
        let mut painter = ui.painter();
        painter.fill(place, corners, s.fill().fade(hover));
        painter.icon(cell.center(), 20.0, icon, ink);
        ui.focus_ring(id, place, corners);
        ui.describe(|| AccessNode::new(id, Role::Button, cell, icon.label()).selected(on));
        crate::tooltip::tooltip(ui, &r, icon.label());
        r.clicked
    }
}

impl Widget for IconPicker<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("icon picker", &*self.name));
        let button = MenuButton::icon_only(*self.icon).name(&*self.name);
        let button = button.menu_width(Self::CELL * Self::COLUMNS as f32 + 16.0);
        let shown = |ui: &mut Ui| {
            let chosen = self.show_icons(ui, id);
            if chosen.is_some() {
                close_shown(ui);
            }
            chosen
        };
        let (mut r, chosen) = button.show_with_button(ui, shown);
        if let Some(icon) = chosen.flatten().filter(|i| i != self.icon) {
            *self.icon = icon;
            r.changed = true;
        }
        r
    }
}
