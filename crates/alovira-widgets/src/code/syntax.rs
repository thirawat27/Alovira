//! What the words of a language are, to color them.

use alovira_core::{Color, Mark, OwnColor, Span, Theme};

/// What code looks like in a language: enough to color it, not to understand it.
///
/// Some languages are there already, and others are made of the same parts:
///
/// ```
/// use alovira_core::{Theme, Ui};
/// use alovira_widgets::{CodeBlock, CodeEditor, Syntax};
///
/// const LUA: Syntax = Syntax::new("Lua")
///     .keywords(&["and", "do", "else", "end", "for", "function", "if", "local", "then"])
///     .line_comments(&["--"])
///     .block_comment("--[[", "]]")
///     .strings(&["\"", "'"]);
///
/// fn script(ui: &mut Ui, script: &mut String) {
///     ui.add(CodeEditor::new("Script", script).syntax(&LUA));
///     let example = "local x = 1 -- one";
///     let spans = LUA.spans(example, &ui.ctx.theme);
///     ui.add(CodeBlock::new(example).spans(&spans));
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Syntax {
    /// What it is called.
    pub name: &'static str,
    keywords: &'static [&'static str],
    line_comments: &'static [&'static str],
    block_comment: Option<(&'static str, &'static str)>,
    nested: bool,
    strings: &'static [&'static str],
    long_strings: &'static [&'static str],
    letters: bool,
    types: bool,
    keys: Option<char>,
}

/// What goes on in the next line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Open {
    #[default]
    Nothing,
    /// A comment, in so many others.
    Comment(u32),
    /// The string with this sign.
    Text(usize),
}

/// A sort of word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Keyword,
    Text,
    Number,
    Comment,
    Type,
    Call,
}

const RUST_WORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];
const PYTHON_WORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
const SCRIPT_WORDS: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "of",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "var",
    "void",
    "while",
    "yield",
];
const SQL_WORDS: &[&str] = &[
    "ALTER", "AND", "AS", "ASC", "BETWEEN", "BY", "CASE", "CREATE", "DELETE", "DESC", "DISTINCT",
    "DROP", "ELSE", "END", "EXISTS", "FROM", "GROUP", "HAVING", "IN", "INDEX", "INNER", "INSERT",
    "INTO", "IS", "JOIN", "KEY", "LEFT", "LIKE", "LIMIT", "NOT", "NULL", "OFFSET", "ON", "OR",
    "ORDER", "OUTER", "PRIMARY", "RIGHT", "SELECT", "SET", "TABLE", "THEN", "UNION", "UPDATE",
    "VALUES", "WHEN", "WHERE", "alter", "and", "as", "asc", "between", "by", "case", "create",
    "delete", "desc", "distinct", "drop", "else", "end", "exists", "from", "group", "having", "in",
    "index", "inner", "insert", "into", "is", "join", "key", "left", "like", "limit", "not",
    "null", "offset", "on", "or", "order", "outer", "primary", "right", "select", "set", "table",
    "then", "union", "update", "values", "when", "where",
];

impl Syntax {
    /// Text without any colors.
    pub const PLAIN: Self = Self::new("Text");
    /// Rust.
    pub const RUST: Self = Self::new("Rust")
        .keywords(RUST_WORDS)
        .line_comments(&["//"])
        .block_comment("/*", "*/")
        .nested()
        .long_strings(&["\""])
        .letters()
        .types();
    /// Python.
    pub const PYTHON: Self = Self::new("Python")
        .keywords(PYTHON_WORDS)
        .line_comments(&["#"])
        .strings(&["\"", "'"])
        .long_strings(&["\"\"\"", "'''"])
        .types();
    /// JavaScript and TypeScript.
    pub const JAVASCRIPT: Self = Self::new("JavaScript")
        .keywords(SCRIPT_WORDS)
        .line_comments(&["//"])
        .block_comment("/*", "*/")
        .strings(&["\"", "'"])
        .long_strings(&["`"])
        .types();
    /// JSON.
    pub const JSON: Self =
        Self::new("JSON").keywords(&["false", "null", "true"]).strings(&["\""]).keys(':');
    /// TOML.
    pub const TOML: Self = Self::new("TOML")
        .keywords(&["false", "true"])
        .line_comments(&["#"])
        .strings(&["\"", "'"])
        .long_strings(&["\"\"\"", "'''"])
        .keys('=');
    /// SQL.
    pub const SQL: Self = Self::new("SQL")
        .keywords(SQL_WORDS)
        .line_comments(&["--"])
        .block_comment("/*", "*/")
        .strings(&["'", "\""]);

    /// Color of keywords. A theme can change this one and the others, by their names.
    pub const KEYWORD: OwnColor =
        OwnColor::new("code-keyword", Color::hex(0x8A2BB8), Color::hex(0xD49BFF));
    /// Color of texts in quotes.
    pub const TEXT: OwnColor =
        OwnColor::new("code-text", Color::hex(0x176B35), Color::hex(0x8FD8A0));
    /// Color of numbers.
    pub const NUMBER: OwnColor =
        OwnColor::new("code-number", Color::hex(0x9A4400), Color::hex(0xFFB27A));
    /// Color of comments.
    pub const COMMENT: OwnColor =
        OwnColor::new("code-comment", Color::hex(0x5B6472), Color::hex(0x98A2B3));
    /// Color of the names of types.
    pub const TYPE: OwnColor =
        OwnColor::new("code-type", Color::hex(0x0A6178), Color::hex(0x7FD0E6));
    /// Color of functions that are called, and of keys.
    pub const CALL: OwnColor =
        OwnColor::new("code-call", Color::hex(0x1F5FBF), Color::hex(0x94BDFF));

    /// A language without any words yet.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            keywords: &[],
            line_comments: &[],
            block_comment: None,
            nested: false,
            strings: &[],
            long_strings: &[],
            letters: false,
            types: false,
            keys: None,
        }
    }

    /// Words of the language itself.
    pub const fn keywords(mut self, words: &'static [&'static str]) -> Self {
        self.keywords = words;
        self
    }

    /// What begins a comment that goes to the end of the line. The first one is also what
    /// [`CodeEditor`](crate::CodeEditor) uses for Ctrl+/.
    pub const fn line_comments(mut self, starts: &'static [&'static str]) -> Self {
        self.line_comments = starts;
        self
    }

    /// What begins and ends a comment of any length.
    pub const fn block_comment(mut self, start: &'static str, end: &'static str) -> Self {
        self.block_comment = Some((start, end));
        self
    }

    /// Comments can lie in others.
    pub const fn nested(mut self) -> Self {
        self.nested = true;
        self
    }

    /// Quotes around texts that end with the line at the latest.
    pub const fn strings(mut self, quotes: &'static [&'static str]) -> Self {
        self.strings = quotes;
        self
    }

    /// Quotes around texts that can have many lines.
    pub const fn long_strings(mut self, quotes: &'static [&'static str]) -> Self {
        self.long_strings = quotes;
        self
    }

    /// Single letters stand between `'`, which can also stand alone.
    pub const fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// Names that begin with a large letter are types.
    pub const fn types(mut self) -> Self {
        self.types = true;
        self
    }

    /// Names and texts before this sign are keys, as in a file of settings.
    pub const fn keys(mut self, sign: char) -> Self {
        self.keys = Some(sign);
        self
    }

    pub(crate) fn comment_sign(&self) -> Option<&'static str> {
        self.line_comments.first().copied()
    }

    /// The colors of a whole text, for a [`CodeBlock`](crate::CodeBlock).
    pub fn spans(&self, text: &str, theme: &Theme) -> Vec<Span> {
        let (mut spans, mut open, mut start) = (Vec::new(), Open::Nothing, 0);
        for line in text.split_inclusive('\n') {
            open = self.line(line.trim_end_matches(['\n', '\r']), open, |range, kind| {
                let mark = Mark::color(theme.color(kind.color()));
                spans.push(Span::new(range.start + start..range.end + start, mark));
            });
            start += line.len();
        }
        spans
    }

    /// The colors of one line, which begins in something `open`.
    pub(crate) fn line_spans(&self, line: &str, open: Open, theme: &Theme) -> Vec<Span> {
        let mut spans = Vec::new();
        self.line(line, open, |range, kind| {
            spans.push(Span::new(range, Mark::color(theme.color(kind.color()))));
        });
        spans
    }

    /// What is open after a line.
    pub(crate) fn after(&self, line: &str, open: Open) -> Open {
        self.line(line, open, |_, _| {})
    }

    /// Goes through the words of a line, and returns what goes on in the next one.
    fn line(
        &self,
        line: &str,
        mut open: Open,
        mut found: impl FnMut(std::ops::Range<usize>, Kind),
    ) -> Open {
        let mut at = 0;
        while at < line.len() {
            let rest = &line[at..];
            let start = at;
            match open {
                Open::Comment(depth) => {
                    let (from, to) = self.block_comment.unwrap_or(("\0", "\0"));
                    at += self.comment_end(rest, (from, to), depth, &mut open);
                    found(start..at, Kind::Comment);
                    continue;
                }
                Open::Text(i) => {
                    let quote = self.long_strings.get(i).copied().unwrap_or("\0");
                    let (len, ends) = text_end(rest, quote);
                    at += len;
                    if ends {
                        open = Open::Nothing;
                    }
                    found(start..at, Kind::Text);
                    continue;
                }
                Open::Nothing => {}
            }
            // Before the ones of a line: in Lua both begin with the same signs.
            if let Some((from, _)) = self.block_comment
                && begins(rest, from)
            {
                open = Open::Comment(0);
                at += from.len();
                let ends = self.block_comment.unwrap_or(("\0", "\0"));
                at += self.comment_end(&line[at..], ends, 0, &mut open);
                found(start..at, Kind::Comment);
                continue;
            }
            if self.line_comments.iter().any(|c| begins(rest, c)) {
                found(start..line.len(), Kind::Comment);
                return Open::Nothing;
            }
            if let Some(i) = self.long_strings.iter().position(|q| begins(rest, q)) {
                let quote = self.long_strings[i].len();
                let (len, ends) = text_end(&rest[quote..], self.long_strings[i]);
                at += quote + len;
                open = if ends { Open::Nothing } else { Open::Text(i) };
                found(start..at, self.text_kind(&line[at..]));
                continue;
            }
            if let Some(quote) = self.strings.iter().find(|q| begins(rest, q)) {
                at += quote.len() + text_end(&rest[quote.len()..], quote).0;
                found(start..at, self.text_kind(&line[at..]));
                continue;
            }
            let Some(first) = rest.chars().next() else { break };
            if self.letters && first == '\'' {
                let letter = letter(rest);
                at += letter.unwrap_or(1);
                if letter.is_some() {
                    found(start..at, Kind::Text);
                }
                continue;
            }
            if first.is_alphanumeric() || first == '_' {
                let number = first.is_ascii_digit();
                at += word(rest, number);
                let kind = if number {
                    Some(Kind::Number)
                } else {
                    self.word_kind(&line[start..at], &line[at..])
                };
                if let Some(kind) = kind.filter(|_| *self != Self::PLAIN) {
                    found(start..at, kind);
                }
                continue;
            }
            at += first.len_utf8();
        }
        open
    }

    /// How far a comment goes in the rest of a line.
    fn comment_end(
        &self,
        rest: &str,
        (from, to): (&str, &str),
        mut depth: u32,
        open: &mut Open,
    ) -> usize {
        let mut at = 0;
        while let Some(c) = rest[at..].chars().next() {
            if rest[at..].starts_with(to) {
                at += to.len();
                if depth == 0 {
                    *open = Open::Nothing;
                    return at;
                }
                depth -= 1;
            } else if self.nested && rest[at..].starts_with(from) {
                at += from.len();
                depth = depth.saturating_add(1);
            } else {
                at += c.len_utf8();
            }
        }
        *open = Open::Comment(depth);
        at
    }

    fn is_key(&self, after: &str) -> bool {
        self.keys.is_some_and(|sign| after.trim_start().starts_with(sign))
    }

    fn text_kind(&self, after: &str) -> Kind {
        if self.is_key(after) { Kind::Call } else { Kind::Text }
    }

    fn word_kind(&self, word: &str, after: &str) -> Option<Kind> {
        if self.keywords.contains(&word) {
            return Some(Kind::Keyword);
        }
        if self.is_key(after) {
            return Some(Kind::Call);
        }
        let large = word.chars().next().is_some_and(char::is_uppercase);
        if self.types && large {
            return Some(Kind::Type);
        }
        let called = after.starts_with('(') || (after.starts_with('!') && !after.starts_with("!="));
        called.then_some(Kind::Call)
    }
}

impl Kind {
    const fn color(self) -> &'static OwnColor {
        match self {
            Self::Keyword => &Syntax::KEYWORD,
            Self::Text => &Syntax::TEXT,
            Self::Number => &Syntax::NUMBER,
            Self::Comment => &Syntax::COMMENT,
            Self::Type => &Syntax::TYPE,
            Self::Call => &Syntax::CALL,
        }
    }
}

/// Whether a text begins with a sign. One without a letter would begin again and again at the same place.
fn begins(text: &str, sign: &str) -> bool {
    !sign.is_empty() && text.starts_with(sign)
}

/// How far a text goes to its quote, and whether that is there.
fn text_end(rest: &str, quote: &str) -> (usize, bool) {
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        if rest[i..].starts_with(quote) {
            return (i + quote.len(), true);
        }
        if c == '\\' {
            chars.next();
        }
    }
    (rest.len(), false)
}

/// The length of a letter in quotes, such as `'a'` or `'\n'`, unless the quote stands alone.
fn letter(rest: &str) -> Option<usize> {
    let inside = &rest[1..];
    if let Some(escaped) = inside.strip_prefix('\\') {
        let first = escaped.chars().next()?.len_utf8();
        let end = escaped[first..].find('\'').filter(|e| *e <= 10)?;
        return Some(2 + first + end + 1);
    }
    let len = inside.chars().next()?.len_utf8();
    inside[len..].starts_with('\'').then_some(1 + len + 1)
}

/// The length of a name or a number.
fn word(rest: &str, number: bool) -> usize {
    let mut last = ' ';
    let bytes = rest.char_indices().find(|(i, c)| {
        // `1.5` is one number, `1..5` are two and `1.max(2)` calls something.
        let next = rest[i + c.len_utf8()..].chars().next();
        let point = number && *c == '.' && next.is_some_and(|n| n.is_ascii_digit());
        let sign = number && matches!(c, '-' | '+') && matches!(last, 'e' | 'E');
        let goes_on = c.is_alphanumeric() || *c == '_' || point || sign;
        last = *c;
        !goes_on
    });
    bytes.map_or(rest.len(), |b| b.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words with a color, each with the first letter of what it is.
    fn colored(syntax: &Syntax, text: &str) -> String {
        let (mut out, mut open) = (Vec::new(), Open::Nothing);
        for line in text.lines() {
            open = syntax.line(line, open, |r, kind| {
                out.push(format!("{:.1}:{}", format!("{kind:?}"), &line[r]));
            });
        }
        out.join(" ")
    }

    #[test]
    fn rust_is_colored() {
        let got = colored(&Syntax::RUST, "fn a<'x>(b: Vec) { c(1.5, '\\n', 'é') } // d");
        assert_eq!(got, "K:fn T:Vec C:c N:1.5 T:'\\n' T:'é' C:// d");
        assert_eq!(
            colored(&Syntax::RUST, "0..9 1e-3 x.0 println!(\"a\\\"b\")"),
            "N:0 N:9 N:1e-3 N:0 C:println T:\"a\\\"b\""
        );
        let got = colored(&Syntax::RUST, "/* a /* b\n*/ c */ let \"x\ny\" if");
        assert_eq!(got, "C:/* a /* b C:*/ c */ K:let T:\"x T:y\" K:if");
    }

    #[test]
    fn others_are_colored() {
        let got = colored(&Syntax::PYTHON, "def f(): # 'x'\n'''a\nb''' 'it\nNone");
        assert_eq!(got, "K:def C:f C:# 'x' T:'''a T:b''' T:'it K:None");
        assert_eq!(
            colored(&Syntax::JSON, "{\"a\": \"b\", \"c\" : true}"),
            "C:\"a\" T:\"b\" C:\"c\" K:true"
        );
        assert_eq!(colored(&Syntax::TOML, "key = 'v' # x"), "C:key T:'v' C:# x");
        assert_eq!(colored(&Syntax::PLAIN, "if 1 \"x\""), "");
        assert_eq!(colored(&Syntax::SQL, "select a -- b"), "K:select C:-- b");
    }

    #[test]
    fn odd_code_does_no_harm() {
        for text in
            ["'", "'\\", "\"\\", "/*", "*/", "'''", "ก'ข'", "'\\u{1F600}'", "1.", "_", "\u{0}"]
        {
            for syntax in [Syntax::RUST, Syntax::PYTHON, Syntax::JAVASCRIPT, Syntax::TOML] {
                let theme = Theme::default();
                let spans = syntax.spans(&format!("{text}\n{text}"), &theme);
                assert!(spans.windows(2).all(|s| s[0].range.end <= s[1].range.start), "{text}");
            }
        }
    }

    #[test]
    fn signs_without_a_letter_begin_nothing() {
        let odd = Syntax::PLAIN.block_comment("", "").strings(&["", "\""]).long_strings(&[""]);
        let odd = odd.line_comments(&[""]);
        let spans = odd.spans("a \"b\" c", &Theme::default());
        assert!(spans.len() == 1 && spans[0].range == (2..5));
    }

    #[test]
    fn colors_can_be_read() {
        for dark in [false, true] {
            let theme = if dark { Theme::dark() } else { Theme::default() };
            let paper = if dark { Color::gray(0.13) } else { Color::gray(0.94) };
            for own in [
                Syntax::KEYWORD,
                Syntax::TEXT,
                Syntax::NUMBER,
                Syntax::COMMENT,
                Syntax::TYPE,
                Syntax::CALL,
            ] {
                let light = |c: Color| {
                    let l = |v: f32| {
                        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
                    };
                    0.2126 * l(c.r) + 0.7152 * l(c.g) + 0.0722 * l(c.b) + 0.05
                };
                let (a, b) = (light(theme.color(&own)), light(paper));
                assert!(a.max(b) / a.min(b) >= 4.5, "{own:?} {dark}");
            }
        }
    }
}
