//! Cards and buttons for a choice.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Corners, Icon, Id, Rect, Response, Sense, TextLayout, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::Button;
use crate::card::card;
use crate::press::press;
use crate::status::Badge;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, joined, offer_hand, one_line, room, semibold};

/// Radio buttons as large as cards, for a choice that needs more than a word.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::ChoiceCards;
///
/// fn backup(ui: &mut Ui, how: &mut usize) {
///     let cards = ChoiceCards::new(how)
///         .card("Every night", "While the computer sleeps").icon(Icon::Moon)
///         .card("By hand", "Only when you ask for it").note("Uses no power");
///     ui.add(cards);
/// }
/// ```
#[derive(Debug)]
#[must_use = "they only appear with `ui.add`"]
pub struct ChoiceCards<'a> {
    selected: &'a mut usize,
    cards: Vec<Choice<'a>>,
    columns: Option<usize>,
}

#[derive(Clone, Debug)]
struct Choice<'a> {
    title: Text<'a>,
    text: Text<'a>,
    note: Text<'a>,
    icon: Option<Icon>,
}

/// The title, the text and the note of a card, as they wrap in it.
struct Lines([Option<Arc<TextLayout>>; 3]);

impl Lines {
    const GAP: f32 = 3.0;

    fn there(&self) -> impl Iterator<Item = &Arc<TextLayout>> {
        self.0.iter().flatten()
    }

    fn height(&self) -> f32 {
        self.there().map(|l| l.size.y + Self::GAP).sum::<f32>() - Self::GAP
    }
}

impl Choice<'_> {
    const PADDING: f32 = 15.0;
    /// Room for the icon.
    const ICON: f32 = 34.0;
    /// Side of the mark in the corner of the chosen one.
    const MARK: f32 = 20.0;

    fn lay_out(&self, ui: &mut Ui, width: f32) -> Lines {
        let beside = Self::MARK + 8.0 + if self.icon.is_some() { Self::ICON } else { 0.0 };
        let room = Some((width - 2.0 * Self::PADDING - beside).max(24.0));
        let (bold, small) = (semibold(ui.ctx.theme.body_size), ui.ctx.theme.caption());
        let title = ui.layout_text(&self.title, &bold, room);
        let mut more =
            |text: &str, style| (!text.is_empty()).then(|| ui.layout_text(text, style, room));
        Lines([Some(title), more(&self.text, &small), more(&self.note, &bold)])
    }

    /// Shows the card, which is `on` when it is the chosen one. Returns whether it was clicked.
    fn show(&self, ui: &mut Ui, id: Id, place: Rect, on: bool, lines: &Lines) -> bool {
        let r = ui.interact(id, place, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let on = on || r.clicked;
        let p = press(ui, &r, 0.25);
        let chosen = fade(ui.ctx, id.with("chosen"), on);
        let (s, accent, area) = (ui.surface, ui.ctx.theme.accent, p.rect);
        let corners = ui.ctx.theme.corners(16.0, area.size());
        let corner =
            vec2(area.max.x - Self::PADDING - Self::MARK, area.min.y + Self::PADDING - 1.0);
        let mark = Rect::from_min_size(corner, Vec2::splat(Self::MARK));
        let fill = s.fill().fade(0.7 + 0.5 * p.hover).lerp(accent.alpha(0.12), chosen);
        let mut painter = ui.painter();
        painter.fill(area, corners, fill);
        painter.stroke(area, corners, 1.0 + 0.8 * chosen, s.separator().lerp(accent, chosen));
        painter.stroke(mark, Corners::Capsule, 1.5, s.tertiary().fade(1.0 - chosen));
        painter.fill(mark, Corners::Capsule, accent.fade(chosen));
        painter.icon(mark.center(), 12.0, Icon::Check, accent.contrasting().fade(chosen));

        let mut at = area.min + Vec2::splat(Self::PADDING);
        if let Some(icon) = self.icon {
            let first = lines.there().next().map_or(0.0, |l| l.size.y);
            let ink = s.secondary().lerp(accent, chosen);
            painter.icon(at + vec2(11.0, 0.5 * first), 21.0, icon, ink);
            at.x += Self::ICON;
        }
        for (line, ink) in lines.0.iter().zip([s.text(), s.secondary(), s.text()]) {
            if let Some(line) = line {
                painter.text(at, line, ink);
                at.y += line.size.y + Lines::GAP;
            }
        }
        ui.focus_ring(id, place, corners);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Radio, place, &*self.title);
            node.toggled(on).value(joined([&self.text, &self.note]))
        });
        r.clicked
    }
}

impl<'a> ChoiceCards<'a> {
    /// The card at `selected` is the chosen one. Add cards with [`ChoiceCards::card`].
    pub fn new(selected: &'a mut usize) -> Self {
        Self { selected, cards: Vec::new(), columns: None }
    }

    /// Adds a card. Its text may be empty.
    pub fn card(mut self, title: impl Into<Text<'a>>, text: impl Into<Text<'a>>) -> Self {
        self.cards.push(Choice {
            title: title.into(),
            text: text.into(),
            note: "".into(),
            icon: None,
        });
        self
    }

    /// Gives the last card an icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        if let Some(card) = self.cards.last_mut() {
            card.icon = Some(icon);
        }
        self
    }

    /// Gives the last card a bold line at its end, such as what it costs.
    pub fn note(mut self, note: impl Into<Text<'a>>) -> Self {
        if let Some(card) = self.cards.last_mut() {
            card.note = note.into();
        }
        self
    }

    /// How many cards are side by side. Without this there are as many as fit.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }
}

impl Widget for ChoiceCards<'_> {
    /// The response is `changed` when the user chose another card.
    fn show(self, ui: &mut Ui) -> Response {
        const GAP: f32 = 12.0;
        /// A card gets no narrower than this beside another one, unless the program asks for it.
        const NARROW: f32 = 210.0;
        let id = ui.name("choice cards");
        let width = ui.available_width();
        let fitting = ((width + GAP) / (NARROW + GAP)) as usize;
        let columns = self.columns.unwrap_or(fitting).min(self.cards.len()).max(1);
        let each = (width + GAP) / columns as f32 - GAP;
        let each = each.max(2.0 * Choice::PADDING);
        let lines: Vec<Lines> = self.cards.iter().map(|c| c.lay_out(ui, each)).collect();
        // All cards of a row are as high as the highest one.
        let heights: Vec<f32> = lines
            .chunks(columns)
            .map(|row| row.iter().map(Lines::height).fold(0.0, f32::max) + 2.0 * Choice::PADDING)
            .collect();
        let whole = heights.iter().map(|h| h + GAP).sum::<f32>() - GAP;
        let area = ui.allocate(vec2(width, whole));

        let before = *self.selected;
        let mut at = area.min;
        for (i, (card, lines)) in self.cards.iter().zip(&lines).enumerate() {
            let height = heights[i / columns];
            let place = Rect::from_min_size(at, vec2(each, height));
            let place = place.snap(ui.ctx.pixels_per_point());
            if card.show(ui, id.with(i), place, i == *self.selected, lines) {
                *self.selected = i;
            }
            at.x += each + GAP;
            if (i + 1) % columns == 0 {
                at = vec2(area.min.x, at.y + height + GAP);
            }
        }
        let changed = *self.selected != before;
        if changed {
            // The one that was chosen may be drawn already.
            ui.ctx.request_relayout();
        }
        Response { changed, ..Response::idle(id, area) }
    }
}

/// Buttons in one bar, each of which is on or off on its own.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::ToggleGroup;
///
/// fn shown(ui: &mut Ui, on: &mut [bool; 2]) {
///     ui.add(ToggleGroup::new(on, &[(Icon::Star, "Marked"), (Icon::Photo, "Pictures")]));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct ToggleGroup<'a> {
    on: &'a mut [bool],
    items: &'a [(Icon, &'a str)],
}

impl<'a> ToggleGroup<'a> {
    /// One button for each icon and its name, as long as there is a place in `on` for it.
    pub fn new(on: &'a mut [bool], items: &'a [(Icon, &'a str)]) -> Self {
        Self { on, items }
    }
}

impl Widget for ToggleGroup<'_> {
    /// The response is `changed` when the user turned one on or off.
    fn show(self, ui: &mut Ui) -> Response {
        const PADDING: f32 = 3.0;
        const WIDTH: f32 = 40.0;
        let count = self.items.len().min(self.on.len());
        let id = ui.name(("toggle group", count));
        let each = WIDTH.min((room(ui) - 2.0 * PADDING) / count.max(1) as f32);
        let size = vec2(each * count as f32 + 2.0 * PADDING, ui.ctx.theme.control_height);
        let mut all = Response::idle(id, ui.allocate(size));
        let bar = all.rect;
        let corners = ui.ctx.theme.corners(Corners::Capsule, bar.size());
        let inside = corners.concentric(PADDING);
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        ui.painter().fill(bar, corners, s.fill());
        for (i, ((icon, name), on)) in self.items.iter().zip(self.on).enumerate() {
            let x = bar.min.x + PADDING + each * i as f32;
            let place = rect(x, bar.min.y + PADDING, each, bar.height() - 2.0 * PADDING);
            let r = ui.interact(id.with(i), place, Sense::Click);
            ui.focusable(&r);
            offer_hand(ui, &r);
            *on ^= r.clicked;
            all.changed |= r.clicked;
            let lit = fade(ui.ctx, r.id.with("on"), *on);
            let hover = fade(ui.ctx, r.id.with("hover"), r.hovered);
            let plate = place.expand2(vec2(-1.0, 0.0));
            let mut painter = ui.painter();
            painter.fill(plate, inside, s.fill().fade(hover).lerp(accent, lit));
            painter.icon(place.center(), 17.0, *icon, s.text().lerp(accent.contrasting(), lit));
            ui.focus_ring(r.id, plate, inside);
            ui.describe(|| AccessNode::new(r.id, Role::Button, place, *name).toggled(*on));
            tooltip(ui, &r, name);
        }
        all
    }
}

/// What one pays for something, and what is part of it.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::PriceCard;
///
/// fn ticket(ui: &mut Ui) -> bool {
///     let day = PriceCard::new("Day ticket", "$12").per("a person").text("From nine to six.");
///     let day = day.feature("All halls").feature("A map").missing("The night tour");
///     ui.add(day.badge("Popular").highlighted().action("Buy")).clicked()
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a card only appears with `ui.add`"]
pub struct PriceCard<'a> {
    name: Text<'a>,
    price: Text<'a>,
    per: Text<'a>,
    text: Text<'a>,
    /// Each with whether one gets it.
    features: Vec<(Text<'a>, bool)>,
    badge: Option<Text<'a>>,
    highlighted: bool,
    action: Option<Text<'a>>,
}

impl<'a> PriceCard<'a> {
    /// A card for something of this name. The price is any text, such as "Free".
    pub fn new(name: impl Into<Text<'a>>, price: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            price: price.into(),
            per: "".into(),
            text: "".into(),
            features: Vec::new(),
            badge: None,
            highlighted: false,
            action: None,
        }
    }

    /// Small words after the price, such as "a month".
    pub fn per(mut self, per: impl Into<Text<'a>>) -> Self {
        self.per = per.into();
        self
    }

    /// More about it, below the name.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Adds something that one gets.
    pub fn feature(mut self, text: impl Into<Text<'a>>) -> Self {
        self.features.push((text.into(), true));
        self
    }

    /// Adds something that one does not get.
    pub fn missing(mut self, text: impl Into<Text<'a>>) -> Self {
        self.features.push((text.into(), false));
        self
    }

    /// Puts a few words on a plate beside the name.
    pub fn badge(mut self, text: impl Into<Text<'a>>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Draws a colored frame around it, so that it stands out among others.
    pub fn highlighted(mut self) -> Self {
        self.highlighted = true;
        self
    }

    /// Adds a button at the end.
    pub fn action(mut self, label: impl Into<Text<'a>>) -> Self {
        self.action = Some(label.into());
        self
    }

    fn show_name(&mut self, ui: &mut Ui) {
        let id = ui.name(("price card", &*self.name));
        let (badge, style) = (self.badge.take(), semibold(ui.ctx.theme.body_size + 2.0));
        ui.row(|ui| {
            let part = if badge.is_some() { 0.6 } else { 1.0 };
            let name = one_line(ui, &self.name, &style, part * ui.available_width());
            let (place, ink) = (ui.allocate(name.size), ui.surface.text());
            ui.painter().text(place.min, &name, ink);
            ui.describe(|| AccessNode::new(id, Role::Heading, place, &*self.name));
            if let Some(badge) = badge {
                let badge = Badge::new(badge).tint(ui.ctx.theme.accent);
                ui.row_right(|ui| ui.add(badge));
            }
        });
        if !self.text.is_empty() {
            let (style, ink) = (ui.ctx.theme.body(), ui.surface.secondary());
            ui.text(&self.text, &style, ink);
        }
    }

    /// Shows the price, and small words that stand on the same line of writing.
    fn show_price(&self, ui: &mut Ui) {
        const GAP: f32 = 6.0;
        /// Part of its height that a large text has below the line, more than a small one.
        const DEEPER: f32 = 0.12;
        let id = ui.name("price");
        let width = ui.available_width();
        let price = one_line(ui, &self.price, &semibold(30.0), width);
        let beside = price.size.x + GAP;
        let per = one_line(ui, &self.per, &ui.ctx.theme.body(), (width - beside).max(0.0));
        let r = ui.allocate(vec2(width, price.size.y));
        let y = r.max.y - DEEPER * price.size.y - per.size.y;
        let s = ui.surface;
        let mut painter = ui.painter();
        painter.text(r.min, &price, s.text());
        painter.text(vec2(r.min.x + beside, y), &per, s.secondary());
        ui.describe(|| {
            let whole = format!("{} {}", self.price, self.per);
            AccessNode::new(id, Role::Label, r, whole.trim_end())
        });
    }

    fn show_feature(ui: &mut Ui, text: &str, there: bool) {
        const INSET: f32 = 25.0;
        let id = ui.name(("feature", text));
        let (width, style) = (ui.available_width(), ui.ctx.theme.body());
        let layout = ui.layout_text(text, &style, Some((width - INSET).max(10.0)));
        let r = ui.allocate(vec2(width, layout.size.y));
        // The icon belongs to the first line.
        let first = layout.lines.first().map_or(0.0, |l| l.rect.height());
        let (s, good) = (ui.surface, ui.ctx.theme.success);
        let (icon, tint) = if there { (Icon::Check, good) } else { (Icon::Close, s.tertiary()) };
        let mut painter = ui.painter();
        painter.icon(r.min + vec2(8.0, 0.5 * first), 15.0, icon, tint);
        let ink = if there { s.text() } else { s.tertiary() };
        painter.text(r.min + vec2(INSET, 0.0), &layout, ink);
        ui.describe(|| {
            // One that cannot be changed.
            let node = AccessNode::new(id, Role::CheckBox, r, text).toggled(there);
            AccessNode { disabled: true, ..node }
        });
    }
}

impl Widget for PriceCard<'_> {
    /// The response is `clicked` when the button was.
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.id().with(("price card", &*self.name));
        let placed = card(ui, |ui| {
            ui.spacing = 8.0;
            self.show_name(ui);
            self.show_price(ui);
            ui.space(4.0);
            for (text, there) in &self.features {
                Self::show_feature(ui, text, *there);
            }
            let label = self.action.take()?;
            ui.space(8.0);
            let button = Button::new(label).width(ui.available_width());
            Some(ui.add(if self.highlighted { button.prominent() } else { button }))
        });
        if self.highlighted {
            let corners = ui.ctx.theme.corners(20.0, placed.rect.size());
            let accent = ui.ctx.theme.accent;
            ui.painter().stroke(placed.rect, corners, 2.0, accent);
        }
        placed.inner.unwrap_or(Response::idle(id, placed.rect))
    }
}
