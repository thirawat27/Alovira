//! Reads the JSON that an agent sends, and writes texts into it.

use std::fmt::Write as _;

/// A value of JSON.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Value {
    Null,
    Bool(bool),
    /// As it was written, so that an id comes back the same.
    Number(String),
    Text(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    /// What an object has under this name.
    pub fn get(&self, name: &str) -> Option<&Self> {
        let Self::Object(all) = self else { return None };
        all.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    pub fn text(&self) -> Option<&str> {
        if let Self::Text(t) = self { Some(t) } else { None }
    }

    /// A number that can be used.
    pub fn number(&self) -> Option<f32> {
        let Self::Number(n) = self else { return None };
        n.parse().ok().filter(|n: &f32| n.is_finite())
    }
}

/// A text in quotes.
pub(super) fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => _ = write!(out, "\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

/// Reads a whole text. `None` when it is no JSON, or lies too deep in itself.
pub(super) fn read(text: &str) -> Option<Value> {
    let mut r = Reader { text, at: 0 };
    let value = r.value(0)?;
    r.space();
    (r.at == text.len()).then_some(value)
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    /// No request needs more brackets in each other.
    const DEEPEST: usize = 32;

    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.next() {
            self.at += 1;
        }
    }

    /// Takes a sign, and the space before it.
    fn take(&mut self, sign: u8) -> bool {
        self.space();
        let there = self.next() == Some(sign);
        self.at += usize::from(there);
        there
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > Self::DEEPEST {
            return None;
        }
        self.space();
        match self.next()? {
            b'{' => self
                .list(b'}', |r| {
                    let name = r.string()?;
                    if !r.take(b':') {
                        return None;
                    }
                    Some((name, r.value(depth + 1)?))
                })
                .map(Value::Object),
            b'[' => self.list(b']', |r| r.value(depth + 1)).map(Value::Array),
            b'"' => self.string().map(Value::Text),
            b'-' | b'0'..=b'9' => self.number(),
            _ => {
                let words = [
                    ("true", Value::Bool(true)),
                    ("false", Value::Bool(false)),
                    ("null", Value::Null),
                ];
                let rest = &self.text[self.at..];
                let (word, value) = words.into_iter().find(|(w, _)| rest.starts_with(w))?;
                self.at += word.len();
                Some(value)
            }
        }
    }

    /// What stands between brackets, with commas.
    fn list<T>(&mut self, end: u8, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        self.at += 1;
        let mut all = Vec::new();
        if self.take(end) {
            return Some(all);
        }
        loop {
            self.space();
            all.push(item(self)?);
            if self.take(end) {
                return Some(all);
            }
            if !self.take(b',') {
                return None;
            }
        }
    }

    fn number(&mut self) -> Option<Value> {
        let from = self.at;
        while let Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') = self.next() {
            self.at += 1;
        }
        let written = &self.text[from..self.at];
        // Rust also reads what JSON does not have, such as `01`, `1.` and `.5`.
        let digits = written.strip_prefix('-').unwrap_or(written);
        let whole = digits.split(['.', 'e', 'E']).next().unwrap_or_default();
        let zeros = whole.len() > 1 && whole.starts_with('0');
        let broken = whole.is_empty()
            || digits
                .split('.')
                .nth(1)
                .is_some_and(|d| !d.starts_with(|c: char| c.is_ascii_digit()));
        (!zeros && !broken && written.parse::<f64>().is_ok())
            .then(|| Value::Number(written.to_owned()))
    }

    fn string(&mut self) -> Option<String> {
        if self.next() != Some(b'"') {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            let c = self.text[self.at..].chars().next()?;
            self.at += c.len_utf8();
            match c {
                '"' => return Some(out),
                '\\' => out.push(self.escaped()?),
                c if c < ' ' => return None,
                c => out.push(c),
            }
        }
    }

    /// What stands behind a backslash.
    fn escaped(&mut self) -> Option<char> {
        let sign = self.next()?;
        self.at += 1;
        Some(match sign {
            b'"' | b'\\' | b'/' => char::from(sign),
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.unit()?;
                if !(0xD800..0xDC00).contains(&first) {
                    // The second half of a letter does not come first.
                    return char::from_u32(first);
                }
                if !self.text[self.at..].starts_with("\\u") {
                    return None;
                }
                self.at += 2;
                let second = self.unit()?.checked_sub(0xDC00).filter(|s| *s < 0x400)?;
                char::from_u32(0x1_0000 + ((first - 0xD800) << 10) + second)?
            }
            _ => return None,
        })
    }

    fn unit(&mut self) -> Option<u32> {
        let four = self.text.get(self.at..self.at + 4)?;
        self.at += 4;
        let sound = four.bytes().all(|b| b.is_ascii_hexdigit());
        u32::from_str_radix(four, 16).ok().filter(|_| sound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read() {
        let v =
            read(r#" {"a": [1, -2.5e3, null], "b": {"c": "\u00e9\n\ud83d\ude00\"/"}, "d": true} "#);
        let v = v.expect("it is JSON");
        let Some(Value::Array(a)) = v.get("a") else { panic!("{v:?}") };
        assert_eq!(
            a.iter().map(Value::number).collect::<Vec<_>>(),
            [Some(1.0), Some(-2500.0), None]
        );
        let c = v.get("b").and_then(|b| b.get("c")).and_then(Value::text);
        assert_eq!(c, Some("é\n😀\"/"));
        assert_eq!((v.get("d"), v.get("e")), (Some(&Value::Bool(true)), None));
        assert_eq!(read("[]"), Some(Value::Array(vec![])));
        let id = read("12345678901234567890");
        assert_eq!(id, Some(Value::Number("12345678901234567890".into())));
        assert_eq!(read("1e999").as_ref().and_then(Value::number), None);
    }

    #[test]
    fn what_is_no_json_is_refused() {
        for text in [
            "",
            "{",
            "[1,]",
            "{\"a\":1,}",
            "[1 2]",
            "01",
            "1.",
            ".5",
            "-",
            "+1",
            "1e",
            "{a:1}",
            "[1}",
            "nul",
            "[] []",
            "{\"a\"}",
            "\"\n\"",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\u+123\"",
            "\"\\ud83d\"",
            "\"\\ud83d\\u0041\"",
            "\"\\ude00\"",
            "\"é",
            "\"\\u12é\"",
            "NaN",
            "inf",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
        let deep = |n: usize| "[".repeat(n) + &"]".repeat(n);
        assert!(read(&deep(20)).is_some());
        assert_eq!(read(&deep(100_000)), None, "it must not run out of stack");
    }

    #[test]
    fn a_quoted_text_is_read_as_it_was() {
        let text = "a \"b\" \\ \n\t\u{1} ไทย 😀";
        assert_eq!(read(&quote(text)), Some(Value::Text(text.into())));
    }
}
