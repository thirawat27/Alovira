//! Things to tick off, to vote for, and to read as they come in.

use std::ops::Range;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Id, Motion, Response, Sense, Ui, Widget, rect, vec2};

use crate::choice::checkbox;
use crate::field::TextField;
use crate::scroll::Scroll;
use crate::util::{Text, changed, fade, medium, offer_hand, one_line, semibold};
use crate::widgets::ResponseExt;
use crate::window::corner_button;

/// Things to do that are ticked off, with a field to add more.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Checklist;
///
/// fn before_the_trip(ui: &mut Ui, list: &mut Vec<(String, bool)>) {
///     if Checklist::new("Packing", list).show(ui).changed {
///         // Write it down.
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Checklist<'a> {
    name: Text<'a>,
    items: &'a mut Vec<(String, bool)>,
    fixed: bool,
}

impl<'a> Checklist<'a> {
    /// A list of texts, each with whether it is done.
    pub fn new(name: impl Into<Text<'a>>, items: &'a mut Vec<(String, bool)>) -> Self {
        Self { name: name.into(), items, fixed: false }
    }

    /// Nothing can be added or removed.
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// Shows the list. The response tells whether something changed.
    pub fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("checklist", &*self.name));
        let done = self.items.iter().filter(|i| i.1).count();
        let count = self.items.len();
        let mut new = false;
        let placed = ui.keyed(id, |ui| {
            let s = ui.surface;
            let line = ui.allocate(vec2(ui.available_width(), 22.0));
            let share = ui.layout_text(&format!("{done}/{count}"), &medium(12.5), None);
            let room = line.width() - share.size.x - 10.0;
            let title = one_line(ui, &self.name, &semibold(14.0), room);
            let mut painter = ui.painter();
            painter.text(line.min, &title, s.text());
            painter.text(vec2(line.max.x - share.size.x, line.min.y + 1.0), &share, s.secondary());
            let part = done as f32 / count.max(1) as f32;
            let width = ui.available_width();
            ui.add(crate::Progress::new(&*self.name, part).height(4.0).width(width));
            let mut gone = None;
            for (i, item) in self.items.iter_mut().enumerate() {
                let (changed, removed) = show_item(ui, i, item, self.fixed);
                new |= changed;
                gone = gone.or(removed.then_some(i));
            }
            if let Some(i) = gone {
                self.items.remove(i);
                new = true;
            }
            if !self.fixed {
                let key = id.with("new");
                let mut text: String = ui.ctx.take(key).unwrap_or_default();
                let field = TextField::new(ui.ctx.theme.words.add, &mut text).icon(Icon::Plus);
                let r = ui.add(field.width(width));
                if r.submitted(ui) && !text.trim().is_empty() {
                    self.items.push((text.trim().to_owned(), false));
                    text.clear();
                    new = true;
                }
                ui.ctx.set(key, text);
            }
        });
        if new {
            ui.ctx.request_repaint();
        }
        changed(Response::idle(id, placed.rect), new)
    }
}

/// Shows something to do. Returns whether it was ticked, and whether it should go.
fn show_item(
    ui: &mut Ui,
    i: usize,
    (text, done): &mut (String, bool),
    fixed: bool,
) -> (bool, bool) {
    const BUTTON: f32 = 24.0;
    let width = ui.available_width();
    let id = ui.id().with(("item", i));
    let top = ui.cursor();
    let room = if fixed { width } else { width - BUTTON - 6.0 };
    let r = ui.column(room, |ui| {
        // What is done steps back.
        let seen = 1.0 - 0.45 * fade(ui.ctx, id.with("done"), *done);
        ui.faded(seen, |ui| checkbox(ui, text, done))
    });
    let middle = vec2(top.x + width - 0.5 * BUTTON, r.rect.center().y);
    let remove = ui.ctx.theme.words.remove;
    let name = format!("{remove} {text}");
    let gone = !fixed && corner_button(ui, id, middle, Icon::Close, &name).clicked;
    (r.inner.changed, gone)
}

/// A question with answers to vote for. Once one was chosen it shows the share of each.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Poll;
///
/// fn ask(ui: &mut Ui, mine: &mut Option<usize>) {
///     let poll = Poll::new("Where do we meet?", mine);
///     ui.add(poll.answer("At the pier", 12).answer("In the café", 7));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Poll<'a> {
    question: Text<'a>,
    chosen: &'a mut Option<usize>,
    answers: Vec<(Text<'a>, u32)>,
}

impl<'a> Poll<'a> {
    /// A question, and the index of the answer that the user chose.
    pub fn new(question: impl Into<Text<'a>>, chosen: &'a mut Option<usize>) -> Self {
        Self { question: question.into(), chosen, answers: Vec::new() }
    }

    /// Adds an answer with the votes of the others, without the one of this user.
    pub fn answer(mut self, text: impl Into<Text<'a>>, votes: u32) -> Self {
        self.answers.push((text.into(), votes));
        self
    }
}

impl Widget for Poll<'_> {
    /// A click on the chosen answer takes the vote back.
    fn show(self, ui: &mut Ui) -> Response {
        const ROW: f32 = 38.0;
        let id = ui.name(("poll", &*self.question));
        let before = *self.chosen;
        let votes = |i: usize| u64::from(self.answers[i].1) + u64::from(before == Some(i));
        let all: u64 = (0..self.answers.len()).map(votes).sum();
        let placed = ui.keyed(id, |ui| {
            ui.spacing = 6.0;
            let ink = ui.surface.text();
            ui.text(&self.question, &semibold(14.0), ink);
            for (i, (text, _)) in self.answers.iter().enumerate() {
                let own = id.with(i);
                let on = before == Some(i);
                let r = ui.allocate_response(own, vec2(ui.available_width(), ROW), Sense::Click);
                ui.focusable(&r);
                offer_hand(ui, &r);
                if r.clicked {
                    *self.chosen = (!on).then_some(i);
                }
                let share = votes(i) as f32 / all.max(1) as f32;
                let shown = fade(ui.ctx, own.with("shown"), before.is_some());
                let goal = if before.is_some() { share } else { 0.0 };
                let part = ui.ctx.animate(own.with("part"), goal, Motion::new(0.5, 1.0));
                let hover = fade(ui.ctx, own.with("hover"), r.hovered);
                let (s, accent) = (ui.surface, ui.ctx.theme.accent);
                let corners = ui.ctx.theme.corners(11.0, r.rect.size());
                let (min, size) = (r.rect.min, r.rect.size());
                let bar = rect(min.x, min.y, size.x * part.clamp(0.0, 1.0), size.y);
                let tint = accent.alpha(if on { 0.38 } else { 0.18 });
                let mut painter = ui.painter();
                painter.fill(r.rect, corners, s.fill().fade(1.0 + 0.5 * hover));
                painter.clipped(bar).fill(r.rect, corners, tint);
                let percent = format!("{:.0}%", 100.0 * share);
                let number = ui.layout_text(&percent, &semibold(13.0), None);
                let sign = if on { 22.0 } else { 0.0 };
                let room = size.x - number.size.x - 40.0 - sign;
                let label = one_line(ui, text, &medium(13.5), room);
                let y = r.rect.center().y;
                let mut painter = ui.painter();
                if on {
                    painter.icon(vec2(min.x + 21.0, y), 14.0, Icon::Check, s.text());
                }
                let at = vec2(min.x + 14.0 + sign, y - 0.5 * label.size.y);
                painter.text(at, &label, s.text());
                let at = vec2(r.rect.max.x - 14.0 - number.size.x, y - 0.5 * number.size.y);
                painter.faded(shown).text(at, &number, s.secondary());
                ui.focus_ring(own, r.rect, corners);
                ui.describe(|| {
                    let node = AccessNode::new(own, Role::Radio, r.rect, &**text).toggled(on);
                    if before.is_some() { node.value(percent) } else { node }
                });
            }
        });
        let new = *self.chosen != before;
        if new {
            ui.ctx.request_repaint();
        }
        changed(Response::idle(id, placed.rect), new)
    }
}

/// How important a line of a [`LogView`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Only for those who look for a mistake.
    Debug,
    /// What happens as usual.
    Info,
    /// Something is not as it should be.
    Warning,
    /// Something did not work.
    Error,
}

impl LogLevel {
    fn name(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warning => "WARN",
            Self::Error => "ERROR",
        }
    }

    fn color(self, ui: &Ui) -> Color {
        let theme = &ui.ctx.theme;
        match self {
            Self::Debug => ui.surface.tertiary(),
            Self::Info => theme.accent,
            Self::Warning => theme.warning,
            Self::Error => theme.danger,
        }
    }
}

/// Lines that come in while a program runs. It stays at the last one until the user scrolls up, and only
/// lays out what can be seen, so there may be very many.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{LogLevel, LogView};
///
/// fn log(ui: &mut Ui, lines: &[(LogLevel, String)]) {
///     LogView::new("Server", lines).least(LogLevel::Info).height(240.0).show(ui);
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `show`"]
pub struct LogView<'a, S> {
    name: Text<'a>,
    lines: &'a [(LogLevel, S)],
    least: LogLevel,
    height: f32,
}

impl<'a, S: AsRef<str>> LogView<'a, S> {
    /// Lines with how important they are, the newest one at the end.
    pub fn new(name: impl Into<Text<'a>>, lines: &'a [(LogLevel, S)]) -> Self {
        Self { name: name.into(), lines, least: LogLevel::Debug, height: 220.0 }
    }

    /// Leaves out what is less important.
    pub fn least(mut self, level: LogLevel) -> Self {
        self.least = level;
        self
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Shows the lines.
    pub fn show(self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        const PADDING: f32 = 10.0;
        let id = ui.name(("log", &*self.name));
        let all = ui.allocate(vec2(ui.available_width(), self.height));
        let corners = ui.ctx.theme.corners(12.0, all.size());
        let fill = ui.surface.fill();
        ui.painter().fill(all, corners, fill);
        let count = match self.least {
            LogLevel::Debug => self.lines.len(),
            least => self.lines.iter().filter(|l| l.0 >= least).count(),
        };
        ui.describe(|| AccessNode::new(id, Role::Group, all, &*self.name).value(count.to_string()));
        let style = medium(12.0).monospace();
        let row = ui.layout_text("0", &style, None).size.y + 3.0;
        let tag = ui.layout_text("ERROR ", &style, None).size.x;
        ui.at(id, all.shrink(PADDING), |ui| {
            ui.spacing = 0.0;
            // Each choice of lines has its own place, or it would glide past all that is left out.
            let area =
                Scroll::vertical().id(("log", self.least)).height(self.height - 2.0 * PADDING);
            area.stick_to_end().show_rows(ui, row, count, |ui, rows| {
                for i in self.places(rows, count) {
                    self.show_line(ui, id.with(i), i, (row, tag));
                }
            });
        });
        Response::idle(id, all)
    }

    /// Where these of the `count` lines that are shown lie among all lines. It looks for them from the
    /// closer end, which is the last one most of the time.
    fn places(&self, rows: Range<usize>, count: usize) -> Vec<usize> {
        if count == self.lines.len() {
            return rows.collect();
        }
        let shown = (0..self.lines.len()).filter(|i| self.lines[*i].0 >= self.least);
        if rows.start < count / 2 {
            return shown.skip(rows.start).take(rows.len()).collect();
        }
        let mut found: Vec<_> = shown.rev().skip(count - rows.end).take(rows.len()).collect();
        found.reverse();
        found
    }

    fn show_line(&self, ui: &mut Ui, id: Id, i: usize, (row, tag): (f32, f32)) {
        let (level, text) = (self.lines[i].0, self.lines[i].1.as_ref());
        let style = medium(12.0).monospace();
        let r = ui.allocate_response(id, vec2(ui.available_width(), row), Sense::Hover);
        let color = level.color(ui);
        let name = ui.layout_text(level.name(), &style, None);
        // A line break would show the next line on top of the one below.
        let first = text.lines().next().unwrap_or_default();
        let line = one_line(ui, first, &style, r.rect.width() - tag);
        let ink = if level == LogLevel::Debug { ui.surface.secondary() } else { ui.surface.text() };
        if level >= LogLevel::Warning {
            ui.painter().fill(r.rect, Corners::Round(4.0), color.alpha(0.12));
        }
        let tint = crate::util::readable(ui, color);
        ui.painter().text(r.rect.min, &name, tint);
        ui.painter().text(r.rect.min + vec2(tag, 0.0), &line, ink);
        ui.describe(|| AccessNode::new(id, Role::Label, r.rect, text).value(level.name()));
        if first.len() < text.trim_end().len() || line.size.x >= r.rect.width() - tag - 1.0 {
            crate::tooltip::tooltip(ui, &r, text);
        }
    }
}
