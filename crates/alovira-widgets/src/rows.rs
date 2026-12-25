//! Rows about people and things: who they are, what they wrote and what happened.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Align, Color, Corners, Icon, Paint, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::Button;
use crate::fold::end_without_spacing;
use crate::show::separator;
use crate::status::{Avatar, paper};
use crate::util::{
    Text, centered_text, fade, joined, medium, offer_hand, one_line, readable, room, semibold,
};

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

impl Widget for ListRow<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const PADDING: f32 = 10.0;
        const GAP: f32 = 12.0;
        const BETWEEN: f32 = 2.0;
        const IN_ROW: f32 = 280.0;
        let id = ui.name(("row", &*self.title));
        let width = if ui.is_horizontal() { room(ui).min(IN_ROW) } else { ui.available_width() };
        let has_text = !self.text.is_empty();
        let size = vec2(width, if has_text { 56.0 } else { 44.0 });
        let r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered && !self.selected);
        let chosen = fade(ui.ctx, id.with("chosen"), self.selected);
        let (s, y) = (ui.surface, r.rect.center().y);
        let corners = ui.ctx.theme.corners(12.0, size);
        let fill = s.fill().fade(0.8 * hover).lerp(s.strong_fill(), chosen);
        ui.painter().fill(r.rect, corners, fill);

        let (mut left, mut right) = (r.rect.min.x + PADDING, r.rect.max.x - PADDING);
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
        if has_text {
            let text = one_line(ui, &self.text, &small, right - left);
            top -= 0.5 * (BETWEEN + text.size.y);
            let below = vec2(left, top + title.size.y + BETWEEN);
            ui.painter().text(below, &text, s.secondary());
        }
        ui.painter().text(vec2(left, top), &title, s.text());
        ui.focus_ring(id, r.rect.shrink(3.5), corners.concentric(3.5));
        ui.describe(|| {
            let node = AccessNode::new(id, Role::ListItem, r.rect, &*self.title);
            node.value(joined([&self.text, &self.detail])).selected(self.selected)
        });
        r
    }
}

/// Pictures of several people that overlap, and how many more there are.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Avatar, AvatarGroup};
///
/// fn guests(ui: &mut Ui, guests: &[String]) {
///     ui.add(AvatarGroup::new(guests.iter().map(Avatar::new)).most(6).diameter(28.0));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct AvatarGroup<'a> {
    avatars: Vec<Avatar<'a>>,
    most: usize,
    diameter: f32,
}

impl<'a> AvatarGroup<'a> {
    /// These people, of whom the first ones are shown.
    pub fn new(avatars: impl IntoIterator<Item = Avatar<'a>>) -> Self {
        Self { avatars: avatars.into_iter().collect(), most: 4, diameter: 32.0 }
    }

    /// How many are shown at most. The others are a number.
    pub fn most(mut self, most: usize) -> Self {
        self.most = most.max(1);
        self
    }

    /// Diameter of all of them in points, instead of their own.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(12.0);
        self
    }
}

impl Widget for AvatarGroup<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        /// Part of one that the next one leaves free, so that its letters can be read.
        const FREE: f32 = 0.84;
        /// Width of the gap that each one cuts out of the one before.
        const GAP: f32 = 2.0;
        let id = ui.name("avatar group");
        let d = self.diameter;
        let shown = self.avatars.len().min(self.most);
        let others = self.avatars.len() - shown;
        let circles = shown + usize::from(others > 0);
        let width = if circles > 0 { d + d * FREE * (circles - 1) as f32 } else { 0.0 };
        let r = ui.allocate_response(id, vec2(width, d), Sense::Hover);
        let (s, paper) = (ui.surface, paper(ui));
        for i in 0..circles {
            let place = rect(r.rect.min.x + d * FREE * i as f32, r.rect.min.y, d, d);
            if i > 0 {
                ui.painter().fill(place.expand(GAP), Corners::Capsule, paper);
            }
            // Behind the last one comes the number.
            if let Some(avatar) = self.avatars.get(i).filter(|_| i < shown) {
                avatar.draw(ui, place);
                continue;
            }
            let number = one_line(ui, &format!("+{others}"), &semibold(0.34 * d), d - 4.0);
            let mut painter = ui.painter();
            painter.fill(place, Corners::Capsule, s.strong_fill());
            painter.text_centered(place, &number, s.text(), 1.0);
        }
        ui.describe(|| {
            let names: Vec<&str> = self.avatars.iter().map(Avatar::name).collect();
            AccessNode::new(id, Role::Image, r.rect, names.join(", "))
        });
        r
    }
}

/// What one person wrote in a conversation.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Avatar, ChatBubble};
///
/// fn support(ui: &mut Ui, answer: &str) {
///     ui.add(ChatBubble::new("My printer is on fire.").mine().note("Read"));
///     ui.add(ChatBubble::new(answer).author("Support").avatar(Avatar::new("Support")));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct ChatBubble<'a> {
    text: Text<'a>,
    author: Text<'a>,
    note: Text<'a>,
    avatar: Option<Avatar<'a>>,
    mine: bool,
    tint: Option<Color>,
}

impl<'a> ChatBubble<'a> {
    /// Something that another person wrote, at the left.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self {
            text: text.into(),
            author: "".into(),
            note: "".into(),
            avatar: None,
            mine: false,
            tint: None,
        }
    }

    /// The user wrote it. That stands at the right and has the color of the program.
    pub fn mine(mut self) -> Self {
        self.mine = true;
        self
    }

    /// Who wrote it, in small letters above.
    pub fn author(mut self, name: impl Into<Text<'a>>) -> Self {
        self.author = name.into();
        self
    }

    /// Small words below, such as when it was written.
    pub fn note(mut self, note: impl Into<Text<'a>>) -> Self {
        self.note = note.into();
        self
    }

    /// The picture beside it.
    pub fn avatar(mut self, avatar: Avatar<'a>) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// Fills it with a color of its own.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
}

impl Widget for ChatBubble<'_> {
    /// The response is about the bubble, without what is around it.
    fn show(self, ui: &mut Ui) -> Response {
        const PADDING: Vec2 = vec2(14.0, 9.0);
        const WIDEST: f32 = 460.0;
        const PICTURE: f32 = 30.0;
        /// Between the bubble and the small words.
        const GAP: f32 = 3.0;
        let id = ui.name(("chat bubble", &*self.text));
        let width = ui.available_width();
        let beside = if self.avatar.is_some() { PICTURE + 8.0 } else { 0.0 };
        // Some of the width stays free, which shows who wrote even a long text.
        let widest = (0.8 * (width - beside)).clamp(2.0 * PADDING.x + 24.0, WIDEST);
        let style = ui.ctx.theme.body();
        let text = ui.layout_text(&self.text, &style, Some(widest - 2.0 * PADDING.x));
        let mut small =
            |text: &str| (!text.is_empty()).then(|| one_line(ui, text, &medium(11.5), widest));
        let (author, note) = (small(&self.author), small(&self.note));
        let [above, below] =
            [&author, &note].map(|line| line.as_ref().map_or(0.0, |line| line.size.y + GAP));
        let size = text.size + PADDING * 2.0;
        let area = ui.allocate(vec2(width, above + size.y + below));

        let (left, right) = (area.min.x + beside, area.max.x - beside);
        let mine = self.mine;
        // Where something of this width begins that is `inset` from the side of the author.
        let start = |width: f32, inset: f32| {
            if mine { right - inset - width } else { left + inset }
        };
        let bubble = Rect::from_min_size(vec2(start(size.x, 0.0), area.min.y + above), size);
        let r = ui.interact(id, bubble, Sense::Hover);
        let s = ui.surface;
        let tint = self.tint.or(mine.then_some(ui.ctx.theme.accent));
        let corners = ui.ctx.theme.corners(18.0, size);
        let mut painter = ui.painter();
        painter.fill(bubble, corners, tint.unwrap_or(s.strong_fill()));
        painter.text(bubble.min + PADDING, &text, tint.map_or(s.text(), Color::contrasting));
        let ends = [(author, area.min.y), (note, bubble.max.y + GAP)];
        for (line, y) in ends {
            if let Some(line) = line {
                painter.text(vec2(start(line.size.x, PADDING.x), y), &line, s.secondary());
            }
        }
        if let Some(avatar) = &self.avatar {
            let x = if mine { area.max.x - PICTURE } else { area.min.x };
            avatar.draw(ui, rect(x, bubble.max.y - PICTURE, PICTURE, PICTURE));
        }
        ui.describe(|| {
            let more = joined([&self.author, &self.note]);
            AccessNode::new(id, Role::Label, bubble, self.text).value(more)
        });
        r
    }
}

/// What happened one after the other, along a line.
///
/// ```
/// use alovira_core::{Color, Icon, Ui};
/// use alovira_widgets::Timeline;
///
/// fn build(ui: &mut Ui) {
///     let build = Timeline::new()
///         .event("Published").icon(Icon::Upload).tint(Color::GREEN).time("9:41")
///         .event("Tested").text("All 214 tests passed.").time("9:38");
///     ui.add(build.event("Started").time("9:30"));
/// }
/// ```
#[derive(Clone, Debug, Default)]
#[must_use = "it only appears with `ui.add`"]
pub struct Timeline<'a> {
    events: Vec<Event<'a>>,
}

#[derive(Clone, Debug)]
struct Event<'a> {
    title: Text<'a>,
    text: Text<'a>,
    time: Text<'a>,
    icon: Option<Icon>,
    tint: Option<Color>,
}

impl<'a> Timeline<'a> {
    /// A line on which nothing happened yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds what happened next, below. The other methods are about the last one.
    pub fn event(mut self, title: impl Into<Text<'a>>) -> Self {
        self.events.push(Event {
            title: title.into(),
            text: "".into(),
            time: "".into(),
            icon: None,
            tint: None,
        });
        self
    }

    fn change(mut self, change: impl FnOnce(&mut Event<'a>)) -> Self {
        if let Some(last) = self.events.last_mut() {
            change(last);
        }
        self
    }

    /// Tells more about it, below its title.
    pub fn text(self, text: impl Into<Text<'a>>) -> Self {
        self.change(|e| e.text = text.into())
    }

    /// Says when it was, at the end of the line.
    pub fn time(self, time: impl Into<Text<'a>>) -> Self {
        self.change(|e| e.time = time.into())
    }

    /// Shows an icon instead of the dot.
    pub fn icon(self, icon: Icon) -> Self {
        self.change(|e| e.icon = Some(icon))
    }

    /// Gives it a color.
    pub fn tint(self, color: Color) -> Self {
        self.change(|e| e.tint = Some(color))
    }
}

impl Event<'_> {
    /// Side of the plate below an icon. The line goes through its middle.
    const PLATE: f32 = 26.0;
    const DOT: f32 = 11.0;

    /// Shows it. Returns the place of its icon or dot.
    fn show(&self, ui: &mut Ui) -> Rect {
        const INSET: f32 = 40.0;
        const BESIDE: f32 = 12.0;
        const BETWEEN: f32 = 2.0;
        let id = ui.name(("event", &*self.title));
        let width = ui.available_width();
        let room = (width - INSET).max(24.0);
        let (bold, body) = (semibold(ui.ctx.theme.body_size), ui.ctx.theme.body());
        let small = ui.ctx.theme.caption();
        let time = one_line(ui, &self.time, &small, 0.4 * room);
        let taken = if self.time.is_empty() { 0.0 } else { time.size.x + BESIDE };
        let title = ui.layout_text(&self.title, &bold, Some((room - taken).max(16.0)));
        let has_text = !self.text.is_empty();
        let text = ui.layout_text(&self.text, &body, Some(room));
        let below = title.size.y + BETWEEN;
        let words = if has_text { below + text.size.y } else { title.size.y };
        let r = ui.allocate(vec2(width, words.max(Self::PLATE)));

        // The first line of the title has its middle where the icon has it.
        let line = title.lines.first().map_or(0.0, |l| l.rect.height());
        let top = r.min.y + (0.5 * (Self::PLATE - line)).max(0.0);
        let middle = top + 0.5 * line;
        let side = if self.icon.is_some() { Self::PLATE } else { Self::DOT };
        let center = vec2(r.min.x + 0.5 * Self::PLATE, middle);
        let sign = Rect::from_center_size(center, Vec2::splat(side));
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let plain = (s.fill(), s.text());
        let (fill, ink) = self.tint.map_or(plain, |t| (t.alpha(0.2), readable(ui, t)));
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.fill(sign, Corners::Capsule, fill);
            painter.icon(center, 14.0, icon, ink);
        } else {
            painter.fill(sign, Corners::Capsule, self.tint.unwrap_or(accent));
        }
        let at = vec2(r.min.x + INSET, top);
        painter.text(at, &title, s.text());
        let end = vec2(r.max.x - time.size.x, middle - 0.5 * time.size.y);
        painter.text(end, &time, s.secondary());
        if has_text {
            painter.text(at + vec2(0.0, below), &text, s.secondary());
        }
        ui.describe(|| {
            let node = AccessNode::new(id, Role::ListItem, r, &*self.title);
            node.value(joined([&self.time, &self.text]))
        });
        sign
    }
}

impl Widget for Timeline<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const BETWEEN: f32 = 16.0;
        /// Between an icon and the line.
        const GAP: f32 = 4.0;
        let id = ui.name(("timeline", self.events.len()));
        let color = ui.surface.separator();
        let placed = ui.padded(0.0, |ui| {
            ui.spacing = BETWEEN;
            let mut before = None::<Rect>;
            for event in &self.events {
                let sign = event.show(ui);
                if let Some(before) = before.replace(sign) {
                    let (from, to) = (before.max.y + GAP, sign.min.y - GAP);
                    let line = rect(sign.center().x - 0.75, from, 1.5, (to - from).max(0.0));
                    ui.painter().fill(line, Corners::Capsule, color);
                }
            }
        });
        Response::idle(id, placed.rect)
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

/// What stands on a page that has nothing to show yet, and how to change that.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::EmptyState;
///
/// fn no_notes(ui: &mut Ui, notes: &mut Vec<String>) {
///     let empty = EmptyState::new(Icon::Pencil, "No notes yet").text("What is on your mind?");
///     if ui.add(empty.action("Write one")).clicked() {
///         notes.push(String::new());
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct EmptyState<'a> {
    icon: Icon,
    title: Text<'a>,
    text: Text<'a>,
    action: Option<Text<'a>>,
}

impl<'a> EmptyState<'a> {
    /// A large icon, and a title that says what is not there.
    pub fn new(icon: Icon, title: impl Into<Text<'a>>) -> Self {
        Self { icon, title: title.into(), text: "".into(), action: None }
    }

    /// A few words more, below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Adds a button below.
    pub fn action(mut self, label: impl Into<Text<'a>>) -> Self {
        self.action = Some(label.into());
        self
    }
}

impl Widget for EmptyState<'_> {
    /// The response is `clicked` when the button was.
    fn show(self, ui: &mut Ui) -> Response {
        const WIDEST: f32 = 360.0;
        const PLATE: f32 = 64.0;
        const AROUND: f32 = 20.0;
        let id = ui.name(("empty state", &*self.title));
        let placed = ui.centered(WIDEST, |ui| {
            (ui.align, ui.spacing) = (Align::Center, 6.0);
            ui.space(AROUND);
            let (plate, s) = (ui.allocate(Vec2::splat(PLATE)), ui.surface);
            let mut painter = ui.painter();
            painter.fill(plate, Corners::Capsule, s.fill());
            painter.icon(plate.center(), 0.45 * PLATE, self.icon, s.secondary());
            ui.space(6.0);
            centered_text(ui, &self.title, &semibold(17.0), s.text());
            if !self.text.is_empty() {
                let style = ui.ctx.theme.body();
                centered_text(ui, &self.text, &style, s.secondary());
            }
            let button = self.action.map(|label| {
                ui.space(10.0);
                ui.add(Button::new(label).prominent())
            });
            ui.space(AROUND);
            button
        });
        placed.inner.unwrap_or(Response::idle(id, placed.rect))
    }
}
