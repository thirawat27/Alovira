//! Numbers that people wrote.

/// A text that is a number, also with commas between the thousands.
pub(crate) fn written(text: &str) -> Option<f64> {
    text.trim().replace(',', "").parse().ok().filter(|v: &f64| v.is_finite())
}

/// The first number in a text such as `1,250.50 USD` or `5-pack`.
pub(crate) fn in_text(text: &str) -> Option<f64> {
    let is_digit = |c: char| c.is_ascii_digit();
    let first = text.find(is_digit)?;
    // A point or a minus right before it belongs to it, but not to a word or to another number, as in `No.5`.
    let sign = |at: usize, sign: char| {
        let before = text[..at].strip_suffix(sign)?;
        (!before.ends_with(char::is_alphanumeric)).then_some(before.len())
    };
    let start = sign(first, '.').unwrap_or(first);
    // The real sign is what this library writes itself.
    let start = sign(start, '-').or_else(|| sign(start, '\u{2212}')).unwrap_or(start);
    let (mut number, mut has_point) = (String::new(), false);
    let mut rest = text[start..].chars().peekable();
    while let Some(c) = rest.next() {
        let goes_on = rest.peek().is_some_and(|c| is_digit(*c));
        match c {
            '-' | '\u{2212}' if number.is_empty() => number.push('-'),
            ',' if goes_on && !has_point => {}
            '.' if goes_on && !has_point => {
                has_point = true;
                number.push(c);
            }
            _ if is_digit(c) => number.push(c),
            _ => break,
        }
    }
    number.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_found_in_texts() {
        for (text, number) in [
            ("1,250.50 USD", 1250.5),
            ("฿ -3", -3.0),
            ("฿ \u{2212}1,250.5", -1250.5),
            ("-.5", -0.5),
            ("5-pack", 5.0),
            ("2024-01-05", 2024.0),
            ("No. 5", 5.0),
            ("No.5", 5.0),
            ("A-7", 7.0),
            ("1.2.3", 1.2),
            ("3, 4", 3.0),
            ("7.", 7.0),
        ] {
            assert_eq!(in_text(text), Some(number), "{text}");
        }
        assert_eq!((in_text("none"), in_text("-"), in_text("")), (None, None, None));
        assert_eq!(
            (written(" 1,000 "), written("5 kg"), written("inf")),
            (Some(1000.0), None, None)
        );
    }
}
