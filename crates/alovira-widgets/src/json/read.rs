//! Finds the parts of a JSON text.

use std::ops::Range;

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Object,
    Array,
    Text,
    Number,
    /// `true`, `false` or `null`.
    Word,
}

/// A value in the text. What lies in it comes right behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Part {
    pub kind: Kind,
    /// Bytes of the name, with its quotes, in an object.
    pub key: Option<Range<usize>>,
    /// Bytes of the whole value.
    pub at: Range<usize>,
    pub depth: usize,
    /// The object or array with it, and its place in there.
    pub parent: Option<usize>,
    pub place: usize,
    /// How many values lie directly in it.
    pub count: usize,
    /// The first part behind all that lies in it.
    pub next: usize,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.bytes.get(self.at) {
            self.at += 1;
        }
    }

    fn take(&mut self, byte: u8) -> bool {
        let there = self.bytes.get(self.at) == Some(&byte);
        self.at += usize::from(there);
        there
    }

    fn need(&mut self, byte: u8) -> Result<(), usize> {
        if self.take(byte) { Ok(()) } else { Err(self.at) }
    }

    fn string(&mut self) -> Result<Range<usize>, usize> {
        let from = self.at;
        self.need(b'"')?;
        loop {
            match self.bytes.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(from..self.at);
                }
                Some(b'\\') => {
                    let four = self.bytes.get(self.at + 2..self.at + 6);
                    self.at += match self.bytes.get(self.at + 1) {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => 2,
                        Some(b'u') if four.is_some_and(|f| f.iter().all(u8::is_ascii_hexdigit)) => {
                            6
                        }
                        _ => return Err(self.at),
                    };
                }
                Some(b) if *b >= 0x20 => self.at += 1,
                _ => return Err(self.at),
            }
        }
    }

    fn digits(&mut self) -> Result<(), usize> {
        let from = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        if self.at > from { Ok(()) } else { Err(self.at) }
    }

    fn number(&mut self) -> Result<(), usize> {
        self.take(b'-');
        // No zeros stand before a number.
        if !self.take(b'0') {
            self.digits()?;
        }
        if self.take(b'.') {
            self.digits()?;
        }
        if self.take(b'e') || self.take(b'E') {
            if !self.take(b'+') {
                self.take(b'-');
            }
            self.digits()?;
        }
        Ok(())
    }

    /// Reads a value, or only the bracket that opens it.
    fn value(&mut self) -> Result<Kind, usize> {
        match self.bytes.get(self.at) {
            Some(b'{') => self.at += 1,
            Some(b'[') => {
                self.at += 1;
                return Ok(Kind::Array);
            }
            Some(b'"') => return self.string().map(|_| Kind::Text),
            Some(b'-' | b'0'..=b'9') => return self.number().map(|()| Kind::Number),
            _ => {
                let rest = &self.bytes[self.at.min(self.bytes.len())..];
                let words = [&b"true"[..], b"false", b"null"];
                let word = words.into_iter().find(|w| rest.starts_with(w)).ok_or(self.at)?;
                self.at += word.len();
                return Ok(Kind::Word);
            }
        }
        Ok(Kind::Object)
    }
}

/// All values of a text in their order, or the byte at which it stops to be JSON. It does not call itself, so
/// that brackets may lie in each other as deep as they want.
pub(super) fn read(text: &str) -> Result<Vec<Part>, usize> {
    let mut r = Reader { bytes: text.as_bytes(), at: 0 };
    let mut parts: Vec<Part> = Vec::new();
    // Those that are still open.
    let mut around: Vec<usize> = Vec::new();
    loop {
        r.space();
        let parent = around.last().copied();
        let mut key = None;
        if let Some(p) = parent.filter(|p| parts[*p].kind == Kind::Object) {
            // An empty object ends here. Behind a comma, something has to come.
            if parts[p].count > 0 || r.bytes.get(r.at) != Some(&b'}') {
                key = Some(r.string()?);
                r.space();
                r.need(b':')?;
                r.space();
            }
        }
        let ends = |b: Option<&u8>, k: Kind| {
            matches!((b, k), (Some(b'}'), Kind::Object) | (Some(b']'), Kind::Array))
        };
        let empty = parent.is_some_and(|p| {
            key.is_none() && parts[p].count == 0 && ends(r.bytes.get(r.at), parts[p].kind)
        });
        if !empty {
            let from = r.at;
            let kind = r.value()?;
            let place = parent.map_or(0, |p| {
                parts[p].count += 1;
                parts[p].count - 1
            });
            let (depth, i) = (around.len(), parts.len());
            let at = from..r.at;
            parts.push(Part { kind, key, at, depth, parent, place, count: 0, next: i + 1 });
            if matches!(kind, Kind::Object | Kind::Array) {
                around.push(i);
                continue;
            }
        }
        // Behind a value comes a comma, or what is around it ends.
        loop {
            r.space();
            let Some(p) = around.last().copied() else {
                return if r.at == r.bytes.len() { Ok(parts) } else { Err(r.at) };
            };
            if parts[p].count > 0 && r.take(b',') {
                break;
            }
            if !ends(r.bytes.get(r.at), parts[p].kind) {
                return Err(r.at);
            }
            r.at += 1;
            parts[p].at.end = r.at;
            parts[p].next = parts.len();
            around.pop();
        }
    }
}

/// The way to a part, such as `$.people[2].name`.
pub(super) fn path(text: &str, parts: &[Part], mut i: usize) -> String {
    let mut steps = Vec::new();
    while let Some(parent) = parts[i].parent {
        steps.push(match &parts[i].key {
            Some(key) => {
                let name = &text[key.start + 1..key.end - 1];
                let plain = |c: char| c.is_alphanumeric() || c == '_';
                let simple = !name.starts_with(|c: char| c.is_numeric()) && name.chars().all(plain);
                if simple && !name.is_empty() {
                    format!(".{name}")
                } else {
                    format!("[{}]", &text[key.clone()])
                }
            }
            None => format!("[{}]", parts[i].place),
        });
        i = parent;
    }
    std::iter::once("$".to_owned()).chain(steps.into_iter().rev()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_know_what_they_are() {
        let text = r#" {"a": [1, {"b c": null}], "d": "\u00e9\"", "e": {}} "#;
        let parts = read(text).unwrap();
        let kinds: Vec<_> = parts.iter().map(|p| (p.kind, p.depth, p.count, p.next)).collect();
        assert_eq!(
            kinds,
            [
                (Kind::Object, 0, 3, 7),
                (Kind::Array, 1, 2, 5),
                (Kind::Number, 2, 0, 3),
                (Kind::Object, 2, 1, 5),
                (Kind::Word, 3, 0, 5),
                (Kind::Text, 1, 0, 6),
                (Kind::Object, 1, 0, 7),
            ]
        );
        assert_eq!(path(text, &parts, 4), r#"$.a[1]["b c"]"#);
        assert_eq!(path(text, &parts, 0), "$");
        assert_eq!(&text[parts[1].at.clone()], r#"[1, {"b c": null}]"#);
    }

    #[test]
    fn what_is_no_json_tells_where() {
        for (text, at) in [
            ("", 0),
            ("[1,]", 3),
            ("{\"a\":1,}", 7),
            ("[1 2]", 3),
            ("01", 1),
            ("1.", 2),
            ("{a:1}", 1),
            ("[1}", 2),
            ("[", 1),
            ("\"\n\"", 1),
            ("\"\\x\"", 1),
            ("\"\\u12\"", 1),
            ("nul", 0),
            ("[] []", 3),
            ("{\"a\"}", 4),
            ("[,1]", 1),
        ] {
            assert_eq!(read(text), Err(at), "{text}");
        }
        for text in ["0", "-1.5e+3", "[]", "{}", "[[],{}]", "\"\"", "true"] {
            assert!(read(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn very_deep_brackets_are_fine() {
        let text = "[".repeat(100_000) + &"]".repeat(100_000);
        assert_eq!(read(&text).unwrap().len(), 100_000);
    }
}
