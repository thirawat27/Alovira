//! Any text that somebody may paste, with everything that a field asks for. None ends the program.

use alovira_core::{Color, Mark, Span, TextEngine, TextLayout, TextStyle, vec2};

const STYLE: TextStyle = TextStyle::new(15.0);

/// What parts lines or only looks like that, in one writing system or the other.
const SEPARATORS: [&str; 12] = [
    "\n", "\r", "\r\n", "\n\r", "\u{b}", "\u{c}", "\u{1c}", "\u{1d}", "\u{1e}", "\u{85}",
    "\u{2028}", "\u{2029}",
];

/// Clicks everywhere, and puts the caret everywhere.
fn examine(text: &str, layout: &TextLayout) {
    for line in &layout.lines {
        let whole = text.get(line.start..line.end);
        assert!(whole.is_some(), "{text:?} has no {}..{}", line.start, line.end);
    }
    for place in 0..60 {
        let p = vec2((place % 10) as f32 * 11.0 - 8.0, (place / 10) as f32 * 14.0 - 3.0);
        let i = layout.index_at(p);
        assert!(text.is_char_boundary(i), "{text:?} was cut at {i}");
    }
    for i in 0..=text.len() + 1 {
        let caret = layout.caret(i);
        assert!(caret.min.is_finite() && caret.max.is_finite(), "{text:?} at {i}: {caret:?}");
        layout.selection(i / 2, i);
    }
}

#[test]
fn separators_part_any_writing() {
    let mut engine = TextEngine::new();
    let words = ["x", "\u{5e9}\u{5dc}", "\u{645}\u{631}", "ที่", ""];
    for s in SEPARATORS {
        for first in words {
            for second in words {
                let text = format!("{first}{s}{second}");
                let marks = [Span::new(0..text.len(), Mark::UNDERLINE)];
                let plain = engine.layout(&text, &STYLE, None);
                let marked = engine.layout_marked(&text, &marks, &STYLE, None);
                examine(&text, &plain);
                examine(&text, &marked);
                // A mark that covers all of it moves nothing.
                let ends = |l: &TextLayout| -> Vec<(usize, usize)> {
                    l.lines.iter().map(|l| (l.start, l.end)).collect()
                };
                assert_eq!(ends(&marked), ends(&plain), "{text:?}");
            }
        }
    }
}

/// Texts put together by chance, the same ones each time.
#[test]
fn texts_by_chance_are_laid_out() {
    const PARTS: [&str; 20] = [
        "word",
        "i ",
        " ",
        "\t",
        "o\u{308}",
        "น้ำ",
        "เกี๊ยว ",
        "\u{5d0}\u{5d1} ",
        "\u{628}\u{62a}",
        "字",
        "\u{1f469}\u{200d}\u{1f680}",
        "\u{ad}",
        "\u{200b}",
        "\u{202e}",
        "\u{2067}",
        "\u{0}",
        "\u{f8ff}",
        "]",
        "\u{fffd}",
        "\u{e0001}",
    ];
    let mut state = 0x9E37_79B9_u32;
    let mut pick = |n: usize| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize % n
    };
    let mut engine = TextEngine::new();
    for _ in 0..1500 {
        let mut text = String::new();
        for _ in 0..=pick(9) {
            let parts = if pick(4) == 0 { &SEPARATORS[..] } else { &PARTS[..] };
            text.push_str(parts[pick(parts.len())]);
        }
        // Within a letter, behind the text, or of nothing.
        let mut marks = Vec::new();
        for _ in 0..pick(3) {
            let start = pick(text.len() + 3);
            let mark = [Mark::BOLD, Mark::scale(1.7), Mark::color(Color::RED)][pick(3)];
            marks.push(Span::new(start..start + pick(8), mark));
        }
        let width = [None, Some(0.0), Some(13.0), Some(70.0)][pick(4)];
        let style = STYLE.max_lines(pick(3));
        examine(&text, &engine.layout_marked(&text, &marks, &style, width));
    }
}

#[test]
fn without_any_font_there_are_still_lines() {
    let mut engine = TextEngine::from_fonts([]);
    let cases = [("", 0, 1), ("one", 0, 1), ("one\ntwo", 0, 2), ("\n\n", 0, 3), ("a\nb\nc", 2, 2)];
    for (text, most, lines) in cases {
        for width in [None, Some(30.0)] {
            let layout = engine.layout(text, &STYLE.max_lines(most), width);
            assert_eq!((layout.lines.len(), layout.glyphs.len()), (lines, 0), "{text:?}");
            examine(text, &layout);
        }
    }
}
