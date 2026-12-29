//! Cards and buttons for a choice.

mod price;
mod toggles;

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Icon, Id, Rect, Response, Sense, TextLayout, Ui, Vec2, Widget, vec2};

pub use self::price::PriceCard;
pub use self::toggles::ToggleGroup;
use crate::press::press;
use crate::util::{Text, fade, joined, offer_hand, semibold, with};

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
        with(Response::idle(id, area), |r| r.changed = changed)
    }
}
