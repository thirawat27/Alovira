//! What the bytes mean that a program writes to a terminal.

use super::screen::{Ink, Look, Screen};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Text,
    /// Behind an escape.
    Escape,
    /// Behind an escape that names letters of old, which has one more byte.
    Letters,
    /// Numbers of a command.
    Command,
    /// A text for the terminal, such as its title, and whether an escape was in it.
    Words(bool),
}

#[derive(Clone, Debug, Default)]
pub(super) struct Reader {
    state: State,
    /// The start of a letter whose end did not come yet.
    letter: Vec<u8>,
    /// What stands before the numbers of a command, such as `?`.
    mark: u8,
    numbers: Vec<u16>,
    /// For each of them, whether it only says more about the one before, as behind a `:`.
    belongs: Vec<bool>,
    words: Vec<u8>,
    /// Words that may be a title, and not a picture or something for other programs.
    tells: bool,
    pub title: String,
    /// What the terminal has to answer.
    pub answer: Vec<u8>,
    /// The arrows write other bytes, which programs with their own screen ask for.
    pub other_arrows: bool,
    pub marks_paste: bool,
}

/// Gives letters a color, which is a number or made of red, green and blue. Lines below them (58) have none
/// of their own here.
fn set_color(look: &mut Look, what: u16, kind: u16, parts: &[u16]) {
    let part = |i: usize| parts.get(i).map_or(0, |n| (*n).min(255) as u8);
    let ink = match kind {
        5 => Ink::Number(part(0)),
        2 => Ink::Rgb(part(0), part(1), part(2)),
        _ => return,
    };
    match what {
        38 => look.ink = ink,
        48 => look.behind = ink,
        _ => {}
    }
}

impl Reader {
    pub fn read(&mut self, screen: &mut Screen, bytes: &[u8]) {
        for byte in bytes {
            self.take(screen, *byte);
        }
    }

    fn take(&mut self, screen: &mut Screen, b: u8) {
        const LONGEST: usize = 4096;
        match (self.state, b) {
            (State::Words(_), 0x07) => self.end_words(),
            (State::Words(true), b'\\') => self.end_words(),
            // Without its end, all that comes later would belong to it.
            (State::Words(_), 0x18 | 0x1A) => self.state = State::Text,
            (State::Words(true), _) => {
                self.state = State::Escape;
                self.take(screen, b);
            }
            (State::Words(false), 0x1B) => self.state = State::Words(true),
            (State::Words(false), _) => {
                if self.words.len() < LONGEST {
                    self.words.push(b);
                }
            }
            (_, 0x1B) => {
                self.letter.clear();
                self.state = State::Escape;
            }
            (_, 0x18 | 0x1A) => self.state = State::Text,
            (_, 0x00..=0x1F) => self.control(screen, b),
            (State::Text, _) => self.text(screen, b),
            (State::Escape, _) => self.escape(screen, b),
            (State::Letters, _) => self.state = State::Text,
            (State::Command, b'0'..=b'9') => {
                self.begin_numbers();
                if let Some(n) = self.numbers.last_mut() {
                    *n = n.saturating_mul(10).saturating_add(u16::from(b - b'0'));
                }
            }
            (State::Command, b';' | b':') => {
                self.begin_numbers();
                if self.numbers.len() < 32 {
                    self.numbers.push(0);
                    self.belongs.push(b == b':');
                }
            }
            (State::Command, b'<'..=b'?' | 0x20..=0x2F) => self.mark = b,
            (State::Command, _) => {
                self.state = State::Text;
                self.command(screen, b);
            }
        }
    }

    fn begin_numbers(&mut self) {
        if self.numbers.is_empty() {
            self.numbers.push(0);
            self.belongs.push(false);
        }
    }

    fn end_words(&mut self) {
        self.state = State::Text;
        let words = String::from_utf8_lossy(&self.words);
        let title = words.strip_prefix("0;").or(words.strip_prefix("2;"));
        if let Some(title) = title.filter(|_| self.tells) {
            self.title = title.chars().filter(|c| !c.is_control()).collect();
        }
        self.words.clear();
    }

    fn control(&mut self, s: &mut Screen, b: u8) {
        match b {
            0x08 => s.go(s.at.0.saturating_sub(1), s.at.1),
            b'\t' => s.go((s.at.0 / 8 + 1) * 8, s.at.1),
            b'\n' | 0x0B | 0x0C => s.line_down(),
            b'\r' => s.go(0, s.at.1),
            _ => {}
        }
    }

    fn text(&mut self, s: &mut Screen, b: u8) {
        if b < 0x7F && self.letter.is_empty() {
            s.put(char::from(b));
            return;
        }
        if b == 0x7F {
            return;
        }
        self.letter.push(b);
        match std::str::from_utf8(&self.letter) {
            Ok(text) => {
                // Bytes of 0x80 to 0x9F as letters are commands of old that nobody uses.
                text.chars().filter(|c| !c.is_control()).for_each(|c| s.put(c));
                self.letter.clear();
            }
            Err(e) if e.error_len().is_some() => {
                self.letter.clear();
                s.put(char::REPLACEMENT_CHARACTER);
                // The byte that did not fit may begin the next letter.
                if b < 0x80 {
                    s.put(char::from(b));
                } else if (0xC2..=0xF4).contains(&b) {
                    self.letter.push(b);
                }
            }
            Err(_) => {}
        }
    }

    fn escape(&mut self, s: &mut Screen, b: u8) {
        self.state = State::Text;
        match b {
            b'[' => {
                self.state = State::Command;
                self.numbers.clear();
                self.belongs.clear();
                self.mark = 0;
            }
            b']' | b'P' | b'X' | b'^' | b'_' => {
                self.words.clear();
                self.tells = b == b']';
                self.state = State::Words(false);
            }
            b'(' | b')' | b'*' | b'+' | b'#' | b'%' | b' ' => self.state = State::Letters,
            b'7' => s.save(),
            b'8' => s.restore(),
            b'D' => s.line_down(),
            b'E' => {
                s.go(0, s.at.1);
                s.line_down();
            }
            b'M' => s.line_up(),
            b'c' => {
                s.reset();
                *self = Self { title: std::mem::take(&mut self.title), ..Self::default() };
            }
            _ => {}
        }
    }

    /// A number of a command. Zero and none are the same for most.
    fn number(&self, i: usize, usual: usize) -> usize {
        self.numbers.get(i).filter(|n| **n > 0).map_or(usual, |n| usize::from(*n))
    }

    fn command(&mut self, s: &mut Screen, b: u8) {
        let (n, (column, row)) = (self.number(0, 1), s.at);
        if self.mark == b'?' {
            if matches!(b, b'h' | b'l') {
                for i in 0..self.numbers.len() {
                    self.choose(s, self.numbers[i], b == b'h');
                }
            }
            return;
        }
        if self.mark != 0 {
            return;
        }
        match b {
            b'A' => s.go_rows(-(n as isize)),
            b'B' | b'e' => s.go_rows(n as isize),
            b'C' | b'a' => s.go(column + n, row),
            b'D' => s.go(column.saturating_sub(n), row),
            b'E' => {
                s.go_rows(n as isize);
                s.go(0, s.at.1);
            }
            b'F' => {
                s.go_rows(-(n as isize));
                s.go(0, s.at.1);
            }
            b'G' | b'`' => s.go(n - 1, row),
            b'd' => s.go(column, n - 1),
            b'H' | b'f' => s.go(self.number(1, 1) - 1, n - 1),
            b'J' => match self.number(0, 0) {
                0 => {
                    s.erase(column, s.columns);
                    s.erase_rows(row + 1, s.rows);
                }
                1 => {
                    s.erase_rows(0, row);
                    s.erase(0, column + 1);
                }
                2 => s.erase_rows(0, s.rows),
                3 => {
                    s.gone += s.past.len();
                    s.past.clear();
                }
                _ => {}
            },
            b'K' => match self.number(0, 0) {
                0 => s.erase(column, s.columns),
                1 => s.erase(0, column + 1),
                2 => s.erase(0, s.columns),
                _ => {}
            },
            b'X' => s.erase(column, column + n),
            b'P' => s.delete_letters(n),
            b'@' => s.insert_letters(n),
            b'L' => s.insert_lines(n),
            b'M' => s.delete_lines(n),
            b'S' => s.scroll_up(n),
            b'T' => s.scroll_down(n),
            b'r' => s.set_region(n - 1, self.number(1, s.rows) - 1),
            b's' => s.save(),
            b'u' => s.restore(),
            b'm' => self.look(&mut s.look),
            b'n' if n == 5 => self.answer.extend(b"\x1B[0n"),
            b'n' if n == 6 => {
                self.answer.extend(format!("\x1B[{};{}R", row + 1, column + 1).into_bytes());
            }
            b'c' => self.answer.extend(b"\x1B[?6c"),
            _ => {}
        }
    }

    fn choose(&mut self, s: &mut Screen, what: u16, on: bool) {
        match what {
            1 => self.other_arrows = on,
            7 => s.wraps = on,
            25 => s.shows_caret = on,
            47 | 1047 | 1049 => s.set_alone(on),
            2004 => self.marks_paste = on,
            _ => {}
        }
    }

    fn look(&self, look: &mut Look) {
        if self.numbers.is_empty() {
            *look = Look::default();
        }
        let mut at = 0;
        while at < self.numbers.len() {
            let n = self.numbers[at];
            at += 1;
            let more = self.belongs[at..].iter().take_while(|b| **b).count();
            let (own, rest) = self.numbers[at..].split_at(more);
            at += more;
            // Some write a kind of line or a color with `:`, as in `4:3` or `38:2::255:0:0`.
            if let Some(first) = own.first() {
                match n {
                    4 => look.underline = *first != 0,
                    38 | 48 => {
                        let [kind, color @ ..] = own else { continue };
                        let skipped = usize::from(*kind == 2 && color.len() > 3);
                        set_color(look, n, *kind, &color[skipped..]);
                    }
                    _ => {}
                }
                continue;
            }
            match n {
                0 => *look = Look::default(),
                1 => look.bold = true,
                2 => look.faint = true,
                3 => look.italic = true,
                4 => look.underline = true,
                7 => look.inverse = true,
                8 => look.hidden = true,
                9 => look.strike = true,
                21 | 22 => (look.bold, look.faint) = (false, false),
                23 => look.italic = false,
                24 => look.underline = false,
                27 => look.inverse = false,
                28 => look.hidden = false,
                29 => look.strike = false,
                30..=37 => look.ink = Ink::Number(n as u8 - 30),
                40..=47 => look.behind = Ink::Number(n as u8 - 40),
                90..=97 => look.ink = Ink::Number(n as u8 - 90 + 8),
                100..=107 => look.behind = Ink::Number(n as u8 - 100 + 8),
                39 => look.ink = Ink::Usual,
                49 => look.behind = Ink::Usual,
                38 | 48 | 58 => {
                    let Some((kind, color)) = rest.split_first() else { return };
                    set_color(look, n, *kind, color);
                    at += match kind {
                        5 => 2,
                        2 => 4,
                        _ => return,
                    };
                }
                _ => {}
            }
        }
    }
}
