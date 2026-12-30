//! A messenger.

use std::time::Duration;

use alovira::prelude::*;

use crate::shell::DOCK;

struct Message {
    /// Stays the same while others come and go.
    id: usize,
    mine: bool,
    text: String,
}

struct Chat {
    name: &'static str,
    color: Color,
    messages: Vec<Message>,
    /// How many there ever were.
    written: usize,
    draft: String,
    /// When the other side answers.
    answer_at: Option<f64>,
}

/// The app.
pub struct Messages {
    chats: Vec<Chat>,
    /// Indices of the chats, the one with the newest message first.
    recent: Vec<usize>,
    open: usize,
    search: String,
}

impl Default for Messages {
    fn default() -> Self {
        let chat = |name, color, lines: &[(bool, &str)]| {
            let (messages, draft) = (Vec::new(), String::new());
            let mut chat = Chat { name, color, messages, written: 0, draft, answer_at: None };
            lines.iter().for_each(|(mine, text)| chat.write(*mine, *text));
            chat
        };
        let chats = vec![
            chat(
                "Mali",
                Color::PINK,
                &[
                    (false, "Are we still on for Saturday?"),
                    (true, "Yes! The ferry leaves at nine."),
                    (false, "Perfect. I will bring coffee and the small camera."),
                    (true, "Bring a jacket as well, it gets windy out there."),
                    (false, "เจอกันที่ท่าเรือนะ 🌊"),
                    (true, "แล้วเจอกัน"),
                    (false, "One more thing: can you send me the map you drew last time?"),
                ],
            ),
            chat(
                "Design Team",
                Color::INDIGO,
                &[
                    (false, "The new icons are in the shared folder."),
                    (true, "They look great on dark backgrounds."),
                    (false, "Next: the empty states."),
                ],
            ),
            chat("Jonas", Color::ORANGE, &[(false, "Dinner at seven?"), (true, "On my way.")]),
            chat("Aunt Pim", Color::GREEN, &[(false, "The mangoes are ripe. Come soon!")]),
            chat("Book Club", Color::PURPLE, &[(false, "Chapter twelve by Monday, please.")]),
            chat("Kenji", Color::TEAL, &[(true, "Thanks for the ride."), (false, "Any time.")]),
        ];
        let recent = (0..chats.len()).collect();
        Self { chats, recent, open: 0, search: String::new() }
    }
}

impl Chat {
    fn write(&mut self, mine: bool, text: impl Into<String>) {
        self.messages.push(Message { id: self.written, mine, text: text.into() });
        self.written += 1;
    }
}

impl Chat {
    /// Answers once it is time.
    fn answer(&mut self, ui: &mut Ui) {
        let (Some(t), now) = (self.answer_at, ui.ctx.time()) else { return };
        if now >= t {
            self.answer_at = None;
            self.write(false, "Sounds good 👍");
            ui.ctx.request_relayout();
        } else {
            ui.ctx.request_repaint_after(Duration::from_secs_f64(t - now));
        }
    }
}

/// Shows a message with its menu. Returns the one that is to go away.
fn message(ui: &mut Ui, m: &Message) -> Option<usize> {
    let mut gone = None;
    bubble(ui, m).context_menu(ui, |ui| {
        if ui.add(MenuItem::new("Copy").icon(Icon::Copy)).clicked() {
            ui.ctx.copy_text(m.text.as_str());
            ui.toast_with(Icon::Check, "Copied");
        }
        if ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked() {
            gone = Some(m.id);
        }
    });
    gone
}

impl Messages {
    /// Shows the app.
    pub fn ui(&mut self, ui: &mut Ui) {
        let area = ui.area().inset(Insets { bottom: DOCK - 16.0, ..Insets::default() });
        let list = Rect::from_min_size(area.min, vec2(258.0, area.height()));
        let thread = Rect::from_min_max(vec2(list.max.x, area.min.y), area.max);
        let (fill, whole) = (ui.surface.fill().fade(0.6), ui.area().height());
        ui.painter().fill(rect(list.min.x, list.min.y, list.width(), whole), 0.0, fill);
        ui.at(Id::new("chats"), list, |ui| self.list(ui));
        self.thread(ui, thread);
    }

    fn list(&mut self, ui: &mut Ui) {
        ui.padded(Insets { left: 16.0, top: 20.0, right: 16.0, bottom: 10.0 }, |ui| {
            ui.spacing = 12.0;
            ui.heading("Messages");
            ui.search_field("Search", &mut self.search);
        });
        let wanted = self.search.to_lowercase();
        Scroll::vertical().show(ui, |ui| {
            ui.padded((10.0, 4.0), |ui| {
                ui.spacing = 4.0;
                let chats = &self.chats;
                let found = |i: &&usize| chats[**i].name.to_lowercase().contains(&wanted);
                let found = self.recent.iter().filter(found);
                ui.list(
                    "chats",
                    found,
                    |i| **i,
                    |ui, i| {
                        let chat = &chats[*i];
                        let last = chat.messages.last().map_or("", |m| m.text.as_str());
                        if row(ui, chat, last, *i == self.open).clicked() {
                            self.open = *i;
                        }
                    },
                );
            });
        });
    }

    fn thread(&mut self, ui: &mut Ui, area: Rect) {
        let now = ui.ctx.time();
        let open = self.open;
        let chat = &mut self.chats[open];
        let written = chat.written;
        let messages = Scroll::vertical().id(open).insets(84.0, 84.0).fade(70.0, 60.0);
        chat.answer(ui);
        ui.at(Id::new("thread"), area, |ui| {
            let known = ui.id().with(("known", open));
            let count = chat.written + usize::from(chat.answer_at.is_some());
            // What is new makes room for a moment, and the end moves with it.
            let mut follow = ui.ctx.try_get::<(usize, f64)>(known).unwrap_or((0, 0.0));
            if follow.0 != count {
                follow = (count, now + 0.7);
                ui.ctx.set(known, follow);
            }
            if now < follow.1 {
                messages.scroll_to_end(ui);
            }
            let mut gone = None;
            messages.show(ui, |ui| {
                ui.padded((22.0, 0.0), |ui| {
                    ui.spacing = 8.0;
                    ui.list(
                        "messages",
                        &chat.messages,
                        |m| m.id,
                        |ui, m| gone = message(ui, m).or(gone),
                    );
                    ui.reveal("answers", chat.answer_at.is_some(), |ui| ui.spinner());
                });
            });
            chat.messages.retain(|m| Some(m.id) != gone);
        });

        let top = rect(area.min.x + 14.0, area.min.y + 14.0, area.width() - 28.0, 52.0);
        header(ui, top, chat);
        let bottom = rect(area.min.x + 14.0, area.max.y - 66.0, area.width() - 28.0, 52.0);
        composer(ui, bottom, chat);
        if chat.written > written {
            self.recent.retain(|i| *i != open);
            self.recent.insert(0, open);
        }
    }
}

/// A bar of glass over the messages.
fn bar(ui: &Ui, name: &'static str, place: Rect) -> Panel {
    let material = ui.ctx.theme.regular;
    Panel::new(name, place).corners(Corners::Capsule).material(material).padding((10.0, 8.0))
}

fn header(ui: &mut Ui, place: Rect, chat: &Chat) {
    bar(ui, "chat header", place).show(ui, |ui| {
        ui.row(|ui| {
            avatar(ui, chat.name, chat.color, 36.0);
            ui.strong(chat.name);
            ui.row_right(|ui| {
                for (icon, what) in [(Icon::Phone, "Call"), (Icon::Camera, "Video call")] {
                    let r = ui.add(Button::icon_only(icon).plain()).tooltip(ui, what);
                    if r.clicked() {
                        ui.toast_with(icon, format!("{what} to {}", chat.name));
                    }
                }
            });
        });
    });
}

fn composer(ui: &mut Ui, place: Rect, chat: &mut Chat) {
    bar(ui, "composer", place).show(ui, |ui| {
        ui.row(|ui| {
            let width = (ui.available_width() - 46.0).max(60.0);
            let field = TextField::new("Message", &mut chat.draft).width(width);
            let entered = ui.add(field).submitted(ui);
            let ready = !chat.draft.trim().is_empty();
            let send = Button::icon_only(Icon::ArrowUp).prominent();
            let clicked = ui.enabled(ready, |ui| ui.add(send)).clicked();
            if ready && (entered || clicked) {
                let text = std::mem::take(&mut chat.draft).trim().to_string();
                chat.write(true, text);
                chat.answer_at = Some(ui.ctx.time() + 1.4);
                ui.ctx.request_repaint();
            }
        });
    });
}

fn avatar(ui: &mut Ui, name: &str, color: Color, size: f32) {
    let r = ui.allocate(Vec2::splat(size));
    // Dark enough for a white letter.
    let color = color.lerp(Color::BLACK, 0.28);
    let paint = Paint::vertical(color.lerp(Color::WHITE, 0.12), color);
    let letter: String = name.chars().take(1).collect();
    let style = TextStyle::new(size * 0.42).weight(Weight::Semibold);
    let layout = ui.layout_text(&letter, &style, None);
    let mut painter = ui.painter();
    painter.fill(r, Corners::Capsule, paint);
    painter.text_centered(r, &layout, Color::WHITE, 1.0);
}

fn row(ui: &mut Ui, chat: &Chat, last: &str, open: bool) -> Response {
    let id = ui.name(("chat", chat.name));
    let place = Rect::from_min_size(ui.cursor(), vec2(ui.available_width(), 58.0));
    let r = ui.interact(id, place, Sense::Click);
    ui.focusable(&r);
    ui.describe(|| {
        alovira::AccessNode::new(id, alovira::Role::ListItem, place, chat.name).selected(open)
    });
    let s = ui.surface;
    let accent = ui.ctx.theme.accent;
    let fill = if open { accent } else { s.fill().fade(if r.hovered { 1.0 } else { 0.0 }) };
    ui.painter().fill(place, 14.0, fill);
    ui.focus_ring(id, place.shrink(3.5), 10.5);
    let (ink, soft) = if open {
        (accent.contrasting(), accent.contrasting().alpha(0.94))
    } else {
        (s.text(), s.secondary())
    };
    ui.padded((10.0, 9.0), |ui| {
        ui.row(|ui| {
            avatar(ui, chat.name, chat.color, 40.0);
            let width = ui.available_width();
            ui.column(width, |ui| {
                ui.spacing = 1.0;
                let body = ui.ctx.theme.body().max_lines(1);
                ui.text(chat.name, &body.weight(Weight::Semibold), ink);
                ui.text(last, &body, soft);
            });
        });
    });
    r
}

fn bubble(ui: &mut Ui, m: &Message) -> Response {
    const PADDING: Vec2 = vec2(14.0, 9.0);
    let most = (ui.available_width() * 0.68).max(80.0);
    let style = ui.ctx.theme.body();
    let layout = ui.layout_text(&m.text, &style, Some(most - 2.0 * PADDING.x));
    let size = layout.size + PADDING * 2.0;
    let line = ui.allocate(vec2(ui.available_width(), size.y));
    let x = if m.mine { line.max.x - size.x } else { line.min.x };
    let place = rect(x, line.min.y, size.x, size.y);
    let (fill, ink) = if m.mine {
        (ui.ctx.theme.accent, ui.ctx.theme.accent.contrasting())
    } else {
        (ui.surface.strong_fill(), ui.surface.text())
    };
    let mut painter = ui.painter();
    painter.fill(place, 18.0, fill);
    painter.text(place.min + PADDING, &layout, ink);
    let id = ui.name("message");
    ui.describe(|| alovira::AccessNode::new(id, alovira::Role::Label, place, m.text.as_str()));
    ui.interact(id, place, Sense::Hover)
}
