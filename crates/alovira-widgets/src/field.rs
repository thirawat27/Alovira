//! Text fields.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use alovira_core::access::{AccessNode, AccessRequest, NumericValue, Role};
use alovira_core::input::{Event, Input, Key};
use alovira_core::{
    Color, Corners, Cursor, Icon, Id, Mark, Motion, Rect, Response, Sense, Span, Surface,
    TextLayout, TextStyle, Ui, Vec2, Widget, Words, rect, vec2,
};

use crate::editor::{Editor, Step};
use crate::rich::written;
use crate::styled::StyledText;
use crate::util::{Text, asked, fade, glass, one_line, readable, usual_width, with};

const BULLET: char = '\u{2022}';
/// Height of the row with the styles, in points.
const TOOLS: f32 = 36.0;
/// Space between a field and what is wrong with it.
const ERROR_GAP: f32 = 5.0;
/// Seconds the caret is visible, and of one blink.
const BLINK: (f64, f64) = (0.56, 1.06);

/// A button above a text with styles.
struct Tool {
    name: fn(&Words) -> &'static str,
    sign: &'static str,
    mark: Mark,
}

const ALL_TOOLS: [Tool; 5] = [
    Tool { name: |w| w.bold, sign: "B", mark: Mark::BOLD },
    Tool { name: |w| w.italic, sign: "I", mark: Mark::ITALIC },
    Tool { name: |w| w.underline, sign: "U", mark: Mark::UNDERLINE },
    Tool { name: |w| w.strikethrough, sign: "S", mark: Mark::STRIKE },
    Tool { name: |w| w.code, sign: "</>", mark: Mark::MONOSPACE },
];

/// The line the caret is on. On macOS a wrapped line ends at the wrap, and a caret sitting on
/// that wrap belongs to the line before it.
fn shown_line(
    ui: &mut Ui,
    text: &str,
    marks: &[Span],
    wrap: Option<f32>,
    caret: usize,
) -> Range<usize> {
    if !cfg!(target_os = "macos") {
        return Editor::line(text, caret);
    }
    let style = ui.ctx.theme.body();
    let layout = lay_out_marked(ui, text, marks, &style, wrap);
    let mut row = layout.line_of(caret);
    if row > 0 {
        let prev = &layout.lines[row - 1];
        let line = &layout.lines[row];
        if caret == line.start && prev.end == caret && !text[..caret].ends_with('\n') {
            row -= 1;
        }
    }
    let line = &layout.lines[row];
    line.start..line.end
}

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
    /// The press that is held was the third of a triple click.
    triple: bool,
    /// The word that a double click selected, while the pointer still drags from it.
    word_drag: Option<Range<usize>>,
    /// The line that a triple click selected, while the pointer still drags from it.
    line_drag: Option<Range<usize>>,
    /// What was copied here last with its marks, which the clipboard does not keep.
    copied: (String, Vec<Span>),
    /// What Control+K last removed from a password. It stays in this field.
    #[cfg(target_os = "macos")]
    password_kill: String,
    /// Page keys and Control with Up or Down scrolled, and left the caret where it is.
    held_scroll: bool,
}

/// What Control+K last removed, which Control+Y puts back, and whether the last key was a kill.
#[cfg(target_os = "macos")]
pub(crate) fn kill_ring() -> Id {
    Id::new("macos kill")
}

impl State {
    /// Scrolls just enough to show the caret, and never past the end.
    fn show_caret(&mut self, c: &Content, view: Vec2, many: bool, focused: bool) {
        let (scroll, caret) = (&mut self.scroll, c.caret);
        if focused && !self.held_scroll {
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

    /// What the field takes of a new text that replaces a part of the old one.
    fn taken(&self, new: &str, replaced: Range<usize>) -> String {
        let count = |s: &str| s.chars().count();
        let left = |most: usize| {
            most.saturating_sub(count(self.text) - count(&self.text[replaced.clone()]))
        };
        let wanted = |c: &char| self.accept.as_ref().is_none_or(|f| f(*c));
        new.chars().filter(wanted).take(self.most.map_or(usize::MAX, left)).collect()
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

    /// Keys that edit or leave the field. Returns whether one was pressed.
    fn keys(&mut self, ui: &mut Ui, s: &mut State, wrap: Option<f32>, view: f32) -> bool {
        let (m, time) = (ui.ctx.input.modifiers, ui.ctx.time());
        let (many, edits) = (self.rows > 1, !self.read_only);
        // On macOS the Command key goes to the ends of the line or of the text.
        // A password keeps every step to one letter, so that its length is all that shows.
        let to_ends = cfg!(target_os = "macos") && m.command && !self.password;
        // Cocoa text fields use Control with a letter, and Control with Left or Right, for the
        // ends of a line and for one letter.
        let cocoa = cfg!(target_os = "macos") && m.ctrl && !m.command;
        // Steps of a word would tell where the words of a password are.
        // On macOS those steps belong to Option, as in other programs there.
        let by_words = if cfg!(target_os = "macos") {
            m.alt && !self.password && !to_ends
        } else {
            (m.ctrl || m.alt) && !self.password && !to_ends
        };
        let step = if by_words { Step::Word } else { Step::Letter };
        let keys = ui.ctx.input.take_keys();
        let any = !keys.is_empty();
        #[cfg(target_os = "macos")]
        let (mut killed, mut kill_chain) = ui.ctx.get::<(String, bool)>(kill_ring());
        #[cfg(target_os = "macos")]
        let mut password_kill = s.password_kill.clone();
        for key in keys {
            #[cfg(target_os = "macos")]
            let mut kept = false;
            let pressed = key;
            let key = match key {
                Key::Char('p') if cocoa => Key::Up,
                Key::Char('n') if cocoa => Key::Down,
                // Control+V goes a page down, as in other fields on macOS.
                Key::Char('v') if cocoa && many => Key::PageDown,
                other => other,
            };
            // On macOS, Page Up, Page Down, and Control with Up or Down scroll and leave the caret.
            // Shift, Option, and Control+V still move it.
            let scrolls = cfg!(target_os = "macos")
                && !m.shift
                && !m.alt
                && match pressed {
                    Key::PageUp | Key::PageDown => true,
                    Key::Up | Key::Down => cocoa,
                    _ => false,
                };
            if scrolls {
                let style = ui.ctx.theme.body();
                let layout = lay_out_marked(ui, self.text, &s.editor.marks, &style, wrap);
                let most = (layout.size.y - view).max(0.0);
                let down = matches!(pressed, Key::PageDown | Key::Down);
                s.scroll.y =
                    if down { (s.scroll.y + view).min(most) } else { (s.scroll.y - view).max(0.0) };
                s.held_scroll = true;
                #[cfg(target_os = "macos")]
                {
                    kill_chain = false;
                }
                continue;
            }
            s.held_scroll = false;
            let e = &mut s.editor;
            let chosen = e.selection();
            match key {
                Key::Char('a') if cocoa => e.go(Editor::line(self.text, e.caret).start, m.shift),
                Key::Char('e') if cocoa => e.go(Editor::line(self.text, e.caret).end, m.shift),
                Key::Char('b') if cocoa && m.alt && !self.password => {
                    e.go(Editor::before(self.text, e.caret, Step::Word), m.shift)
                }
                Key::Char('f') if cocoa && m.alt && !self.password => {
                    e.go(Editor::after(self.text, e.caret, Step::Word), m.shift)
                }
                Key::Char('b') if cocoa => {
                    e.go(Editor::before(self.text, e.caret, Step::Letter), m.shift)
                }
                Key::Char('f') if cocoa => {
                    e.go(Editor::after(self.text, e.caret, Step::Letter), m.shift)
                }
                Key::Char('h') if cocoa && edits => e.delete(self.text, false, Step::Letter, time),
                Key::Char('d') if cocoa && edits => e.delete(self.text, true, Step::Letter, time),
                Key::Char('t') if cocoa && edits => e.transpose(self.text, time),
                // Control+O opens a line after the caret, and leaves the caret where it is.
                Key::Char('o') if cocoa && edits && many => {
                    let at = e.selection().start;
                    let new = self.taken("\n", chosen);
                    if !new.is_empty() {
                        e.insert(self.text, &new, time);
                        e.go(at, false);
                    }
                }
                Key::Char('k') if cocoa && edits && !self.password => {
                    let chosen = e.selection();
                    if chosen.is_empty() {
                        let end = Editor::line(self.text, e.caret).end;
                        // At the end of a line, Control+K removes the line break.
                        let to = if e.caret < end {
                            Some(end)
                        } else if e.caret < self.text.len() {
                            Some(Editor::after(self.text, e.caret, Step::Letter))
                        } else {
                            None
                        };
                        if let Some(to) = to {
                            #[cfg(target_os = "macos")]
                            {
                                let piece = self.text[e.caret..to].to_string();
                                if kill_chain {
                                    killed.push_str(&piece);
                                } else {
                                    killed = piece;
                                }
                                kept = true;
                            }
                            e.go(to, true);
                            e.delete(self.text, true, Step::Letter, time);
                        }
                    } else {
                        #[cfg(target_os = "macos")]
                        {
                            let piece = self.text[chosen.clone()].to_string();
                            if kill_chain {
                                killed.push_str(&piece);
                            } else {
                                killed = piece;
                            }
                            kept = true;
                        }
                        e.delete(self.text, true, Step::Letter, time);
                    }
                }
                Key::Char('k') if cocoa && edits => {
                    let chosen = e.selection();
                    let start = if chosen.is_empty() {
                        Editor::after(self.text, e.caret, Step::Letter)
                    } else {
                        chosen.end
                    };
                    if !chosen.is_empty() || start > e.caret {
                        #[cfg(target_os = "macos")]
                        {
                            let from = if chosen.is_empty() { e.caret } else { chosen.start };
                            let piece = self.text[from..start].to_string();
                            // A password keeps what it removes to itself.
                            if self.password {
                                password_kill = piece;
                            } else if kill_chain {
                                killed.push_str(&piece);
                            } else {
                                killed = piece;
                            }
                            kept = !self.password;
                        }
                    }
                    e.delete(self.text, true, Step::Letter, time);
                }
                Key::Char('y') if cocoa && edits => {
                    #[cfg(target_os = "macos")]
                    {
                        let yank = if self.password { &password_kill } else { &killed };
                        // What is put back still keeps the lines, the length and the letters of the field.
                        let yank = clean(yank, many);
                        let new = self.taken(&yank, e.selection());
                        if !new.is_empty() {
                            e.insert(self.text, &new, time);
                        }
                    }
                }
                Key::Left if to_ends || (cocoa && !m.alt) => {
                    let line = shown_line(ui, self.text, &e.marks, wrap, e.caret);
                    e.go(line.start, m.shift);
                }
                Key::Right if to_ends || (cocoa && !m.alt) => {
                    let line = shown_line(ui, self.text, &e.marks, wrap, e.caret);
                    e.go(line.end, m.shift);
                }
                // A plain arrow collapses a selection. A step of a word still moves from the caret.
                Key::Left if !m.shift && !chosen.is_empty() && !by_words => {
                    e.go(chosen.start, false)
                }
                Key::Right if !m.shift && !chosen.is_empty() && !by_words => {
                    e.go(chosen.end, false)
                }
                Key::Left => e.go(Editor::before(self.text, e.caret, step), m.shift),
                Key::Right => e.go(Editor::after(self.text, e.caret, step), m.shift),
                Key::Home if m.command => e.go(0, m.shift),
                Key::End if m.command => e.go(self.text.len(), m.shift),
                Key::Home => {
                    let line = shown_line(ui, self.text, &e.marks, wrap, e.caret);
                    e.go(line.start, m.shift);
                }
                Key::End => {
                    let line = shown_line(ui, self.text, &e.marks, wrap, e.caret);
                    e.go(line.end, m.shift);
                }
                Key::Up if to_ends || !many => e.go(0, m.shift),
                Key::Down if to_ends || !many => e.go(self.text.len(), m.shift),
                // On macOS, Option with Up or Down goes to the ends of the paragraph.
                Key::Up if cfg!(target_os = "macos") && m.alt && !self.password => {
                    let line = Editor::line(self.text, e.caret);
                    let to = if e.caret > line.start {
                        line.start
                    } else if line.start > 0 {
                        Editor::line(self.text, line.start - 1).start
                    } else {
                        0
                    };
                    e.go(to, m.shift);
                }
                Key::Down if cfg!(target_os = "macos") && m.alt && !self.password => {
                    let line = Editor::line(self.text, e.caret);
                    let to = if e.caret < line.end {
                        line.end
                    } else if line.end < self.text.len() {
                        Editor::line(self.text, line.end + 1).end
                    } else {
                        self.text.len()
                    };
                    e.go(to, m.shift);
                }
                Key::Up | Key::Down => {
                    let style = ui.ctx.theme.body();
                    let layout = lay_out_marked(ui, self.text, &e.marks, &style, wrap);
                    let (row, x) = (layout.line_of(e.caret), layout.caret(e.caret).min.x);
                    let to = match key {
                        Key::Up if row == 0 => 0,
                        Key::Up => layout.index_in_line(row - 1, x),
                        _ if row + 1 == layout.lines.len() => self.text.len(),
                        _ => layout.index_in_line(row + 1, x),
                    };
                    e.go(to, m.shift);
                }
                // A page of a field with several rows is as tall as the field.
                Key::PageUp | Key::PageDown if many => {
                    let style = ui.ctx.theme.body();
                    let layout = lay_out_marked(ui, self.text, &e.marks, &style, wrap);
                    let (row, x) = (layout.line_of(e.caret), layout.caret(e.caret).min.x);
                    let page = self.rows.max(1);
                    let last = layout.lines.len().saturating_sub(1);
                    let to = match key {
                        Key::PageUp if row == 0 => 0,
                        Key::PageUp => layout.index_in_line(row.saturating_sub(page), x),
                        _ if row == last => self.text.len(),
                        _ => layout.index_in_line((row + page).min(last), x),
                    };
                    e.go(to, m.shift);
                }
                Key::Backspace if edits && to_ends => {
                    if e.selection().is_empty() {
                        let start = shown_line(ui, self.text, &e.marks, wrap, e.caret).start;
                        if e.caret > start {
                            #[cfg(target_os = "macos")]
                            {
                                let piece = self.text[start..e.caret].to_string();
                                if kill_chain {
                                    killed.push_str(&piece);
                                } else {
                                    killed = piece;
                                }
                                kept = true;
                            }
                            e.go(start, true);
                            e.delete(self.text, false, Step::Letter, time);
                        }
                    } else {
                        #[cfg(target_os = "macos")]
                        {
                            let piece = self.text[e.selection()].to_string();
                            if kill_chain {
                                killed.push_str(&piece);
                            } else {
                                killed = piece;
                            }
                            kept = true;
                        }
                        e.delete(self.text, false, Step::Letter, time);
                    }
                }
                Key::Delete if edits && to_ends => {
                    if e.selection().is_empty() {
                        let end = shown_line(ui, self.text, &e.marks, wrap, e.caret).end;
                        // At the end of a line, Command+Delete removes the line break.
                        let to = if e.caret < end {
                            Some(end)
                        } else if self.text[e.caret..].starts_with('\n') {
                            Some(Editor::after(self.text, e.caret, Step::Letter))
                        } else {
                            None
                        };
                        if let Some(to) = to {
                            #[cfg(target_os = "macos")]
                            {
                                let piece = self.text[e.caret..to].to_string();
                                if kill_chain {
                                    killed.push_str(&piece);
                                } else {
                                    killed = piece;
                                }
                                kept = true;
                            }
                            e.go(to, true);
                            e.delete(self.text, true, Step::Letter, time);
                        }
                    } else {
                        #[cfg(target_os = "macos")]
                        {
                            let piece = self.text[e.selection()].to_string();
                            if kill_chain {
                                killed.push_str(&piece);
                            } else {
                                killed = piece;
                            }
                            kept = true;
                        }
                        e.delete(self.text, true, Step::Letter, time);
                    }
                }
                // Control+Backspace takes the letter before the caret apart, as on macOS.
                Key::Backspace if cocoa && edits && !m.alt && !self.password => {
                    e.decompose_backward(self.text, time);
                }
                Key::Backspace if edits => {
                    // A password keeps what Command+Backspace removes, as Control+K does.
                    #[cfg(target_os = "macos")]
                    if self.password && m.command {
                        let chosen = e.selection();
                        if chosen.is_empty() {
                            let from = Editor::before(self.text, e.caret, Step::Letter);
                            if from < e.caret {
                                password_kill = self.text[from..e.caret].to_string();
                            }
                        } else {
                            password_kill = self.text[chosen].to_string();
                        }
                    }
                    e.delete(self.text, false, step, time);
                }
                Key::Delete if edits => {
                    #[cfg(target_os = "macos")]
                    if self.password && m.command {
                        let chosen = e.selection();
                        if chosen.is_empty() {
                            let to = Editor::after(self.text, e.caret, Step::Letter);
                            if to > e.caret {
                                password_kill = self.text[e.caret..to].to_string();
                            }
                        } else {
                            password_kill = self.text[chosen].to_string();
                        }
                    }
                    e.delete(self.text, true, step, time);
                }
                Key::Enter if many && edits => {
                    let new = self.taken("\n", chosen);
                    if !new.is_empty() {
                        s.editor.insert(self.text, &new, time);
                    }
                }
                Key::Enter => {
                    if let Some(id) = ui.ctx.focus() {
                        let frame = ui.ctx.frame();
                        ui.ctx.set(submitted_key(id), frame);
                    }
                    ui.ctx.set_focus(None);
                }
                Key::Escape => ui.ctx.set_focus(None),
                Key::Char(c) if m.command => match c {
                    'a' => (e.anchor, e.caret) = (0, self.text.len()),
                    'z' if edits => _ = e.travel(self.text, m.shift),
                    'y' if edits && !cfg!(target_os = "macos") => _ = e.travel(self.text, true),
                    'c' | 'x' if !self.password && !chosen.is_empty() => {
                        let copy = &self.text[chosen.clone()];
                        ui.ctx.copy_text(copy);
                        s.copied = (copy.into(), e.marks_in(&chosen));
                        if c == 'x' && edits {
                            e.insert(self.text, "", time);
                        }
                    }
                    'b' if edits && self.marks.is_some() => e.toggle_mark(self.text, Mark::BOLD),
                    'i' if edits && self.marks.is_some() => e.toggle_mark(self.text, Mark::ITALIC),
                    'u' if edits && self.marks.is_some() => {
                        e.toggle_mark(self.text, Mark::UNDERLINE)
                    }
                    // Not for a text field, maybe a shortcut of the program.
                    _ => ui.ctx.input.apply(&Event::Key(key), time),
                },
                Key::Char(_) | Key::Space => {}
                _ => ui.ctx.input.apply(&Event::Key(key), time),
            }
            #[cfg(target_os = "macos")]
            {
                kill_chain = kept;
            }
        }
        #[cfg(target_os = "macos")]
        {
            ui.ctx.set(kill_ring(), (killed, kill_chain));
            s.password_kill = password_kill;
        }
        any
    }

    /// The button that clears the text. It lies on top of the field.
    fn clear_button(&mut self, ui: &mut Ui, s: &mut State, field: &mut Response) -> Option<Rect> {
        if !self.search || self.read_only || self.text.is_empty() {
            return None;
        }
        let id = field.id.with("clear");
        let center = vec2(field.rect.max.x - 19.0, field.rect.center().y);
        let place = Rect::from_center_size(center, Vec2::splat(20.0));
        let r = ui.interact(id, place, Sense::Click);
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Arrow);
        }
        let name = ui.ctx.theme.words.clear_text;
        ui.describe(|| AccessNode::new(id, Role::Button, place, name));
        if r.clicked {
            self.replace_all(s, "", ui.ctx.time());
            s.active = ui.ctx.time();
            ui.ctx.set_focus(Some(field.id));
            field.focused = true;
        }
        Some(place)
    }

    fn replace_all(&mut self, s: &mut State, new: &str, time: f64) {
        let all = 0..self.text.len();
        s.editor.type_plain();
        s.editor.replace(self.text, all, new, time);
    }

    /// Replaces the whole text of the field with an id, as if it was typed.
    pub(crate) fn rewrite(mut self, ui: &mut Ui, id: Id, new: &str) {
        let mut s: State = ui.ctx.take(id).unwrap_or_default();
        self.replace_all(&mut s, new, ui.ctx.time());
        s.active = ui.ctx.time();
        ui.ctx.set(id, s);
    }

    /// Takes what was typed and pasted. Keys belong to the input method while it composes.
    fn take_input(
        &mut self,
        ui: &mut Ui,
        s: &mut State,
        wrap: Option<f32>,
        view: f32,
        composing: bool,
    ) {
        let (time, many) = (ui.ctx.time(), self.rows > 1);
        if !composing && self.keys(ui, s, wrap, view) {
            s.active = time;
        }
        let pasted = take_pasted(ui, many).unwrap_or_default();
        let typed = std::mem::take(&mut ui.ctx.input.text);
        // The clipboard may have something else by now, and typing the same is no paste.
        let own = self.marks.is_some() && typed.is_empty() && !pasted.is_empty();
        let typed = typed.chars().filter(|c| !c.is_control() || (many && *c == '\n'));
        let typed: String = typed.chain(pasted.chars()).collect();
        let typed = self.taken(&typed, s.editor.selection());
        if !typed.is_empty() && !self.read_only {
            if own && typed == s.copied.0 {
                let at = s.editor.selection().start;
                s.editor.type_plain();
                s.editor.insert(self.text, &typed, time);
                s.editor.restyle(self.text, at, &s.copied.1);
            } else {
                s.editor.insert(self.text, &typed, time);
            }
            s.held_scroll = false;
            s.active = time;
            #[cfg(target_os = "macos")]
            {
                let (killed, _) = ui.ctx.get::<(String, bool)>(kill_ring());
                ui.ctx.set(kill_ring(), (killed, false));
            }
        }
    }

    /// Puts the caret where the pointer is, or selects up to there.
    fn point(&self, ui: &mut Ui, s: &mut State, r: &Response, form: &Form) {
        let time = ui.ctx.time();
        let layout = lay_out_marked(ui, &self.shown(), &s.editor.marks, &form.style, form.wrap);
        let pointer = r.pointer.unwrap_or(form.inner.min);
        let at = self.to_text(layout.index_at(pointer - form.inner.min + s.scroll));
        s.held_scroll = false;
        if r.triple_clicked && !self.password {
            s.editor.caret = at;
            s.editor.select_line(self.text);
            s.word_drag = None;
            s.line_drag = Some(s.editor.selection());
            s.active = time;
        } else if r.double_clicked && !self.password {
            s.editor.caret = at;
            s.editor.select_word(self.text);
            s.line_drag = None;
            s.word_drag = Some(s.editor.selection());
            s.active = time;
        } else if r.pressed {
            s.editor.go(at, ui.ctx.input.modifiers.shift);
            s.word_drag = None;
            s.line_drag = None;
            s.active = time;
        } else if s.tapped && !left_its_place(&ui.ctx.input, pointer) {
            // Still a double click.
        } else if r.delta != Vec2::ZERO || !form.inner.contains(pointer) {
            // Going on past the edge keeps scrolling.
            if let Some(from) = s.line_drag.clone() {
                s.editor.extend_lines(self.text, from, at);
            } else if let Some(from) = s.word_drag.clone() {
                s.editor.extend_words(self.text, from, at);
            } else {
                s.editor.go(at, true);
            }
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

    /// The buttons above the text, each with its place.
    fn tools(area: Rect) -> impl Iterator<Item = (Rect, &'static Tool)> {
        let size = vec2(30.0, 26.0);
        let place = move |i: usize| {
            let left = area.min.x + 9.0 + i as f32 * (size.x + 3.0);
            Rect::from_min_size(vec2(left, area.min.y + 0.5 * (TOOLS - size.y)), size)
        };
        // A narrow field has room for the first ones only.
        let fits = move |r: &Rect| r.max.x <= area.max.x - 9.0;
        ALL_TOOLS
            .iter()
            .enumerate()
            .map(move |(i, t)| (place(i), t))
            .take_while(move |t| fits(&t.0))
    }

    /// Lets the user press the buttons above the text. Returns the one the pointer is on.
    fn use_tools(&self, ui: &mut Ui, s: &mut State, field: &mut Response) -> Option<&'static str> {
        let mut hovered = None;
        for (place, tool) in Self::tools(field.rect) {
            let id = field.id.with(tool.sign);
            let r = ui.interact(id, place, Sense::Click);
            ui.focusable(&r);
            if r.hovered {
                hovered = Some(tool.sign);
                ui.ctx.set_cursor(Cursor::Arrow);
            }
            let on = s.editor.has_mark(self.text, tool.mark);
            let name = (tool.name)(ui.ctx.theme.words);
            ui.describe(|| AccessNode::new(id, Role::Button, place, name).selected(on));
            if r.clicked {
                s.editor.toggle_mark(self.text, tool.mark);
                s.active = ui.ctx.time();
            }
            // The user goes on writing.
            if r.pressed || r.clicked {
                ui.ctx.set_focus(Some(field.id));
                field.focused = true;
            }
        }
        hovered
    }

    fn draw_tools(
        &self,
        ui: &mut Ui,
        e: &Editor,
        field: &Response,
        hovered: Option<&str>,
        surface: Surface,
    ) {
        let (id, area) = (field.id, field.rect);
        for (place, tool) in Self::tools(area) {
            let on = e.has_mark(self.text, tool.mark);
            if on || hovered == Some(tool.sign) {
                let fill = if on { surface.strong_fill() } else { surface.fill() };
                let corners = ui.ctx.theme.corners(Corners::Round(8.0), place.size());
                ui.painter().fill(place, corners, fill);
            }
            let style = ui.ctx.theme.body();
            let all = [Span::new(0..tool.sign.len(), tool.mark)];
            let sign = ui.layout_marked(tool.sign, &all, &style, None);
            let ink = if on { surface.text() } else { surface.secondary() };
            ui.painter().text_centered(place, &sign, ink, 1.0);
            let corners = ui.ctx.theme.corners(Corners::Round(8.0), place.size());
            ui.focus_ring(id.with(tool.sign), place, corners);
        }
        let line = rect(area.min.x + 1.0, area.min.y + TOOLS, area.width() - 2.0, 1.0);
        ui.painter().fill(line, Corners::Sharp, surface.separator());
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
    /// Takes everything that changes the text or the selection: keys, a screen reader, and the
    /// pointer, or a finger that just `tapped`. Returns what an input method composes.
    fn take_all(
        &mut self,
        ui: &mut Ui,
        s: &mut State,
        r: &Response,
        form: &Form,
        tapped: bool,
    ) -> String {
        let writes = r.focused && !self.password && !self.read_only;
        let composition = if writes { ui.ctx.input.composition.clone() } else { String::new() };
        let composing = !composition.is_empty();
        if r.focused {
            self.take_input(ui, s, form.wrap, form.inner.height(), composing);
        }
        let wanted = |q: &AccessRequest| matches!(q, AccessRequest::SetText(_));
        if let Some(AccessRequest::SetText(new)) = asked(ui, r.id, wanted)
            && !self.read_only
        {
            let new = self.taken(&clean(&new, self.rows > 1), 0..self.text.len());
            self.replace_all(s, &new, ui.ctx.time());
        }
        if composing {
            return composition;
        }
        if tapped {
            let press = with(*r, |r| {
                r.pressed = true;
                r.double_clicked = s.tapped && !s.triple;
                r.triple_clicked = s.triple;
            });
            self.point(ui, s, &press, form);
        } else if r.held && !ui.ctx.has_finger() {
            self.point(ui, s, r, form);
        }
        composition
    }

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
        // Keep the kill ring while a field is on the page.
        #[cfg(target_os = "macos")]
        {
            let ring = ui.ctx.get::<(String, bool)>(kill_ring());
            ui.ctx.set(kill_ring(), ring);
        }

        // A finger that lands may be about to scroll, so it counts when it is lifted.
        let finger = ui.ctx.has_finger();
        let tapped = finger && r.released && r.clicked;
        if r.pressed {
            s.tapped = r.double_clicked || r.triple_clicked;
            s.triple = r.triple_clicked;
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

/// Takes what was pasted, as text of one or `many` lines.
pub(crate) fn take_pasted(ui: &mut Ui, many: bool) -> Option<String> {
    Some(clean(&ui.ctx.input.paste.take()?, many))
}

/// Text from another program without what a field cannot show, in one or `many` lines.
fn clean(text: &str, many: bool) -> String {
    // Lines end in one of three ways, and the one of old Macs is a return alone.
    let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
    if !many {
        // Tabs and ends of lines part words, so they must not just go.
        let parts = text.split(['\t', '\n']).filter(|p| !p.is_empty());
        text = parts.collect::<Vec<_>>().join(" ");
    }
    text.retain(|c| !c.is_control() || matches!(c, '\t' | '\n'));
    text
}

/// Where a field notes the frame in which Enter was pressed.
pub(crate) fn submitted_key(id: alovira_core::Id) -> alovira_core::Id {
    id.with("submitted")
}
