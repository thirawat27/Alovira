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

/// Squares in rows, which are found by typing.
#[derive(Clone, Copy)]
pub(crate) struct Squares {
    /// Side of a square.
    pub(crate) cell: f32,
    pub(crate) columns: usize,
}

#[derive(Clone, Default)]
struct Search {
    query: String,
    found: Found,
}

impl Squares {
    /// Most rows without scrolling.
    const ROWS: usize = 6;

    /// Width of a menu with them.
    pub(crate) fn menu_width(self) -> f32 {
        self.cell * self.columns as f32 + 16.0
    }

    /// Shows a field and the items that were found. `texts` are the label of one and further words that
    /// find it. Returns the place of the one for which `show` says that it was clicked.
    pub(crate) fn show<'t, T>(
        self,
        ui: &mut Ui,
        id: Id,
        items: &'t [T],
        texts: impl Fn(&'t T) -> (&'t str, &'t str),
        mut show: impl FnMut(&mut Ui, Id, Rect, &'t T) -> bool,
    ) -> Option<usize> {
        let mut s: Search = ui.ctx.take(id).unwrap_or_default();
        let width = ui.available_width();
        let hint = ui.ctx.theme.words.search;
        ui.add(TextField::new(hint, &mut s.query).search().width(width));
        ui.space(4.0);
        s.found.search(items, &s.query, texts, LOOSE - 1);
        let found = &s.found.places;
        let mut chosen = None;
        if found.is_empty() {
            let empty = ui.ctx.theme.words.nothing_found;
            say_empty(ui, vec2(width, self.cell), empty);
        } else {
            let rows = found.len().div_ceil(self.columns);
            ui.spacing = 0.0;
            let height = self.cell * rows.min(Self::ROWS) as f32;
            let area = Scroll::vertical().id("squares").height(height).bar_inset(1.0);
            area.show_rows(ui, self.cell, rows, |ui, rows| {
                for row in rows {
                    let line = ui.allocate(vec2(ui.available_width(), self.cell));
                    let cells = found[row * self.columns..].iter().take(self.columns);
                    for (column, place) in cells.enumerate() {
                        let at = line.min + vec2(self.cell * column as f32, 0.0);
                        let cell = Rect::from_min_size(at, Vec2::splat(self.cell));
                        if show(ui, id.with(place), cell, &items[*place]) {
                            chosen = Some(*place);
                        }
                    }
                }
            });
        }
        ui.ctx.set(id, s);
        chosen
    }
}

impl<'a> IconPicker<'a> {
    const SQUARES: Squares = Squares { cell: 40.0, columns: 7 };

    /// A choice from these icons, each with a name to find it by.
    pub fn new(
        name: impl Into<Text<'a>>,
        icon: &'a mut Icon,
        icons: &'a [(&'a str, Icon)],
    ) -> Self {
        Self { name: name.into(), icon, icons }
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

impl<'a> Widget for IconPicker<'a> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("icon picker", &*self.name));
        let button = MenuButton::icon_only(*self.icon).name(&*self.name);
        let button = button.menu_width(Self::SQUARES.menu_width());
        let shown = |ui: &mut Ui| {
            let icons = self.icons;
            // The names of constants have lines where one types spaces.
            let texts = |(name, icon): &(&'a str, Icon)| (icon.label(), *name);
            let show = |ui: &mut Ui, id, cell, (_, icon): &(&str, Icon)| {
                self.show_icon(ui, id, cell, *icon)
            };
            let chosen = Self::SQUARES.show(ui, id, icons, texts, show);
            if chosen.is_some() {
                close_shown(ui);
            }
            chosen.map(|i| icons[i].1)
        };
        let (mut r, chosen) = button.show_with_button(ui, shown);
        if let Some(icon) = chosen.flatten().filter(|i| i != self.icon) {
            *self.icon = icon;
            r.changed = true;
        }
        r
    }
}
