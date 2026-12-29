//! The messages of a chat.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2};

use crate::status::Avatar;
use crate::util::{Text, joined, medium, one_line};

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
