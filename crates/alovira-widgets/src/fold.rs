//! Titles that a click opens and closes.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Id, Motion, Rect, Response, Sense, Spring, Ui, vec2};

use crate::show::separator;
use crate::util::{follow, offer_hand, one_line, semibold, turning_arrow};

/// A list of titles, of which one at a time shows its content. For questions and answers, or for
/// settings that are rarely needed.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Accordion, Widgets};
///
/// const HELP: [(&str, &str); 2] =
///     [("Where are my files?", "On this computer."), ("Is it free?", "Yes, for everyone.")];
///
/// fn help(ui: &mut Ui, open: &mut Option<usize>) {
///     let titles = HELP.map(|(title, _)| title);
///     Accordion::new(open).show(ui, &titles, |ui, i| {
///         ui.label(HELP[i].1);
///     });
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct Accordion<'a> {
    open: &'a mut Option<usize>,
}

impl<'a> Accordion<'a> {
    /// The title at `open` shows its content.
    pub fn new(open: &'a mut Option<usize>) -> Self {
        Self { open }
    }

    /// Shows the titles. `content` runs with the index of the one that is open, and of one that has
    /// not closed yet. The response tells whether the user opened or closed one.
    pub fn show<S: AsRef<str>>(
        self,
        ui: &mut Ui,
        titles: &[S],
        mut content: impl FnMut(&mut Ui, usize),
    ) -> Response {
        const HEIGHT: f32 = 42.0;
        const BELOW: f32 = 12.0;
        let id = ui.name("accordion");
        let before = *self.open;
        let start = ui.cursor();
        let spacing = std::mem::replace(&mut ui.spacing, 0.0);
        for (i, title) in titles.iter().enumerate() {
            if i > 0 {
                separator(ui);
            }
            let is_open = before == Some(i);
            let fold = Fold { id: id.with(i), title: title.as_ref(), height: HEIGHT, spacing };
            let (now, _) = fold.show(ui, is_open && *self.open == before, |ui| {
                content(ui, i);
                ui.space(BELOW);
            });
            if now != is_open && *self.open == before {
                *self.open = now.then_some(i);
            }
        }
        let end = vec2(start.x + ui.available_width(), ui.cursor().y);
        end_without_spacing(ui, spacing, !titles.is_empty());
        let mut r = Response::idle(id, Rect::from_min_max(start, end));
        r.changed = *self.open != before;
        if r.changed {
            // The one that was open may be above the other one, and was drawn by now.
            ui.ctx.request_relayout();
        }
        r
    }
}

/// Shows a title that hides or shows what is below it, and keeps in mind which.
pub(crate) fn collapsing<R>(
    ui: &mut Ui,
    title: &str,
    open_at_first: bool,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = ui.name(("collapsing", title));
    let open = ui.ctx.try_get(id).unwrap_or(open_at_first);
    let spacing = std::mem::replace(&mut ui.spacing, 0.0);
    let (open, inner) = Fold { id, title, height: 30.0, spacing }.show(ui, open, content);
    ui.ctx.set(id, open);
    end_without_spacing(ui, spacing, true);
    inner
}

/// Gives a region its spacing back after it was zero for a while. The gap before the next widget
/// was left out then, and comes now if anything was `shown`.
pub(crate) fn end_without_spacing(ui: &mut Ui, spacing: f32, shown: bool) {
    ui.spacing = spacing;
    if shown {
        let end = ui.cursor();
        ui.advance_to(end + vec2(0.0, spacing), end);
    }
}

/// A title above what it hides.
struct Fold<'a> {
    id: Id,
    title: &'a str,
    /// Of the title.
    height: f32,
    /// Between the widgets of the content.
    spacing: f32,
}

impl Fold<'_> {
    /// Where the title and the content begin, behind the arrow.
    const INSET: f32 = 22.0;
    /// Between the title and the content.
    const ABOVE: f32 = 4.0;

    /// Shows it in a region without spacing. Returns whether it is open after a click, and what the
    /// content returned while a part of it is seen.
    fn show<R>(
        self,
        ui: &mut Ui,
        open: bool,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> (bool, Option<R>) {
        let Self { id, title, .. } = self;
        let r = ui.allocate_response(id, vec2(ui.available_width(), self.height), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let open = open ^ r.clicked;
        let goal = if open { 1.0 } else { 0.0 };
        let motion = ui.ctx.motion(Motion::new(0.40, 0.84));
        let t = follow(ui.ctx, id.with("open"), goal, goal, motion, Spring::PRECISION);

        let (s, style) = (ui.surface, semibold(ui.ctx.theme.body_size));
        let layout = one_line(ui, title, &style, r.rect.width() - Self::INSET);
        let (left, y) = (r.rect.min.x, r.rect.center().y);
        let mut painter = ui.painter();
        turning_arrow(&mut painter, vec2(left + 8.0, y), t, (5.0, 2.1), s.secondary());
        painter.text(vec2(left + Self::INSET, y - 0.5 * layout.size.y), &layout, s.text());
        ui.focus_ring(id, r.rect.shrink(3.5), 4.5);
        ui.describe(|| AccessNode::new(id, Role::Button, r.rect, title).expanded(open));

        let known = ui.ctx.try_get::<f32>(id.with("height"));
        let seen = t > 0.002 || (open && known.is_none());
        (open, seen.then(|| self.unfold(ui, t, known, content)))
    }

    /// Shows as much of the content as is open, whose height is known from the last time.
    fn unfold<R>(
        self,
        ui: &mut Ui,
        t: f32,
        known: Option<f32>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let (top, width) = (ui.cursor(), ui.available_width());
        let shown = known.unwrap_or(0.0) * t.max(0.0);
        // What is open may cast shadows and swell. On its way, it ends at the next title.
        let room = if t > 0.98 { 40.0 } else { 0.0 };
        let clip = Rect::from_min_max(
            top - vec2(room + 8.0, 0.0),
            top + vec2(width + room + 8.0, shown + room),
        );
        let start = top + vec2(Self::INSET, Self::ABOVE);
        let end = vec2(top.x + width, ui.area().max.y).max(start);
        let area = Rect::from_min_max(start, end);
        let opacity = (t - 0.15) / 0.85;
        let placed = ui.faded(opacity, |ui| {
            ui.clipped(clip, |ui| {
                ui.at(self.id.with("content"), area, |ui| {
                    ui.spacing = self.spacing;
                    content(ui)
                })
            })
        });
        let height = placed.rect.height() + Self::ABOVE;
        if known.is_none_or(|k| (k - height).abs() > 0.5) {
            ui.ctx.set(self.id.with("height"), height);
            ui.ctx.request_relayout();
        }
        ui.allocate(vec2(width, shown));
        placed.inner
    }
}
