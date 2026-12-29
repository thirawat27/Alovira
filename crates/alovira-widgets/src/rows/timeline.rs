//! What happened, one after the other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Rect, Response, Ui, Vec2, Widget, rect, vec2};

use crate::util::{Text, joined, one_line, readable, semibold};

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
pub(super) struct Event<'a> {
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

    /// Draws its icon, or a dot.
    fn draw_sign(&self, ui: &mut Ui, sign: Rect) {
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        let plain = (s.fill(), s.text());
        let (fill, ink) = self.tint.map_or(plain, |t| (t.alpha(0.2), readable(ui, t)));
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.fill(sign, Corners::Capsule, fill);
            painter.icon(sign.center(), 14.0, icon, ink);
        } else {
            painter.fill(sign, Corners::Capsule, self.tint.unwrap_or(accent));
        }
    }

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
        self.draw_sign(ui, sign);
        let s = ui.surface;
        let mut painter = ui.painter();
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
