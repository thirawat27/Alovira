//! What an assistant did, step by step, and where it knows things from.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Rect, Response, Sense, Ui, Widget, rect, vec2};

use crate::button::Button;
use crate::show::Spinner;
use crate::util::{Text, fade, medium, offer_hand, one_line, turning_arrow};
use crate::widgets::Widgets;

/// How far a step is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceState {
    /// It has not begun.
    Waiting,
    /// It goes on now.
    Running,
    /// It is over.
    #[default]
    Done,
    /// It went wrong.
    Failed,
}

/// One step of a [`Trace`].
#[derive(Clone, Debug)]
#[must_use = "a step belongs into a `Trace`"]
pub struct TraceStep<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    detail: Text<'a>,
    state: TraceState,
}

impl<'a> TraceStep<'a> {
    /// A step that is done, in a few words.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self { label: label.into(), icon: None, detail: "".into(), state: TraceState::Done }
    }

    /// What kind of step it is, such as a search.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// More about it, which a click shows.
    pub fn detail(mut self, detail: impl Into<Text<'a>>) -> Self {
        self.detail = detail.into();
        self
    }

    /// How far it is.
    pub fn state(mut self, state: TraceState) -> Self {
        self.state = state;
        self
    }
}

/// The steps in which something is done: what an assistant thinks, looks for and calls. A line runs through
/// them.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::{Trace, TraceState, TraceStep};
///
/// fn work(ui: &mut Ui) {
///     ui.add(Trace::new("Work", &[
///         TraceStep::new("Read the question"),
///         TraceStep::new("Looked for trains").icon(Icon::Search).detail("Bangkok to Rayong, Friday"),
///         TraceStep::new("Comparing prices").state(TraceState::Running),
///     ]));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Trace<'a> {
    name: Text<'a>,
    steps: &'a [TraceStep<'a>],
}

impl<'a> Trace<'a> {
    /// Some steps. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, steps: &'a [TraceStep<'a>]) -> Self {
        Self { name: name.into(), steps }
    }
}

impl Widget for Trace<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const ROW: f32 = 30.0;
        /// Where the words begin, behind the mark.
        const INSET: f32 = 30.0;
        let id = ui.name(("trace", &*self.name));
        let (start, width) = (ui.cursor(), ui.available_width());
        let spacing = std::mem::replace(&mut ui.spacing, 0.0);
        let row = ui.ctx.theme.dense(ROW);
        for (i, step) in self.steps.iter().enumerate() {
            let sense = if step.detail.is_empty() { Sense::Hover } else { Sense::Click };
            let r = ui.allocate_response(id.with(i), vec2(width, row), sense);
            let key = r.id.with("open");
            let open = ui.ctx.get::<bool>(key) ^ r.clicked;
            ui.ctx.set(key, open);
            if !step.detail.is_empty() {
                ui.focusable(&r);
                offer_hand(ui, &r);
            }
            show_step(ui, step, &r, open);
            let top = r.rect.max.y;
            if open {
                let (style, ink) = (ui.ctx.theme.caption(), ui.surface.secondary());
                let text = ui.layout_text(&step.detail, &style, Some((width - INSET).max(10.0)));
                let place = ui.allocate(vec2(width, text.size.y + 8.0));
                ui.painter().text(place.min + vec2(INSET, 0.0), &text, ink);
            }
            if i + 1 < self.steps.len() {
                let (x, line) = (r.rect.min.x + 10.0, ui.surface.separator());
                let (from, to) = (r.rect.center().y + 11.0, ui.cursor().y + 0.5 * row - 11.0);
                ui.painter().fill(rect(x, from, 1.0, (to - from).max(0.0)), 0.0, line);
                debug_assert!(top <= ui.cursor().y);
            }
        }
        let end = vec2(start.x + width, ui.cursor().y);
        crate::fold::end_without_spacing(ui, spacing, !self.steps.is_empty());
        let r = Response::idle(id, Rect::from_min_max(start, end));
        ui.describe(|| AccessNode::new(id, Role::Group, r.rect, &*self.name));
        r
    }
}

/// Draws the line of a step.
fn show_step(ui: &mut Ui, step: &TraceStep, r: &Response, open: bool) {
    let (s, theme) = (ui.surface, &ui.ctx.theme);
    let (accent, danger, words) = (theme.accent, theme.danger, &theme.words);
    let spoken = match step.state {
        TraceState::Waiting => words.not_done,
        TraceState::Running => words.running,
        TraceState::Done => words.done,
        TraceState::Failed => words.failed,
    };
    let style = medium(theme.body_size - 1.0);
    let more = !step.detail.is_empty();
    let c = vec2(r.rect.min.x + 10.5, r.rect.center().y);
    let (icon, ink) = match step.state {
        TraceState::Failed => (Icon::Warning, danger),
        TraceState::Waiting => (step.icon.unwrap_or(Icon::Clock), s.tertiary()),
        TraceState::Running => (step.icon.unwrap_or(Icon::Clock), accent),
        TraceState::Done => (step.icon.unwrap_or(Icon::Check), s.secondary()),
    };
    if step.state == TraceState::Running {
        let place = Rect::from_center_size(c, vec2(16.0, 16.0));
        ui.at(r.id.with("turns"), place, |ui| ui.add(Spinner::new().diameter(16.0)));
    } else {
        ui.painter().icon(c, 16.0, icon, ink);
    }
    let room = r.rect.width() - 30.0 - if more { 22.0 } else { 0.0 };
    let label = one_line(ui, &step.label, &style, room);
    let hover = fade(ui.ctx, r.id.with("hover"), r.hovered && more);
    let words = match step.state {
        TraceState::Waiting => s.tertiary(),
        TraceState::Failed => danger,
        _ => s.secondary().lerp(s.text(), hover),
    };
    let at = vec2(r.rect.min.x + 30.0, c.y - 0.5 * label.size.y);
    ui.painter().text(at, &label, words);
    let turned = fade(ui.ctx, r.id.with("turned"), open);
    if more {
        let at = vec2(at.x + label.size.x + 14.0, c.y);
        turning_arrow(&mut ui.painter(), at, turned, (4.0, 1.7), s.tertiary());
        ui.focus_ring(r.id, r.rect.shrink(2.0), 6.0);
    }
    ui.describe(|| {
        let role = if more { Role::Button } else { Role::ListItem };
        let node = AccessNode::new(r.id, role, r.rect, &*step.label).value(spoken);
        if more { node.expanded(open) } else { node }
    });
}

/// Where an answer comes from: numbers with titles, such as pages on the web.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Sources;
///
/// fn sources(ui: &mut Ui) {
///     let pages = ["State Railway of Thailand", "Weather in Rayong"];
///     if let Some(i) = Sources::new(&pages).show(ui) {
///         // Open page `i`, after a look at its address.
///     }
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "they only appear with `show`"]
pub struct Sources<'a, S> {
    titles: &'a [S],
}

impl<'a, S: AsRef<str>> Sources<'a, S> {
    /// The titles in the order of their numbers.
    pub fn new(titles: &'a [S]) -> Self {
        Self { titles }
    }

    /// Shows them, and returns the index of the one that was clicked.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let mut clicked = None;
        ui.flow(self.titles.len(), |ui, i| {
            let label = format!("{}  {}", i + 1, self.titles[i].as_ref());
            if ui.add(Button::new(label).small()).clicked {
                clicked = Some(i);
            }
        });
        clicked
    }
}
