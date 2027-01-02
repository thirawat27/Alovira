//! Rows about people and things: who they are, what they wrote and what happened.

mod avatars;
mod chat;
mod empty;
mod timeline;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Paint, Rect, Response, Sense, Ui, Widget, rect, vec2};

pub use self::avatars::AvatarGroup;
pub use self::chat::ChatBubble;
pub use self::empty::EmptyState;
pub use self::timeline::Timeline;
use crate::fold::end_without_spacing;
use crate::show::separator;
use crate::status::Avatar;
use crate::util::{Text, fade, is_unseen, joined, offer_hand, one_line, room, semibold};

/// A row that can be clicked, such as one person of a list.
///
/// ```
/// use alovira_core::{Color, Icon, Ui};
/// use alovira_widgets::ListRow;
///
/// fn songs(ui: &mut Ui, songs: &[(&str, &str, &str)], playing: &mut usize) {
///     for (i, (title, artist, length)) in songs.iter().enumerate() {
///         let row = ListRow::new(*title).text(*artist).detail(*length);
///         let row = row.icon(Icon::Play, Color::PINK).selected(*playing == i);
///         if ui.add(row).clicked() {
///             *playing = i;
///         }
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "a row only appears with `ui.add`"]
pub struct ListRow<'a> {
    title: Text<'a>,
    text: Text<'a>,
    detail: Text<'a>,
    sign: Option<Sign<'a>>,
    arrow: bool,
    selected: bool,
}

/// What a row begins with.
#[derive(Clone, Debug)]
enum Sign<'a> {
    Icon(Icon, Color),
    Avatar(Avatar<'a>),
}

impl Sign<'_> {
    const SIDE: f32 = 34.0;

    fn draw(&self, ui: &mut Ui, place: Rect) {
        match self {
            Self::Icon(icon, color) => {
                let corners = ui.ctx.theme.corners(Corners::Smooth(10.0), place.size());
                let paint = Paint::vertical(color.lerp(Color::WHITE, 0.14), *color);
                let mut painter = ui.painter();
                painter.fill(place, corners, paint);
                painter.icon(place.center(), 19.0, *icon, color.contrasting());
            }
            Self::Avatar(avatar) => avatar.draw(ui, place),
        }
    }
}

impl<'a> ListRow<'a> {
    /// A row with this title.
    pub fn new(title: impl Into<Text<'a>>) -> Self {
        Self {
            title: title.into(),
            text: "".into(),
            detail: "".into(),
            sign: None,
            arrow: false,
            selected: false,
        }
    }

    /// A smaller line below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Small words at the end of the row, such as a time.
    pub fn detail(mut self, detail: impl Into<Text<'a>>) -> Self {
        self.detail = detail.into();
        self
    }

    /// Begins with an icon on a plate of this color.
    pub fn icon(mut self, icon: Icon, color: Color) -> Self {
        self.sign = Some(Sign::Icon(icon, color));
        self
    }

    /// Begins with somebody's picture.
    pub fn avatar(mut self, avatar: Avatar<'a>) -> Self {
        self.sign = Some(Sign::Avatar(avatar));
        self
    }

    /// Shows an arrow at the end, for a row that opens another page.
    pub fn arrow(mut self) -> Self {
        self.arrow = true;
        self
    }

    /// Whether it is the one that was chosen.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
}

impl ListRow<'_> {
    /// Draws the sign, the words and the arrow of a row at this place.
    fn draw_words(&self, ui: &mut Ui, row: Rect) {
        const PADDING: f32 = 10.0;
        const GAP: f32 = 12.0;
        const BETWEEN: f32 = 2.0;
        let (s, y) = (ui.surface, row.center().y);
        let (mut left, mut right) = (row.min.x + PADDING, row.max.x - PADDING);
        if let Some(sign) = &self.sign {
            let place = rect(left, y - 0.5 * Sign::SIDE, Sign::SIDE, Sign::SIDE);
            sign.draw(ui, place);
            left = place.max.x + GAP;
        }
        if self.arrow {
            ui.painter().icon(vec2(right - 5.0, y), 14.0, Icon::ChevronRight, s.tertiary());
            right -= 20.0;
        }
        let small = ui.ctx.theme.caption();
        if !self.detail.is_empty() {
            let detail = one_line(ui, &self.detail, &small, 0.4 * (right - left));
            right -= detail.size.x;
            ui.painter().text(vec2(right, y - 0.5 * detail.size.y), &detail, s.secondary());
            right -= GAP;
        }
        let title = one_line(ui, &self.title, &semibold(ui.ctx.theme.body_size), right - left);
        let mut top = y - 0.5 * title.size.y;
        if !self.text.is_empty() {
            let text = one_line(ui, &self.text, &small, right - left);
            top -= 0.5 * (BETWEEN + text.size.y);
            let below = vec2(left, top + title.size.y + BETWEEN);
            ui.painter().text(below, &text, s.secondary());
        }
        ui.painter().text(vec2(left, top), &title, s.text());
    }
}

impl Widget for ListRow<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const IN_ROW: f32 = 280.0;
        let id = ui.name(("row", &*self.title));
        let width = if ui.is_horizontal() { room(ui).min(IN_ROW) } else { ui.available_width() };
        let has_text = !self.text.is_empty();
        let size = vec2(width, if has_text { 56.0 } else { 44.0 });
        let r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::ListItem, r.rect, &*self.title);
            node.value(joined([&self.text, &self.detail])).selected(self.selected)
        });
        if is_unseen(ui, &r) {
            return r;
        }
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered && !self.selected);
        let chosen = fade(ui.ctx, id.with("chosen"), self.selected);
        let s = ui.surface;
        let corners = ui.ctx.theme.corners(12.0, size);
        let fill = s.fill().fade(0.8 * hover).lerp(s.strong_fill(), chosen);
        ui.painter().fill(r.rect, corners, fill);

        self.draw_words(ui, r.rect);
        ui.focus_ring(id, r.rect.shrink(3.5), corners.concentric(3.5));
        r
    }
}

/// Shows names and their values in two columns, with lines between them.
pub(crate) fn facts<N: AsRef<str>, V: AsRef<str>>(ui: &mut Ui, facts: &[(N, V)]) {
    const GAP: f32 = 18.0;
    const PADDING: f32 = 8.0;
    /// Part of the width that the names have at most.
    const NAMES: f32 = 0.42;
    let id = ui.name(("facts", facts.len()));
    let (width, style) = (ui.available_width(), ui.ctx.theme.body());
    let mut widest = 0.0f32;
    for (name, _) in facts {
        widest = widest.max(ui.layout_text(name.as_ref(), &style, None).size.x);
    }
    let left = widest.min(NAMES * width);
    let room = Some((width - left - GAP).max(10.0));
    let spacing = std::mem::replace(&mut ui.spacing, 0.0);
    for (i, (name, value)) in facts.iter().enumerate() {
        let (name, value) = (name.as_ref(), value.as_ref());
        if i > 0 {
            separator(ui);
        }
        // The widest name must not wrap because of how its width was rounded.
        let label = ui.layout_text(name, &style, Some((left + 0.5).max(10.0)));
        let text = ui.layout_text(value, &style, room);
        let r = ui.allocate(vec2(width, label.size.y.max(text.size.y) + 2.0 * PADDING));
        let (s, at) = (ui.surface, r.min + vec2(0.0, PADDING));
        let mut painter = ui.painter();
        painter.text(at, &label, s.secondary());
        painter.text(at + vec2(left + GAP, 0.0), &text, s.text());
        ui.describe(|| AccessNode::new(id.with(i), Role::Label, r, name).value(value));
    }
    end_without_spacing(ui, spacing, !facts.is_empty());
}
