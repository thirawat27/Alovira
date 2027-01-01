//! Text with parts that look different, and links in it.

use std::ops::Range;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Cursor, Mark, Response, Sense, Span, Surface, TextStyle, Ui, Widget};

use crate::styled::StyledText;
use crate::util::with;

/// What a part of a [`RichText`] is.
#[derive(Clone, Debug, PartialEq)]
enum Part {
    Marked(Mark),
    Code,
    /// It was written in a field, and looks like there.
    Written(Mark),
    /// An address, and how its text looks apart from being a link.
    Link(String, Mark),
}

/// Text of which some parts are bold, colored or links.
///
/// ```
/// use alovira_core::{Color, Mark, Ui};
/// use alovira_widgets::RichText;
///
/// fn hint(ui: &mut Ui) {
///     let text = RichText::new("Press ").code("Ctrl+K").push(" to find ").bold("everything");
///     let text = text.marked(" at once", Mark::color(Color::GREEN)).push(". ");
///     ui.add(text.link("Read more", "https://example.com"));
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use = "it only appears with `ui.add` or `show`"]
pub struct RichText {
    text: String,
    parts: Vec<(Range<usize>, Part)>,
    style: Option<TextStyle>,
    quiet: bool,
}

impl RichText {
    /// Begins with some text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }

    fn add_part(mut self, text: &str, part: Part) -> Self {
        let start = self.text.len();
        self.text.push_str(text);
        self.parts.push((start..self.text.len(), part));
        self
    }

    /// Goes on with text like at the beginning.
    pub fn push(mut self, text: &str) -> Self {
        self.text.push_str(text);
        self
    }

    /// Goes on with text that looks different.
    pub fn marked(self, text: &str, mark: Mark) -> Self {
        self.add_part(text, Part::Marked(mark))
    }

    /// Goes on with bold text.
    pub fn bold(self, text: &str) -> Self {
        self.marked(text, Mark::BOLD)
    }

    /// Goes on with text that leans to the side.
    pub fn italic(self, text: &str) -> Self {
        self.marked(text, Mark::ITALIC)
    }

    /// Goes on with the name of a key or a piece of a program.
    pub fn code(self, text: &str) -> Self {
        self.add_part(text, Part::Code)
    }

    /// Goes on with a link.
    pub fn link(self, text: &str, address: impl Into<String>) -> Self {
        self.link_marked(text, address, Mark::PLAIN)
    }

    pub(crate) fn link_marked(self, text: &str, address: impl Into<String>, mark: Mark) -> Self {
        self.add_part(text, Part::Link(address.into(), mark))
    }

    /// Size and weight of all of it. Otherwise it is like a label.
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Less important text.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// All of it without the looks.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Shows it. Returns the address of a link that was clicked. With `ui.add` it opens in the
    /// browser instead.
    pub fn show(self, ui: &mut Ui) -> Option<String> {
        self.show_in(ui, Role::Label, self.style).1
    }

    /// How the parts look on a surface. The pointer may be on a link.
    fn spans(&self, s: Surface, accent: Color, hovered: Option<usize>) -> Vec<Span> {
        let spans = self.parts.iter().enumerate().map(|(i, (range, part))| {
            let mark = match part {
                Part::Marked(m) => *m,
                Part::Written(m) => written(*m, s),
                Part::Code => {
                    with(Mark::MONOSPACE, |m| m.background = Some(s.fill())).and(Mark::scale(0.92))
                }
                Part::Link(_, m) => {
                    // Not by the color alone, for those who cannot tell it apart.
                    let underline = m.underline || s.contrast || hovered == Some(i);
                    with(*m, |m| {
                        m.color = Some(accent);
                        m.underline = underline;
                    })
                }
            };
            Span::new(range.clone(), mark)
        });
        spans.collect()
    }

    /// Shows it in a style, or in the usual one. Returns also the address of a link that was
    /// clicked.
    pub(crate) fn show_in(
        &self,
        ui: &mut Ui,
        role: Role,
        style: Option<TextStyle>,
    ) -> (Response, Option<String>) {
        let id = ui.name(("rich", &*self.text));
        let (s, accent) = (ui.surface, ui.ctx.theme.accent);
        // Which link the pointer was on in the last frame. Its line follows from that.
        let hovered: Option<usize> = ui.ctx.take(id);
        let spans = self.spans(s, accent, hovered);
        let style = style.unwrap_or(ui.ctx.theme.body());
        let width = (!ui.is_horizontal()).then(|| ui.available_width().max(10.0));
        let layout = ui.layout_marked(&self.text, &spans, &style, width);
        let place = ui.allocate(layout.size);
        let ink = if self.quiet { s.secondary() } else { s.text() };
        ui.painter().text(place.min, &layout, ink);
        ui.readable(place.min, &layout);
        // A text that is nothing but a link is read out once.
        let whole = 0..self.text.len();
        if !self.parts.iter().any(|(r, p)| *r == whole && matches!(p, Part::Link(..))) {
            ui.describe(|| AccessNode::new(id, role, place, &*self.text));
        }

        let (mut clicked, mut on) = (None, None);
        for (i, (range, part)) in self.parts.iter().enumerate() {
            let Part::Link(address, _) = part else { continue };
            // A link that wraps has a part on every line, and the first one gets the keyboard.
            for (n, area) in layout.areas(range.start, range.end).iter().enumerate() {
                let area = area.translate(place.min);
                let r = ui.interact(id.with((i, n)), area, Sense::Click);
                if n == 0 {
                    ui.focusable(&r);
                    ui.focus_ring(r.id, area, 4.0);
                    let name = &self.text[range.clone()];
                    ui.describe(|| AccessNode::new(r.id, Role::Link, area, name));
                }
                if r.hovered {
                    on = Some(i);
                    ui.ctx.set_cursor(Cursor::Hand);
                }
                if r.clicked {
                    clicked = Some(address.clone());
                }
            }
        }
        if on != hovered {
            ui.ctx.request_repaint();
        }
        if let Some(i) = on {
            ui.ctx.set(id, i);
        }
        let mut r = Response::idle(id, place);
        r.clicked = clicked.is_some();
        (r, clicked)
    }
}

/// How a mark of a [`StyledText`] looks: code gets a color behind it.
pub(crate) fn written(mark: Mark, surface: Surface) -> Mark {
    if mark.monospace { Mark::background(surface.fill()).and(mark) } else { mark }
}

impl From<&StyledText> for RichText {
    /// Shows what was written in a [`TextField::styled`](crate::TextField::styled).
    fn from(t: &StyledText) -> Self {
        let parts = t.spans().iter().map(|s| (s.range.clone(), Part::Written(s.mark))).collect();
        Self { text: t.text().into(), parts, ..Self::default() }
    }
}

impl Widget for RichText {
    /// Links open in the browser.
    fn show(self, ui: &mut Ui) -> Response {
        let (r, clicked) = self.show_in(ui, Role::Label, self.style);
        if let Some(address) = clicked {
            ui.ctx.open_url(address);
        }
        r
    }
}
