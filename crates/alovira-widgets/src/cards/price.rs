//! What something costs, and what one gets for it.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Response, Ui, Widget, vec2};

use crate::button::Button;
use crate::card::{card, card_corners};
use crate::status::Badge;
use crate::util::{Text, one_line, semibold};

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
            AccessNode::new(id, Role::CheckBox, r, text).toggled(there).disabled(true)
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
            let corners = card_corners(ui, placed.rect.size());
            let accent = ui.ctx.theme.accent;
            ui.painter().stroke(placed.rect, corners, 2.0, accent);
        }
        placed.inner.unwrap_or(Response::idle(id, placed.rect))
    }
}
