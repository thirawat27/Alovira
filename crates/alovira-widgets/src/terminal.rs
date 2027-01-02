//! A terminal for the output of other programs.

mod read;
mod screen;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Cursor, Id, Rect, Sense, TextStyle, Ui, Vec2, Weight, rect, vec2,
};

use self::read::Reader;
use self::screen::{Cell, Ink, Look, Screen};
use crate::scroll::Scroll;
use crate::util::{Text, fade, medium};

/// What a [`TerminalView`] shows. It understands what programs write to a terminal: colors, moves of the caret, a
/// screen of their own, and so on.
///
/// It starts no program by itself. What one writes goes to [`Terminal::write`], and what the user types comes from
/// [`TerminalView::show`]. A program only behaves as in other terminals if the system gives it one, for which there
/// are crates such as `portable-pty`.
#[derive(Clone, Debug)]
pub struct Terminal {
    screen: Screen,
    reader: Reader,
    /// Where the selection begins and ends: a line and a column.
    chosen: Option<[(usize, usize); 2]>,
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}

impl Terminal {
    /// An empty one with 80 columns and 24 rows. A view gives it the size that fits.
    pub fn new() -> Self {
        Self { screen: Screen::new(80, 24), reader: Reader::default(), chosen: None }
    }

    /// Most lines to keep that left at the top. 5000 are usual.
    pub fn history(mut self, lines: usize) -> Self {
        self.screen.most_past = lines;
        self
    }

    /// Takes what a program wrote. A letter may be cut in two between two calls.
    pub fn write(&mut self, bytes: impl AsRef<[u8]>) {
        let was_alone = self.screen.is_alone();
        self.reader.read(&mut self.screen, bytes.as_ref());
        // The selection was on the other screen, and other text has its place now.
        if self.screen.is_alone() != was_alone {
            self.chosen = None;
        }
    }

    /// Columns and rows. The program has to be told when they change.
    pub fn size(&self) -> (usize, usize) {
        (self.screen.columns, self.screen.rows)
    }

    /// The title that the program gave itself.
    pub fn title(&self) -> &str {
        &self.reader.title
    }

    /// All text in it, with that above the screen.
    pub fn text(&self) -> String {
        let last = self.screen.count();
        self.between((0, 0), (last, 0)).trim_end().to_owned()
    }

    /// The text between two places, each a line of those that can be seen and a column.
    fn between(&self, from: (usize, usize), to: (usize, usize)) -> String {
        let mut text = String::new();
        for i in from.0..=to.0 {
            let Some(line) = self.screen.line(i) else { break };
            let a = if i == from.0 { from.1.min(line.len()) } else { 0 };
            let b = if i == to.0 { to.1.min(line.len()) } else { line.len() };
            let mut part = String::new();
            line[a.min(b)..b].iter().for_each(|c| c.write(&mut part));
            text.push_str(if i == to.0 { &part } else { part.trim_end() });
            if i != to.0 {
                text.push('\n');
            }
        }
        text
    }

    /// The selection in lines that can be seen, the first place first.
    fn selection(&self) -> Option<[(usize, usize); 2]> {
        let gone = self.screen.gone;
        let [a, b] = self.chosen?;
        let at = |p: (usize, usize)| Some((p.0.checked_sub(gone)?, p.1));
        let (a, b) = (at(a)?, at(b)?);
        (a != b).then_some([a.min(b), a.max(b)])
    }

    /// What a key writes.
    fn key(&self, key: Key, ctrl: bool, alt: bool) -> Vec<u8> {
        let mode = if self.reader.other_arrows { "\x1BO" } else { "\x1B[" };
        let arrow = |letter: char| match (ctrl, alt) {
            (true, _) => format!("\x1B[1;5{letter}").into_bytes(),
            (_, true) => format!("\x1B[1;3{letter}").into_bytes(),
            _ => format!("{mode}{letter}").into_bytes(),
        };
        match key {
            Key::Enter => b"\r".to_vec(),
            Key::Escape => b"\x1B".to_vec(),
            Key::Tab => b"\t".to_vec(),
            Key::Backspace => b"\x7F".to_vec(),
            Key::Delete => b"\x1B[3~".to_vec(),
            Key::Up => arrow('A'),
            Key::Down => arrow('B'),
            Key::Right => arrow('C'),
            Key::Left => arrow('D'),
            Key::Home => arrow('H'),
            Key::End => arrow('F'),
            Key::PageUp => b"\x1B[5~".to_vec(),
            Key::PageDown => b"\x1B[6~".to_vec(),
            Key::Insert => b"\x1B[2~".to_vec(),
            Key::F(n @ 1..=4) => vec![0x1B, b'O', b"PQRS"[usize::from(n) - 1]],
            Key::F(n @ 5..=12) => {
                let number = [15, 17, 18, 19, 20, 21, 23, 24][usize::from(n) - 5];
                format!("\x1B[{number}~").into_bytes()
            }
            Key::Space if ctrl => vec![0],
            Key::Char(c) if ctrl && c.is_ascii_lowercase() => vec![c as u8 & 0x1F],
            Key::Char(c) if ctrl && matches!(c, '[' | '\\' | ']') => vec![c as u8 & 0x1F],
            // Letters come as text.
            _ => Vec::new(),
        }
    }
}

/// A [`Terminal`] in which the user can type, select and scroll.
///
/// While it has the focus, it takes all keys but Shift+Tab, which leaves it. Ctrl+C copies a selection, and
/// otherwise goes to the program.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Terminal, TerminalView};
///
/// fn shell(ui: &mut Ui, terminal: &mut Terminal, output: &[u8], input: &mut Vec<u8>) {
///     terminal.write(output);
///     let typed = TerminalView::new("Shell", terminal).height(320.0).show(ui);
///     // To the program.
///     input.extend(typed);
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct TerminalView<'a> {
    name: Text<'a>,
    terminal: &'a mut Terminal,
    height: f32,
    letters: f32,
    read_only: bool,
}

/// The sixteen colors with names, the bright ones behind the others.
const DARK: [u32; 16] = [
    0x3B4048, 0xE5626A, 0x7CC27A, 0xD9A84E, 0x5EA2EF, 0xC07FDC, 0x4DB8C4, 0xC8CCD4, 0x6B7280,
    0xFF8088, 0x9BE098, 0xF2C66D, 0x85BDFF, 0xDBA2F2, 0x74D7E2, 0xFFFFFF,
];
const LIGHT: [u32; 16] = [
    0x24292F, 0xC4323C, 0x237A34, 0x8A5A00, 0x1D62C4, 0x8A3BAE, 0x0F7280, 0x6A7180, 0x57606A,
    0xA81E2A, 0x1A6428, 0x6F4700, 0x144C9E, 0x6E2A8E, 0x0A5964, 0x8C939E,
];

fn solid(r: u8, g: u8, b: u8) -> Color {
    Color::hex(u32::from_be_bytes([0, r, g, b]))
}

fn color_of(ink: Ink, usual: Color, dark: bool) -> Color {
    match ink {
        Ink::Usual => usual,
        Ink::Rgb(r, g, b) => solid(r, g, b),
        Ink::Number(n @ 0..=15) => Color::hex(if dark { DARK } else { LIGHT }[usize::from(n)]),
        Ink::Number(n @ 16..=231) => {
            let part = |n: u8| if n == 0 { 0 } else { 55 + 40 * n };
            let n = n - 16;
            solid(part(n / 36), part(n / 6 % 6), part(n % 6))
        }
        Ink::Number(n) => {
            let grey = 8 + 10 * (n - 232);
            solid(grey, grey, grey)
        }
    }
}

/// Sizes of what is shown.
#[derive(Clone, Copy)]
struct Form {
    /// Of the place for a letter.
    cell: Vec2,
    dark: bool,
    ink: Color,
    page: Color,
}

impl<'a> TerminalView<'a> {
    const PADDING: f32 = 10.0;

    /// The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, terminal: &'a mut Terminal) -> Self {
        Self { name: name.into(), terminal, height: 300.0, letters: 13.0, read_only: false }
    }

    /// Height in points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Size of the letters in points.
    pub fn letters(mut self, size: f32) -> Self {
        self.letters = size.clamp(6.0, 60.0);
        self
    }

    /// Only for reading, such as the output of a build. The user can still select and copy.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Shows it. Returns what the program has to read: what was typed and pasted, and answers to what it asked the
    /// terminal.
    pub fn show(mut self, ui: &mut Ui) -> Vec<u8> {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui));
        }
        let id = ui.name(("terminal", &*self.name));
        let all = ui.allocate(vec2(ui.available_width(), self.height));
        let corners = ui.ctx.theme.corners(12.0, all.size());
        let s = ui.surface;
        let style = medium(self.letters).monospace();
        let ten = ui.layout_text("0000000000", &style, None);
        let cell = vec2(ten.size.x / 10.0, ten.size.y.round().max(1.0));
        let page = ui.ctx.theme.page_color();
        let form = Form { cell, dark: s.darkness > 0.5, ink: s.text(), page };
        ui.painter().fill(all, corners, s.fill());
        let inside = all.shrink(Self::PADDING);
        // The bar needs some room beside the text.
        let columns = ((inside.width() - 8.0) / cell.x).floor().max(1.0) as usize;
        let rows = (inside.height() / cell.y).floor().max(1.0) as usize;
        self.terminal.screen.resize(columns, rows);

        let r = ui.interact(id, all, Sense::Drag);
        ui.focusable(&r);
        if r.pressed {
            ui.ctx.set_focus(Some(id));
        }
        if r.hovered {
            ui.ctx.set_cursor(Cursor::Text);
        }
        let mut out = std::mem::take(&mut self.terminal.reader.answer);
        let scroll = Scroll::vertical().id("terminal").height(rows as f32 * cell.y).stick_to_end();
        if r.focused {
            let typed = self.take_input(ui, id);
            if !typed.is_empty() {
                self.terminal.chosen = None;
                ui.at(id, inside, |ui| scroll.scroll_to_end(ui));
                out.extend(typed);
            }
        }
        let focus = fade(ui.ctx, id.with("focus"), r.focused);
        let view = rect(inside.min.x, inside.min.y, inside.width(), rows as f32 * cell.y);
        let count = self.terminal.screen.count();
        ui.at(id, view, |ui| {
            ui.spacing = 0.0;
            scroll.show_rows(ui, cell.y, count, |ui, seen| {
                let first = seen.start;
                let mut top = None;
                for i in seen {
                    let place = ui.allocate(vec2(ui.available_width(), cell.y));
                    top.get_or_insert(place.min);
                    self.draw_line(ui, i, place, &style, form);
                    self.draw_caret(ui, i, place.min, &style, form, (focus, r.focused));
                }
                let Some(top) = top else { return };
                if let Some(p) = r.pointer.filter(|_| r.pressed || r.held) {
                    let line = ((p.y - top.y) / cell.y).floor() as isize;
                    let line = first.saturating_add_signed(line).min(count.saturating_sub(1));
                    let column = ((p.x - top.x) / cell.x).round().clamp(0.0, columns as f32);
                    let at = (line + self.terminal.screen.gone, column as usize);
                    let start = self.terminal.chosen.filter(|_| !r.pressed).map_or(at, |c| c[0]);
                    self.terminal.chosen = Some([start, at]);
                }
            });
        });
        ui.focus_ring(id, all, corners);
        ui.describe(|| {
            let screen = &self.terminal.screen;
            let seen = self.terminal.between((screen.above(), 0), (screen.count(), 0));
            AccessNode::new(id, Role::Group, all, &*self.name).value(seen.trim_end())
        });
        out
    }

    fn take_input(&mut self, ui: &mut Ui, id: Id) -> Vec<u8> {
        ui.ctx.keep_tab(id);
        let mut out = Vec::new();
        let m = ui.ctx.input.modifiers;
        let composing = !ui.ctx.input.composition.is_empty();
        let keys = if composing { Vec::new() } else { ui.ctx.input.take_keys() };
        for key in keys {
            let chosen = self.terminal.selection();
            match key {
                Key::Tab if m.shift => ui.ctx.move_focus(-1),
                Key::Char('c') if m.command && (chosen.is_some() || m.shift) => {
                    if let Some([a, b]) = chosen {
                        ui.ctx.copy_text(self.terminal.between(a, b));
                        self.terminal.chosen = None;
                        ui.ctx.request_repaint();
                    }
                }
                // Its text comes from the clipboard.
                Key::Char('v') if m.command => {}
                // Command on macOS is for the program with the window.
                Key::Char(_) if m.command && !m.ctrl => {
                    ui.ctx.input.put_back(key);
                }
                _ if self.read_only => {}
                // Both together write letters on some keyboards.
                Key::Char(_) if m.alt && !ui.ctx.input.text.is_empty() => {}
                _ => out.extend(self.terminal.key(key, m.ctrl, m.alt)),
            }
        }
        let typed = std::mem::take(&mut ui.ctx.input.text);
        let pasted = ui.ctx.input.paste.take();
        if self.read_only {
            return out;
        }
        out.extend(typed.bytes());
        if let Some(text) = pasted {
            // Text from a web page may hold what ends a paste or a line, and the rest would count as typed.
            let text = text.replace("\r\n", "\r").replace('\n', "\r");
            let text = text.replace(|c: char| c.is_control() && !matches!(c, '\r' | '\t'), "");
            let marks = self.terminal.reader.marks_paste;
            let [from, to]: [&[u8]; 2] =
                if marks { [b"\x1B[200~", b"\x1B[201~"] } else { [b""; 2] };
            out.extend(from);
            out.extend(text.bytes());
            out.extend(to);
        }
        out
    }

    fn draw_line(&self, ui: &mut Ui, i: usize, place: Rect, style: &TextStyle, form: Form) {
        let Some(line) = self.terminal.screen.line(i) else { return };
        let x = |column: usize| place.min.x + column as f32 * form.cell.x;
        let band = |from: usize, to: usize| {
            rect(x(from), place.min.y, (to - from) as f32 * form.cell.x, form.cell.y)
        };
        // Letters that look alike go together, and all but the plainest have their own place, as another font may
        // have other widths.
        let plain = |c: &Cell| c.letter.is_ascii() && c.letter != '\0' && c.marks[0] == '\0';
        let mut from = 0;
        while from < line.len() {
            let first = line[from];
            let mut to = from + 1;
            if plain(&first) {
                while line.get(to).is_some_and(|c| plain(c) && c.look == first.look) {
                    to += 1;
                }
            } else {
                while line.get(to).is_some_and(|c| c.letter == '\0') {
                    to += 1;
                }
            }
            draw_run(ui, &line[from..to], band(from, to), style, form);
            from = to;
        }
        if let Some([a, b]) = self.terminal.selection().filter(|[a, b]| a.0 <= i && i <= b.0) {
            let from = if i == a.0 { a.1 } else { 0 };
            let to = if i == b.0 { b.1 } else { line.len() };
            if from < to {
                let accent = ui.ctx.theme.accent.alpha(0.3);
                ui.painter().fill(band(from, to), Corners::Round(2.0), accent);
            }
        }
    }

    fn draw_caret(
        &self,
        ui: &mut Ui,
        i: usize,
        start: Vec2,
        style: &TextStyle,
        form: Form,
        (focus, focused): (f32, bool),
    ) {
        let screen = &self.terminal.screen;
        let (column, row) = screen.at;
        if self.read_only || !screen.shows_caret || i != screen.above() + row {
            return;
        }
        let Some(cell) = screen.line(i).and_then(|l| l.get(column)) else { return };
        let at = start + vec2(column as f32 * form.cell.x, 0.0);
        let place = Rect::from_min_size(at, form.cell);
        let accent = ui.ctx.theme.accent;
        let mut text = String::new();
        cell.write(&mut text);
        let composed = if focused { ui.ctx.input.composition.clone() } else { String::new() };
        let text = if composed.is_empty() { text } else { composed };
        let layout = ui.layout_text(&text, style, None);
        let wide = if text.trim().is_empty() { 0.0 } else { layout.size.x };
        let block = rect(at.x, at.y, wide.max(form.cell.x), form.cell.y);
        let mut painter = ui.painter();
        painter.stroke(place, Corners::Round(2.0), 1.0, accent.fade(1.0 - focus));
        painter.fill(block, Corners::Round(2.0), accent.fade(focus));
        painter.text(at, &layout, accent.contrasting().fade(focus));
        if focused {
            ui.ctx.set_text_caret(rect(at.x, at.y, 1.0, form.cell.y));
        }
    }
}

fn draw_run(ui: &mut Ui, run: &[Cell], place: Rect, style: &TextStyle, form: Form) {
    let Look { ink, behind, inverse, hidden, .. } = run[0].look;
    let mut front = color_of(ink, form.ink, form.dark);
    let mut back = (behind != Ink::Usual).then(|| color_of(behind, form.page, form.dark));
    if inverse {
        let page = back.unwrap_or(form.page);
        back = Some(front);
        front = page.alpha(1.0);
    }
    if let Some(back) = back {
        ui.painter().fill(place, Corners::Sharp, back);
    }
    if hidden || run.iter().all(|c| c.letter == ' ' && !c.look.underline && !c.look.strike) {
        return;
    }
    let mut text = String::with_capacity(run.len());
    run.iter().for_each(|c| c.write(&mut text));
    let look = run[0].look;
    let style = if look.bold { style.weight(Weight::Bold) } else { *style };
    let style = if look.italic { style.italic() } else { style };
    if look.faint {
        front = front.fade(0.6);
    }
    let layout = ui.layout_text(&text, &style, None);
    let mut painter = ui.painter();
    // A letter of another font may be higher, and still stands in the middle of its line.
    let y = place.center().y - 0.5 * layout.size.y;
    painter.text(vec2(place.min.x, y), &layout, front);
    for (on, down) in [(look.underline, 0.92), (look.strike, 0.55)] {
        if on {
            let y = place.min.y + down * place.height();
            painter.fill(rect(place.min.x, y, place.width(), 1.0), Corners::Sharp, front);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(columns: usize, rows: usize, text: &str) -> Terminal {
        let mut t = Terminal::new();
        t.screen.resize(columns, rows);
        t.write(text);
        t
    }

    #[test]
    fn only_a_title_is_taken_for_one() {
        for other in ["P0;1;0q#0!9~", "_0;x", "^2;x", "X0;x"] {
            let t = with(10, 2, &format!("\x1B]2;my\x07\x1B{other}\x1B\\z"));
            assert_eq!((t.title(), t.text().trim_end()), ("my", "z"), "{other}");
        }
    }

    #[test]
    fn lines_break_and_go_into_the_past() {
        let t = with(5, 2, "hello world\r\nx");
        assert_eq!(t.text(), "hello\n worl\nd\nx");
        assert_eq!((t.screen.past.len(), t.screen.at), (2, (1, 1)));
        // A full line only breaks when another letter comes.
        assert_eq!(with(5, 2, "hello\r\nx").text(), "hello\nx");
        assert_eq!(with(5, 2, "\x1B[?7lhello!").text(), "hell!");
        let mut t = Terminal::new().history(3);
        (0..100).for_each(|i| t.write(format!("{i}\r\n")));
        assert_eq!((t.screen.past.len(), t.screen.gone), (3, 74));
    }

    #[test]
    fn commands_move_and_erase() {
        for (text, now) in [
            ("abc\x1B[2DX", "aXc"),
            ("abc\x1B[1;1H\x1B[K", ""),
            ("abc\x1B[1G\x1B[P", "bc"),
            ("abc\x1B[1G\x1B[2@", "  abc"),
            ("abc\x1B[2G\x1B[1K", "  c"),
            ("a\r\nb\x1B[1A\x1B[L", "\na\nb"),
            ("a\r\nb\r\nc\x1B[2;1H\x1B[M", "a\nc"),
            ("a\tb", "a       b"),
            ("ab\x08c", "ac"),
            ("a\x1B[99;99Hb\x1B[2Jc", "\n\n\n         c"),
            ("a\x1B7bc\x1B8d", "adc"),
            ("a\r\nb\x1B[H\x1BMc", "c\na\nb"),
            ("1\r\n2\r\n3\r\n4\x1B[2;3r\x1B[2;1H\x1B[S", "1\n3\n\n4"),
            ("\x1B(Ba\x1B]0;title\x07b\x1BP123\x1B\\c", "abc"),
            ("a\x1B[38;2;1;2;3mb\x1B[>1cc\x1B[?1;2cd", "abcd"),
        ] {
            assert_eq!(with(10, 4, text).text(), now, "{text:?}");
        }
    }

    #[test]
    fn looks_belong_to_letters() {
        let t = with(20, 2, "a\x1B[1;31mb\x1B[38;5;200;48;2;1;2;3mc\x1B[0md\x1B[97;7me");
        let look = |i: usize| t.screen.lines[0][i].look;
        assert_eq!(look(0), Look::default());
        assert_eq!((look(1).bold, look(1).ink), (true, Ink::Number(1)));
        assert_eq!((look(2).ink, look(2).behind), (Ink::Number(200), Ink::Rgb(1, 2, 3)));
        assert_eq!(look(3), Look::default());
        assert_eq!((look(4).ink, look(4).inverse), (Ink::Number(15), true));
    }

    #[test]
    fn letters_of_all_kinds_have_their_places() {
        let mut t = with(6, 2, "");
        // A letter in three parts, over three calls.
        for b in "語e\u{301}é".bytes() {
            t.write([b]);
        }
        assert_eq!(t.text(), "語e\u{301}é");
        assert_eq!(t.screen.at, (4, 0));
        for wide in "⌚⏩⚡⛔✅✨❌❓➕⬛⭐⭕🆗🟢".chars() {
            assert_eq!(screen::width(wide), 2, "{wide}");
        }
        for usual in "✓✔✗→•│█☀❤".chars() {
            assert_eq!(screen::width(usual), 1, "{usual}");
        }
        t.write("漢字");
        assert_eq!(t.text(), "語e\u{301}é漢\n字");
        // Half of a wide letter does not stay.
        t.write("\x1B[1;2Hx");
        assert!(t.text().starts_with(" xe"), "{:?}", t.text());
        t.write(b"\x1B[2;1H\x1B[K\xFFa\xE8\xAA");
        assert!(t.text().ends_with("\u{FFFD}a"));
    }

    #[test]
    fn no_half_of_a_wide_letter_stays_when_places_come_or_go() {
        for (text, now) in [
            // One half is deleted, and a letter comes where the other one was.
            ("a漢b\x1B[1;2H\x1B[PX", "aXb"),
            ("漢bc\x1B[1;2H\x1B[PX", " Xc"),
            ("a漢b\x1B[1;1H\x1B[2P", " b"),
            // Places come between the halves, or push one of them out.
            ("漢b\x1B[1;2H\x1B[@X", " X b"),
            ("abcd漢\x1B[1;1H\x1B[@", " abcd"),
        ] {
            let t = with(6, 1, text);
            assert_eq!(t.text(), now, "{text:?}");
            assert_whole(&t);
        }
        let mut t = with(6, 1, "abcd漢");
        t.screen.resize(5, 1);
        assert_eq!(t.text(), "abcd");
    }

    /// Every wide letter has both of its places.
    fn assert_whole(t: &Terminal) {
        for line in &t.screen.lines {
            for (i, cell) in line.iter().enumerate() {
                let behind = line.get(i + 1).is_some_and(|c| c.letter == '\0');
                let wide = cell.letter != '\0' && screen::width(cell.letter) == 2;
                assert_eq!(wide && line.len() > 1, behind, "{line:?}");
            }
        }
    }

    #[test]
    fn a_program_may_have_its_own_screen() {
        let mut t = with(10, 3, "one\r\ntwo\r\nthree\r\nfour\x1B[?1049hmenu");
        assert!(t.text().contains("menu") && !t.text().contains("one"));
        t.write("\x1B[?1049l");
        assert_eq!(t.text(), "one\ntwo\nthree\nfour");
        assert_eq!(t.screen.at, (4, 2));
    }

    #[test]
    fn what_was_selected_on_another_screen_is_not_selected_any_more() {
        let mut t = with(10, 3, "one\r\ntwo\r\nthree\r\nfour\x1B[?1049hmenu");
        t.chosen = Some([(1, 0), (1, 4)]);
        t.write("\x1B[1;31mmore");
        assert!(t.selection().is_some(), "it is still there");
        t.write("\x1B[?1049l");
        assert_eq!(t.selection(), None);
    }

    #[test]
    fn it_answers_and_has_a_title() {
        let mut t = with(10, 3, "ab\x1B[6n\x1B[5n\x1B]2;my\x1B\\");
        assert_eq!(std::mem::take(&mut t.reader.answer), b"\x1B[1;3R\x1B[0n");
        assert_eq!(t.title(), "my");
    }

    #[test]
    fn another_size_keeps_the_text() {
        let mut t = with(10, 4, "one\r\ntwo\r\nthree");
        t.screen.resize(20, 2);
        assert_eq!((t.text().as_str(), t.screen.at), ("one\ntwo\nthree", (5, 1)));
        t.screen.resize(3, 9);
        t.write("!");
        assert_eq!(t.size(), (3, 9));
    }

    #[test]
    fn the_usual_screen_keeps_its_newest_lines_behind_another_one() {
        let mut t = with(10, 4, "one\r\ntwo\r\nthree\r\nfour\r\n$ \x1B[?1049hmenu");
        t.screen.resize(10, 2);
        assert!(!t.text().contains("one"), "the other one has no past");
        t.write("\x1B[?1049l");
        assert_eq!((t.text().as_str(), t.screen.at), ("one\ntwo\nthree\nfour\n$", (2, 1)));
    }

    #[test]
    fn a_text_for_the_terminal_without_an_end_does_not_take_the_rest() {
        for text in
            ["\x1B]0;no end\x18b", "\x1BPq1\x1B[0mb", "\x1B]0;no\x1B(Bb", "\x1B]0;a\x1B\x1B[mb"]
        {
            let t = with(10, 2, text);
            assert_eq!((t.text().as_str(), t.title()), ("b", ""), "{text:?}");
        }
    }

    #[test]
    fn a_byte_that_begins_no_letter_shows_once() {
        let mut t = with(10, 2, "");
        t.write(b"a\xFFb\xF5c\xC3\xC3\xA9");
        assert_eq!(t.text(), "a\u{FFFD}b\u{FFFD}c\u{FFFD}é");
    }

    #[test]
    fn numbers_may_say_more_about_the_one_before() {
        let look = |text: &str| with(9, 1, &format!("{text}x")).screen.lines[0][0].look;
        let red = Look { ink: Ink::Rgb(255, 0, 9), ..Look::default() };
        for text in ["\x1B[38:2::255:0:9m", "\x1B[38:2:255:0:9m", "\x1B[38;2;255;0;9m"] {
            assert_eq!(look(text), red, "{text:?}");
        }
        assert_eq!(look("\x1B[4:3m"), Look { underline: true, ..Look::default() });
        let bold = Look { bold: true, ..Look::default() };
        assert_eq!(look("\x1B[1;4m\x1B[4:0m"), bold);
        assert_eq!(look("\x1B[58;2;3;4;7;1m"), bold, "the color of a line has no other meaning");
        assert_eq!(look("\x1B[58:5:4;1m"), bold);
    }

    #[test]
    fn nonsense_never_panics() {
        let mut t = Terminal::new().history(10);
        let mut seed = 7u64;
        for round in 0..3000 {
            let mut bytes = vec![];
            for _ in 0..20 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let b = (seed >> 40) as u8;
                bytes.push(b"\x1B[0123456789;?ABCDHJKLMPSTXr@hlmsu\n\t\x08:"[usize::from(b) % 38]);
                if b.is_multiple_of(5) {
                    bytes.extend("m語".as_bytes());
                }
                if b > 200 {
                    bytes.extend([b"\x1B[", "語".as_bytes(), &[b]].concat());
                }
            }
            t.write(&bytes);
            if round % 50 == 0 {
                t.screen.resize(1 + (seed >> 50) as usize % 40, 1 + (seed >> 45) as usize % 20);
            }
            assert!(t.screen.at.0 < t.screen.columns && t.screen.at.1 < t.screen.rows);
            assert!(t.screen.lines.len() == t.screen.rows);
            assert!(t.screen.lines.iter().all(|l| l.len() == t.screen.columns));
            assert_whole(&t);
        }
    }
}
