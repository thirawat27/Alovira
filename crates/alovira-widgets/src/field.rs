//! Text fields.

mod input;
mod tools;

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, NumericValue, Role};
use alovira_core::input::Input;
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Motion, Rect, Response, Span, Surface, TextLayout, TextStyle,
    Ui, Vec2, Widget, rect, vec2,
};

pub(crate) use self::input::take_pasted;
use self::tools::TOOLS;
use crate::editor::Editor;
use crate::rich::written;
use crate::styled::StyledText;
use crate::util::{Text, fade, glass, one_line, readable, usual_width, with};

const BULLET: char = '\u{2022}';
/// Space between a field and what is wrong with it.
const ERROR_GAP: f32 = 5.0;
/// Seconds the caret is visible, and of one blink.
const BLINK: (f64, f64) = (0.56, 1.06);

/// Lays out text with marks.
fn lay_out_marked(
    ui: &mut Ui,
    text: &str,
    marks: &[Span],
    style: &TextStyle,
    wrap: Option<f32>,
) -> Arc<TextLayout> {
    if marks.is_empty() {
        return ui.layout_text(text, style, wrap);
    }
    let surface = ui.surface;
    let dressed = |s: &Span| Span::new(s.range.clone(), written(s.mark, surface));
    let marks: Vec<Span> = marks.iter().map(dressed).collect();
    ui.layout_marked(text, &marks, style, wrap)
}

/// A field to type text into.
#[must_use = "a text field only appears with `ui.add`"]
pub struct TextField<'a> {
    hint: Text<'a>,
    text: &'a mut String,
    /// How parts of the text look, when the user can change that.
    marks: Option<&'a mut Vec<Span>>,
    tools: bool,
    icon: Option<Icon>,
    password: bool,
    search: bool,
    rows: usize,
    width: Option<f32>,
    name: Option<Text<'a>>,
    most: Option<usize>,
    accept: Option<Box<dyn Fn(char) -> bool + 'a>>,
    read_only: bool,
    error: Text<'a>,
    /// What stands before and after the text.
    beside: [Text<'a>; 2],
    /// Room at the end for what another widget puts there.
    pub(crate) end: f32,
    /// The number that the text stands for, in a field that is made for one.
    pub(crate) number: Option<NumericValue>,
}

#[derive(Default)]
struct State {
    editor: Editor,
    scroll: Vec2,
    /// When the caret last did something.
    active: f64,
    /// What is on the field pressed it just before too. The word that this selects stays selected
    /// until the pointer has really moved.
    tapped: bool,
    /// What was copied here last with its marks, which the clipboard does not keep.
    copied: (String, Vec<Span>),
}

impl State {
    /// Scrolls just enough to show the caret, and never past the end.
    fn show_caret(&mut self, c: &Content, view: Vec2, many: bool, focused: bool) {
        let (scroll, caret) = (&mut self.scroll, c.caret);
        if focused {
            scroll.x = scroll.x.min(caret.min.x).max(caret.min.x + 2.0 - view.x);
            scroll.y = scroll.y.min(caret.min.y).max(caret.max.y - view.y);
        }
        let room = vec2(if many { 0.0 } else { 2.0 }, 0.0);
        let most = (c.layout.size + room - view).max(Vec2::ZERO);
        *scroll = scroll.min(most).max(Vec2::ZERO);
    }
}

impl<'a> TextField<'a> {
    /// A field with a hint that shows while it is empty. Screen readers use the hint as its
    /// name.
    pub fn new(hint: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        Self {
            hint: hint.into(),
            text,
            marks: None,
            tools: false,
            icon: None,
            password: false,
            search: false,
            rows: 1,
            width: None,
            name: None,
            most: None,
            accept: None,
            read_only: false,
            error: "".into(),
            beside: ["".into(), "".into()],
            end: 0.0,
            number: None,
        }
    }

    /// A field in which the user can make parts of the text bold and so on: with the row of
    /// buttons above the text, which is there with more than one of [`TextField::rows`], and with
    /// the usual shortcuts.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::{RichText, StyledText, TextField};
    ///
    /// fn page(ui: &mut Ui, note: &mut StyledText) {
    ///     ui.add(TextField::styled("Note", note).rows(6));
    ///     // The same without a field.
    ///     ui.add(RichText::from(&*note));
    /// }
    /// ```
    pub fn styled(hint: impl Into<Text<'a>>, text: &'a mut StyledText) -> Self {
        let mut new = Self::new(hint, &mut text.text);
        (new.marks, new.tools) = (Some(&mut text.marks), true);
        new
    }

    /// Leaves out the buttons of [`TextField::styled`]. The shortcuts stay.
    pub fn without_tools(mut self) -> Self {
        self.tools = false;
        self
    }

    /// Puts an icon at the start.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows dots instead of letters, and never copies them.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// Adds a magnifier and a button that clears the text.
    pub fn search(mut self) -> Self {
        self.search = true;
        self.icon = Some(Icon::Search);
        self
    }

    /// Height in lines. More than one makes it wrap and accept the Enter key.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Width in points. Otherwise it fills the space, up to 420.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Identity and name for screen readers, for a field whose hint changes or says something else.
    pub fn name(mut self, name: impl Into<Text<'a>>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Takes no more characters than this. What the program puts into the text itself may be longer.
    pub fn max_length(mut self, characters: usize) -> Self {
        self.most = Some(characters);
        self
    }

    /// Takes only some characters, also of what is pasted. The program still has to check what it
    /// gets, because this does not tell whether the whole makes sense.
    ///
    /// ```
    /// use alovira_core::Ui;
    /// use alovira_widgets::TextField;
    ///
    /// fn phone(ui: &mut Ui, phone: &mut String) {
    ///     let short = !phone.is_empty() && phone.len() < 9;
    ///     let error = if short { "This is too short" } else { "" };
    ///     let field = TextField::new("Phone", phone).accept(|c| c.is_ascii_digit());
    ///     ui.add(field.prefix("+66").max_length(9).error(error));
    /// }
    /// ```
    pub fn accept(mut self, wanted: impl Fn(char) -> bool + 'a) -> Self {
        self.accept = Some(Box::new(wanted));
        self
    }

    /// Lets the user select and copy the text, but not change it.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Tells what is wrong with the text, below the field. An empty one shows nothing.
    pub fn error(mut self, error: impl Into<Text<'a>>) -> Self {
        self.error = error.into();
        self
    }

    /// Text before the one of the user, such as a currency.
    pub fn prefix(mut self, prefix: impl Into<Text<'a>>) -> Self {
        self.beside[0] = prefix.into();
        self
    }

    /// Text at the end of the field, such as a unit.
    pub fn suffix(mut self, suffix: impl Into<Text<'a>>) -> Self {
        self.beside[1] = suffix.into();
        self
    }

    /// Byte in what is shown for a byte in the text.
    fn to_shown(&self, at: usize) -> usize {
        if self.password { self.text[..at].chars().count() * BULLET.len_utf8() } else { at }
    }

    /// Byte in the text for a byte in what is shown.
    fn to_text(&self, shown: usize) -> usize {
        if self.password {
            let n = shown / BULLET.len_utf8();
            self.text.char_indices().nth(n).map_or(self.text.len(), |(i, _)| i)
        } else {
            shown.min(self.text.len())
        }
    }

    fn shown(&self) -> Cow<'_, str> {
        if self.password {
            self.text.chars().map(|_| BULLET).collect()
        } else {
            self.text.as_str().into()
        }
    }

    /// Puts the caret where the pointer is, or selects up to there.
    fn point(&self, ui: &mut Ui, s: &mut State, r: &Response, form: &Form) {
        let time = ui.ctx.time();
        let layout = lay_out_marked(ui, &self.shown(), &s.editor.marks, &form.style, form.wrap);
        let pointer = r.pointer.unwrap_or(form.inner.min);
        let at = self.to_text(layout.index_at(pointer - form.inner.min + s.scroll));
        if r.double_clicked && !self.password {
            s.editor.caret = at;
            s.editor.select_word(self.text);
            s.active = time;
        } else if r.pressed {
            s.editor.go(at, ui.ctx.input.modifiers.shift);
            s.active = time;
        } else if s.tapped && !left_its_place(&ui.ctx.input, pointer) {
            // Still a double click.
        } else if r.delta != Vec2::ZERO || !form.inner.contains(pointer) {
            // Going on past the edge keeps scrolling.
            s.editor.go(at, true);
            ui.ctx.request_repaint();
        }
    }

    /// Lays out what is shown: the text with the composition in place of the selection.
    fn lay_out(&self, ui: &mut Ui, s: &State, form: &Form, composition: &str) -> Content {
        let mut shown = self.shown();
        let chosen = s.editor.selection();
        let mut composed = 0..0;
        let mut marks = Cow::Borrowed(&s.editor.marks);
        let caret = if composition.is_empty() {
            self.to_shown(s.editor.caret)
        } else {
            shown.to_mut().replace_range(chosen.clone(), composition);
            composed = chosen.start..chosen.start + composition.len();
            if !marks.is_empty() {
                marks = Cow::Owned(s.editor.marks_with(&shown, &chosen, composition.len()));
            }
            let at = ui.ctx.input.composition_caret.unwrap_or(composition.len());
            let mut at = at.min(composition.len());
            while !composition.is_char_boundary(at) {
                at -= 1;
            }
            chosen.start + at
        };
        let chosen = match composition.is_empty() {
            true => self.to_shown(chosen.start)..self.to_shown(chosen.end),
            false => 0..0,
        };
        let layout = lay_out_marked(ui, &shown, &marks, &form.style, form.wrap);
        Content { caret: layout.caret(caret), layout, chosen, composed }
    }

    /// Draws the field without its text, and returns what the text is drawn on.
    fn draw_frame(&self, ui: &mut Ui, r: &Response, form: &Form, f: f32, clear: bool) -> Surface {
        let (area, corners, id) = (r.rect, form.corners, r.id);
        let hover = fade(ui.ctx, id.with("hover"), r.hovered);
        let surface = field_surface(ui, id, area, corners, hover, self.rows == 1);
        let ring = if self.error.is_empty() {
            ui.ctx.theme.accent.alpha(0.55 * f)
        } else {
            ui.ctx.theme.danger.alpha(0.55 + 0.35 * f)
        };
        let mut painter = ui.painter();
        if ring.a > 0.0055 {
            painter.stroke(area.expand(2.0), outer(corners), 2.0, ring);
        }
        if let Some(icon) = self.icon {
            let center = vec2(area.min.x + 22.0, form.icon_y);
            painter.icon(center, 16.0, icon, surface.secondary());
        }
        if clear {
            let center = vec2(area.max.x - 19.0, area.center().y);
            let disc = Rect::from_center_size(center, Vec2::splat(17.0));
            let ink = if surface.darkness > 0.5 { Color::BLACK } else { Color::WHITE };
            painter.fill(disc, Corners::Capsule, surface.tertiary());
            painter.icon(disc.center(), 12.0, Icon::Close, ink);
        }
        surface
    }

    /// Draws the hint or the text, with the selection and what the input method composes.
    fn draw_text(&self, ui: &mut Ui, c: &Content, form: &Form, surface: Surface, at: Vec2, f: f32) {
        if c.layout.text().is_empty() {
            let style = form.style.max_lines(self.rows);
            let hint = ui.layout_text(&self.hint, &style, Some(form.inner.width()));
            ui.painter().text(form.inner.min, &hint, surface.tertiary());
        }
        for (at, words) in form.beside.iter().flatten() {
            ui.painter().text(*at, words, surface.secondary());
        }
        let accent = ui.ctx.theme.accent;
        let mut painter = ui.painter().clipped(form.inner.expand(2.0));
        if f > 0.01 && !c.chosen.is_empty() {
            for part in c.layout.selection(c.chosen.start, c.chosen.end) {
                painter.fill(part.translate(at), Corners::Round(3.0), accent.alpha(0.30 * f));
            }
        }
        painter.text(at, &c.layout, surface.text());
        for part in c.layout.selection(c.composed.start, c.composed.end) {
            let part = part.translate(at);
            let line = rect(part.min.x, part.max.y - 2.0, part.width(), 1.4);
            painter.fill(line, Corners::Sharp, surface.text().fade(0.8));
        }
    }

    fn role(&self) -> Role {
        if self.number.is_some() {
            Role::SpinButton
        } else if self.password {
            Role::PasswordInput
        } else if self.rows > 1 {
            Role::MultilineTextInput
        } else if self.icon == Some(Icon::Search) {
            Role::SearchInput
        } else {
            Role::TextInput
        }
    }
}

/// Places and style of a field.
struct Form {
    style: TextStyle,
    corners: Corners,
    /// Where the text is.
    inner: Rect,
    /// Width at which the text wraps, in a field with more than one line.
    wrap: Option<f32>,
    icon_y: f32,
    /// What stands before and after the text, each with its place.
    beside: [Option<(Vec2, Arc<TextLayout>)>; 2],
}

/// What stands in a field, with ranges in the text that is shown.
struct Content {
    layout: Arc<TextLayout>,
    caret: Rect,
    chosen: Range<usize>,
    composed: Range<usize>,
}

/// Draws what a field lies on, which `hover` lights up.
pub(crate) fn field_surface(
    ui: &mut Ui,
    id: Id,
    area: Rect,
    corners: Corners,
    hover: f32,
    reacts: bool,
) -> Surface {
    if ui.surface.glass {
        let fill = ui.surface.fill().fade(1.0 + 0.4 * hover);
        ui.painter().fill(area, corners, fill);
        return ui.surface;
    }
    let mut m = ui.ctx.theme.regular;
    m.blur = m.blur.max(4.0);
    ui.glass(id, glass(area, corners, m), reacts)
}

/// Draws the blinking caret, and tells the input method where it is.
pub(crate) fn draw_caret(ui: &mut Ui, caret: Rect, inner: Rect, since: f64, steady: bool) {
    let t = since.rem_euclid(BLINK.1);
    if steady || t < BLINK.0 {
        let bar = rect(caret.min.x, caret.min.y + 1.0, 2.0, caret.height() - 2.0);
        let accent = ui.ctx.theme.accent;
        ui.painter().clipped(inner.expand(2.0)).fill(bar, Corners::Round(1.0), accent);
    }
    let next = if t < BLINK.0 { BLINK.0 - t } else { BLINK.1 - t };
    ui.ctx.request_repaint_after(Duration::from_secs_f64(next.max(0.001)));
    ui.ctx.set_text_caret(rect(caret.min.x, caret.min.y, 1.0, caret.height()));
}

impl TextField<'_> {
    /// Lays out what is wrong, for a field of this width.
    fn lay_out_error(&self, ui: &mut Ui, width: f32) -> Option<Arc<TextLayout>> {
        let style = ui.ctx.theme.caption();
        let room = (width - 28.0).max(10.0);
        (!self.error.is_empty()).then(|| ui.layout_text(&self.error, &style, Some(room)))
    }

    /// Height of a line of text.
    fn row(ui: &Ui) -> f32 {
        (1.28 * ui.ctx.theme.body_size).ceil()
    }

    /// Where everything is in the field, below `tools` of this height. `clears` tells that there is
    /// a cross at the end.
    fn form(&self, ui: &mut Ui, area: Rect, tools: f32, clears: bool) -> Form {
        /// Space between the text and what stands beside it, and the most that this may take.
        const BESIDE: (f32, f32) = (6.0, 0.35);
        let (row, many, style) = (Self::row(ui), self.rows > 1, ui.ctx.theme.body());
        let mut left = if self.icon.is_some() { 36.0 } else { 14.0 };
        let mut right = self.end + if clears { 34.0 } else { 14.0 };
        let [before, after] = [0, 1].map(|i| {
            let (words, room) = (&self.beside[i], BESIDE.1 * area.width());
            (!words.is_empty()).then(|| one_line(ui, words, &style, room))
        });
        let theme = &ui.ctx.theme;
        let starts = left;
        left += before.as_ref().map_or(0.0, |t| t.size.x + BESIDE.0);
        let ends = right + after.as_ref().map_or(0.0, |t| t.size.x);
        right = ends + if after.is_some() { BESIDE.0 } else { 0.0 };
        let top = if many { 11.0 } else { ((area.height() - row) * 0.5).max(0.0) };
        let inner = Rect::from_min_max(
            area.min + vec2(left, top + tools),
            vec2((area.max.x - right).max(area.min.x + left), area.max.y - top),
        );
        let corners = if many { Corners::Smooth(16.0) } else { Corners::Capsule };
        let y = inner.min.y;
        Form {
            style,
            corners: theme.corners(corners, area.size()),
            inner,
            wrap: many.then(|| inner.width().max(10.0)),
            icon_y: if many { inner.min.y + row * 0.5 } else { area.center().y },
            beside: [
                before.map(|t| (vec2(area.min.x + starts, y), t)),
                after.map(|t| (vec2(area.max.x - ends, y), t)),
            ],
        }
    }
}

impl TextField<'_> {
    /// Writes what is wrong below the field.
    fn draw_error(&self, ui: &mut Ui, id: Id, area: Rect, error: &Arc<TextLayout>) {
        let place =
            Rect::from_min_size(area.min + vec2(14.0, area.height() + ERROR_GAP), error.size);
        let ink = readable(ui, ui.ctx.theme.danger);
        ui.painter().text(place.min, error, ink);
        ui.describe(|| AccessNode::new(id.with("error"), Role::Label, place, &*self.error));
    }
}

/// Whether the pointer went farther from where it was pressed than an unsteady hand does.
pub(crate) fn left_its_place(input: &Input, pointer: Vec2) -> bool {
    pointer.distance(input.press_origin) > Input::DOUBLE_CLICK_DISTANCE
}

impl Widget for TextField<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        let id = ui.name(("field", self.name.as_ref().unwrap_or(&self.hint)));
        let many = self.rows > 1;
        let tools = if self.tools && many && !self.read_only { TOOLS } else { 0.0 };
        let height = if many {
            Self::row(ui) * self.rows as f32 + 22.0 + tools
        } else {
            ui.ctx.theme.control_height
        };
        let width = self.width.unwrap_or(usual_width(ui, 80.0));
        let sense = ui.ctx.drag_sense();
        let error = self.lay_out_error(ui, width);
        let below = error.as_ref().map_or(0.0, |e| ERROR_GAP + e.size.y);
        let whole = ui.allocate(vec2(width, height + below));
        let area = Rect::from_min_size(whole.min, vec2(whole.width(), height));
        let mut r = ui.interact(id, area, sense);
        ui.focusable(&r);
        let before = self.text.clone();
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        s.editor.sync(self.text, self.marks.as_deref().map_or(&[], |m| m));

        // A finger that lands may be about to scroll, so it counts when it is lifted.
        let finger = ui.ctx.has_finger();
        let tapped = finger && r.released && r.clicked;
        if r.pressed {
            s.tapped = r.double_clicked;
        }
        if tapped || (r.pressed && !finger) {
            ui.ctx.set_focus(Some(id));
            r.focused = true;
        }
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }
        let clear = self.clear_button(ui, &mut s, &mut r).is_some();
        let tool = if tools > 0.0 { self.use_tools(ui, &mut s, &mut r) } else { None };

        let form = self.form(ui, area, tools, clear && !self.text.is_empty());
        let inner = form.inner;

        let composition = self.take_all(ui, &mut s, &r, &form, tapped);
        let composing = !composition.is_empty();

        let content = self.lay_out(ui, &s, &form, &composition);
        s.show_caret(&content, inner.size(), many, r.focused);
        let origin = inner.min - s.scroll;
        let focused = r.focused && ui.ctx.focus() == Some(id);
        let f = ui.ctx.animate(id.with("focus"), if focused { 1.0 } else { 0.0 }, Motion::SMOOTH);
        let f = f.clamp(0.0, 1.0);
        let surface = self.draw_frame(ui, &r, &form, f, clear && !self.text.is_empty());
        if tools > 0.0 {
            self.draw_tools(ui, &s.editor, &r, tool, surface);
        }
        self.draw_text(ui, &content, &form, surface, origin, f);
        if focused && !self.read_only {
            let since = ui.ctx.time() - s.active;
            draw_caret(ui, content.caret.translate(origin), inner, since, composing);
        }

        if let Some(marks) = &mut self.marks {
            r.changed = **marks != s.editor.marks;
            marks.clone_from(&s.editor.marks);
        }
        r.changed |= *self.text != before;
        if r.changed {
            // Whatever shows the text before the field in the layout is a frame behind.
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, s);
        if let Some(error) = error {
            self.draw_error(ui, id, area, &error);
        }
        ui.describe(|| {
            let name = self.name.as_ref().unwrap_or(&self.hint).clone();
            let node = AccessNode::new(id, self.role(), area, name).value(self.shown());
            with(node, |n| n.number = self.number)
        });
        r
    }
}

/// Corners of the outline around a field.
fn outer(c: Corners) -> Corners {
    match c {
        Corners::Smooth(r) => Corners::Smooth(r + 2.0),
        other => other,
    }
}

/// Where a field notes the frame in which Enter was pressed.
pub(crate) fn submitted_key(id: alovira_core::Id) -> alovira_core::Id {
    id.with("submitted")
}
