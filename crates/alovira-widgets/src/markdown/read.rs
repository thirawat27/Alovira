//! Reads Markdown. Knows nothing about drawing. Text from outside of the program may be long and
//! odd, so nothing is looked for again once it was not there.

use alovira_core::Mark;

use crate::rich::RichText;

/// Deeper quotes, and marks in each other, are shown as they are written.
const DEEPEST: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Bullet {
    Dot,
    Number(String),
    Task(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Block {
    Heading(usize, RichText),
    Paragraph(RichText),
    /// How deep it is in other lists, its sign, and its text.
    Item(usize, Bullet, RichText),
    Quote(Vec<Block>),
    Code(String),
    /// Rows of cells, the first one is the head.
    Table(Vec<Vec<RichText>>),
    Rule,
}

/// The sign that a line of a list begins with, and what follows it.
fn bullet(line: &str) -> Option<(Bullet, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let (bullet, rest) = if (1..=9).contains(&digits) {
        let rest = line[digits..].strip_prefix(['.', ')'])?;
        (Bullet::Number(format!("{}.", &line[..digits])), rest)
    } else {
        (Bullet::Dot, line.strip_prefix(['-', '*', '+'])?)
    };
    let rest = if rest.is_empty() { rest } else { rest.strip_prefix([' ', '\t'])?.trim_start() };
    for (sign, done) in [("[ ] ", false), ("[x] ", true), ("[X] ", true)] {
        if let Some(rest) = rest.strip_prefix(sign) {
            return Some((Bullet::Task(done), rest));
        }
    }
    Some((bullet, rest))
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    let rest = &line[level..];
    let fits = (1..=6).contains(&level) && (rest.is_empty() || rest.starts_with([' ', '\t']));
    fits.then(|| (level, without_end(rest.trim())))
}

/// A title without the signs that may close it. They stand apart from it, unlike those of `C#`.
fn without_end(title: &str) -> &str {
    let left = title.trim_end_matches('#');
    if left.is_empty() || left.ends_with([' ', '\t']) { left.trim_end() } else { title }
}

fn is_rule(line: &str) -> bool {
    let signs = || line.chars().filter(|c| !c.is_whitespace());
    let first = signs().next();
    first.is_some_and(|c| "-*_".contains(c))
        && signs().count() >= 3
        && signs().all(|c| Some(c) == first)
}

/// The sign that code begins and ends with.
fn fence(line: &str) -> Option<&str> {
    ['`', '~'].into_iter().find_map(|sign| {
        let n = line.len() - line.trim_start_matches(sign).len();
        (n >= 3 && !line[n..].contains(sign)).then(|| &line[..n])
    })
}

fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let mut chars = line.strip_prefix('|').unwrap_or(line).chars().peekable();
    let (mut cells, mut cell) = (Vec::new(), String::new());
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => cell.extend(chars.next()),
            '|' => cells.push(std::mem::take(&mut cell)),
            c => cell.push(c),
        }
    }
    if !cell.is_empty() {
        cells.push(cell);
    }
    cells
}

/// Whether a line parts the head of a table from its rows.
fn parts_table(line: &str) -> bool {
    let is_line = |c: &String| {
        let c = c.trim();
        c.contains('-') && c.trim_matches(':').bytes().all(|b| b == b'-')
    };
    line.contains('|') && line.contains('-') && cells(line).iter().all(is_line)
}

/// Whether a line begins something else than a paragraph.
fn begins(line: &str) -> bool {
    line.is_empty()
        || line.starts_with('>')
        || heading(line).is_some()
        || is_rule(line)
        || fence(line).is_some()
        || bullet(line).is_some()
}

/// Takes the lines that go on with a text. A line that ends in two spaces or a backslash stays a
/// line, and all others flow.
fn flow(first: &str, lines: &[&str], i: &mut usize) -> RichText {
    let mut text = first.to_owned();
    while let Some(line) = lines.get(*i).map(|l| l.trim_start()).filter(|l| !begins(l)) {
        // Only the line after its head tells that a table begins.
        if line.contains('|') && lines.get(*i + 1).is_some_and(|l| parts_table(l)) {
            break;
        }
        if text.ends_with("  ") || text.ends_with('\\') {
            text.truncate(text.strip_suffix('\\').unwrap_or(&text).trim_end().len());
            text.push('\n');
        } else {
            text.push(' ');
        }
        text.push_str(line);
        *i += 1;
    }
    inline(text.trim_end())
}

/// Code up to the sign that ends it. As many spaces as the first line has at its start are not part
/// of the others.
fn code_block(sign: &str, indent: usize, lines: &[&str], i: &mut usize) -> Block {
    let ends = |l: &&str| {
        let l = l.trim();
        l.len() >= sign.len() && l.trim_start_matches(&sign[..1]).is_empty()
    };
    let end = lines[*i..].iter().position(ends).map_or(lines.len(), |n| *i + n);
    let inside = lines[*i..end].iter().map(|l| {
        let spaces = l.len() - l.trim_start_matches(' ').len();
        &l[spaces.min(indent)..]
    });
    let code = inside.collect::<Vec<_>>().join("\n");
    *i = end + 1;
    Block::Code(code)
}

/// A quote whose first line is the one before `i`.
fn quote(lines: &[&str], i: &mut usize, depth: usize) -> Block {
    let first = *i - 1;
    let more = |l: &&&str| l.trim_start().starts_with('>');
    let count = lines[first..].iter().take_while(more).count();
    // One sign belongs to this quote, the others to quotes in it.
    let inside = lines[first..first + count].iter().map(|l| {
        let l = l.trim_start();
        let l = l.strip_prefix('>').unwrap_or(l);
        l.strip_prefix(' ').unwrap_or(l)
    });
    *i = first + count;
    Block::Quote(blocks(&inside.collect::<Vec<_>>(), depth + 1))
}

/// A table with these titles. The line below them is the next one, and has nothing to show.
fn table(titles: &str, lines: &[&str], i: &mut usize) -> Block {
    let titles = cells(titles);
    let columns = titles.len();
    let row = |cells: Vec<String>| {
        cells.iter().take(columns).map(|c| inline(c.trim())).collect::<Vec<_>>()
    };
    let mut rows = vec![row(titles)];
    *i += 1;
    while let Some(l) = lines.get(*i).filter(|l| l.contains('|')) {
        rows.push(row(cells(l)));
        *i += 1;
    }
    Block::Table(rows)
}

/// A text that was read. It stays from frame to frame.
#[derive(Default)]
pub(super) struct Page {
    text: String,
    blocks: Vec<Block>,
    /// The byte behind each block that stays as it is, whatever is written at the end of the text.
    settled: Vec<usize>,
}

impl Page {
    pub(super) fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Fits to a text. An answer that is still being written only gets longer, and just its end is read
    /// again.
    pub(super) fn update(&mut self, text: &str) {
        if self.text == text {
            return;
        }
        if !text.starts_with(&self.text) {
            self.settled.clear();
        }
        self.blocks.truncate(self.settled.len());
        let from = self.settled.last().copied().unwrap_or(0);
        text.clone_into(&mut self.text);
        let lines: Vec<&str> = text[from..].lines().collect();
        read_blocks(&lines, 0, |block, next| {
            self.blocks.push(block);
            // A block may depend on the line behind it and on one more. The last line may go on.
            if next + 2 < lines.len() {
                self.settled.push(lines[next].as_ptr() as usize - text.as_ptr() as usize);
            }
        });
    }
}

fn blocks(lines: &[&str], depth: usize) -> Vec<Block> {
    let mut out = Vec::new();
    read_blocks(lines, depth, |block, _| out.push(block));
    out
}

/// Reads all blocks, and tells for each at which line the rest begins.
fn read_blocks(lines: &[&str], depth: usize, mut found: impl FnMut(Block, usize)) {
    let mut i = 0;
    while let Some(whole) = lines.get(i) {
        let line = whole.trim_start();
        let indent = &whole[..whole.len() - line.len()];
        i += 1;
        if line.is_empty() {
            continue;
        }
        let block = if let Some(sign) = fence(line) {
            code_block(sign, indent.len(), lines, &mut i)
        } else if let Some((level, text)) = heading(line) {
            Block::Heading(level, inline(text))
        } else if is_rule(line) {
            Block::Rule
        } else if line.starts_with('>') && depth < DEEPEST {
            quote(lines, &mut i, depth)
        } else if let Some((sign, text)) = bullet(line) {
            let wide: usize = indent.bytes().map(|b| if b == b'\t' { 4 } else { 1 }).sum();
            Block::Item((wide / 2).min(DEEPEST), sign, flow(text, lines, &mut i))
        } else if line.contains('|') && lines.get(i).is_some_and(|l| parts_table(l)) {
            table(line, lines, &mut i)
        } else {
            Block::Paragraph(flow(line, lines, &mut i))
        };
        found(block, i);
    }
}

/// Signs around words, the longer ones first.
const SIGNS: [(&str, Mark); 5] = [
    ("**", Mark::BOLD),
    ("__", Mark::BOLD),
    ("~~", Mark::STRIKE),
    ("*", Mark::ITALIC),
    ("_", Mark::ITALIC),
];

pub(super) fn inline(text: &str) -> RichText {
    let mut out = RichText::default();
    read(text, Mark::PLAIN, None, 0, &mut out);
    out
}

/// Adds text that has no signs in it.
fn plain(out: &mut RichText, text: &str, mark: Mark, link: Option<&str>) {
    if text.is_empty() {
        return;
    }
    let now = std::mem::take(out);
    *out = match link {
        Some(address) => now.link_marked(text, address, mark),
        None if mark == Mark::PLAIN => now.push(text),
        None => now.marked(text, mark),
    };
}

/// Finds the sign that ends what begins at `from`. It follows something that is no space.
fn end_of(text: &str, sign: &str, from: usize) -> Option<usize> {
    let first = sign.as_bytes()[0];
    let mut at = from;
    loop {
        let i = at + text[at..].find(sign)?;
        let run = text.as_bytes()[i..].iter().take_while(|b| **b == first).count();
        let before = text[..i].chars().next_back();
        let after = text[i + run..].chars().next();
        let closes = i > from
            && before.is_some_and(|c| !c.is_whitespace() && c != '\\')
            // `snake_case` is one word.
            && (first != b'_' || after.is_none_or(|c| !c.is_alphanumeric()))
            // A single sign does not end at a double one.
            && (sign.len() == 2 || run % 2 == 1);
        if closes {
            return Some(i + run - sign.len());
        }
        at = i + run;
    }
}

/// What begins with a sign: how the text up to it goes on, and where the rest begins.
struct Found<'a> {
    inside: &'a str,
    link: Option<&'a str>,
    mark: Mark,
    next: usize,
}

/// Signs that have no end further on.
#[derive(Default)]
struct Dead {
    signs: [bool; SIGNS.len()],
    code: Vec<usize>,
    link: bool,
    /// An address has a bracket that nothing closes, so that no other one is searched for pairs.
    unpaired: bool,
    /// Where the next text of a link ends, once it was looked for.
    middle: usize,
}

/// Where an address ends that `text` begins with. It may have pairs of brackets of its own, as many
/// names of articles do.
fn address_end(text: &str, dead: &mut Dead) -> Option<usize> {
    let mut from = 0;
    if !dead.unpaired {
        let mut open = 0_usize;
        let end = text.find(|c: char| {
            match c {
                '(' => open += 1,
                ')' if open > 0 => open -= 1,
                _ => return c == ')' || c.is_whitespace(),
            }
            false
        });
        dead.unpaired = end.is_none();
        // Behind a space comes a title.
        from = end.unwrap_or(0);
    }
    text[from..].find(')').map(|i| from + i)
}

/// A link or a picture, which only leaves its text.
fn link_at<'a>(text: &'a str, at: usize, dead: &mut Dead) -> Option<Found<'a>> {
    let picture = text[at..].starts_with("![");
    if dead.link || !(picture || text[at..].starts_with('[')) {
        return None;
    }
    let start = at + if picture { 2 } else { 1 };
    if dead.middle < start {
        let Some(i) = text[start..].find("](") else {
            dead.link = true;
            return None;
        };
        dead.middle = start + i;
    }
    let m = dead.middle;
    let inside = &text[start..m];
    // Then another one begins before this one ends.
    if inside.contains('[') {
        return None;
    }
    let Some(end) = address_end(&text[m + 2..], dead).map(|i| m + 2 + i) else {
        dead.link = true;
        return None;
    };
    let address = text[m + 2..end].split_whitespace().next().unwrap_or("");
    let address = address.trim_matches(['<', '>']);
    let link = (!picture && !address.is_empty()).then_some(address);
    Some(Found { inside, link, mark: Mark::PLAIN, next: end + 1 })
}

/// Bold, leaning or deleted words.
fn words_at<'a>(text: &'a str, at: usize, dead: &mut Dead) -> Option<Found<'a>> {
    let rest = &text[at..];
    let before = text[..at].chars().next_back();
    if rest.starts_with('_') && before.is_some_and(char::is_alphanumeric) {
        return None;
    }
    for (n, (sign, mark)) in SIGNS.iter().enumerate() {
        let start = at + sign.len();
        if dead.signs[n]
            || !rest.starts_with(sign)
            || !text[start..].starts_with(|c: char| !c.is_whitespace())
        {
            continue;
        }
        if let Some(end) = end_of(text, sign, start) {
            let (inside, next) = (&text[start..end], end + sign.len());
            return Some(Found { inside, link: None, mark: *mark, next });
        }
        dead.signs[n] = true;
    }
    None
}

/// Code, and where the text goes on after it.
fn code_at<'a>(rest: &'a str, dead: &mut Dead) -> Option<(&'a str, usize)> {
    let run = rest.len() - rest.trim_start_matches('`').len();
    if dead.code.contains(&run) {
        return None;
    }
    let inside = &rest[run..];
    let mut from = 0;
    while let Some(i) = inside[from..].find('`').map(|i| from + i) {
        let n = inside[i..].len() - inside[i..].trim_start_matches('`').len();
        if n == run {
            let code = &inside[..i];
            // A space on both sides allows code that begins with the sign itself.
            let bare = code.strip_prefix(' ').and_then(|c| c.strip_suffix(' '));
            return Some((bare.filter(|c| !c.is_empty()).unwrap_or(code), 2 * run + i));
        }
        from = i + n;
    }
    // As many lengths as fit in a text are few: each needs a longer text than the last.
    dead.code.push(run);
    None
}

/// An address in pointed brackets, and where the text goes on after it.
fn address_at(rest: &str) -> Option<(&str, usize)> {
    let inside = rest.strip_prefix('<')?;
    if !(inside.starts_with("https://") || inside.starts_with("http://")) {
        return None;
    }
    // It cannot have another bracket. Looking behind that would take long where many of them follow.
    let end = inside.find(|c: char| matches!(c, '<' | '>') || c.is_whitespace())?;
    inside[end..].starts_with('>').then(|| (&inside[..end], end + 2))
}

fn read(text: &str, mark: Mark, link: Option<&str>, depth: usize, out: &mut RichText) {
    let mut dead = Dead::default();
    // Everything before `done` is in `out`.
    let (mut at, mut done) = (0, 0);
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let found = match c {
            '\\' if rest[1..].starts_with(|c: char| c.is_ascii_punctuation()) => {
                plain(out, &text[done..at], mark, link);
                done = at + 1;
                at += 2;
                continue;
            }
            '`' => {
                if let Some((code, len)) = code_at(rest, &mut dead) {
                    plain(out, &text[done..at], mark, link);
                    *out = std::mem::take(out).code(code);
                    at += len;
                    done = at;
                } else {
                    at += rest.len() - rest.trim_start_matches('`').len();
                }
                continue;
            }
            '[' | '!' if link.is_none() && depth < DEEPEST => link_at(text, at, &mut dead),
            '<' if link.is_none() => {
                if let Some((address, len)) = address_at(rest) {
                    plain(out, &text[done..at], mark, link);
                    plain(out, address, mark, Some(address));
                    at += len;
                    done = at;
                    continue;
                }
                None
            }
            '*' | '_' | '~' if depth < DEEPEST => {
                let found = words_at(text, at, &mut dead);
                if found.is_none() {
                    at += rest.len() - rest.trim_start_matches(c).len();
                    continue;
                }
                found
            }
            _ => None,
        };
        if let Some(f) = found {
            plain(out, &text[done..at], mark, link);
            read(f.inside, mark.and(f.mark), f.link.or(link), depth + 1, out);
            at = f.next;
            done = at;
        } else {
            at += c.len_utf8();
        }
    }
    plain(out, &text[done..], mark, link);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_all(text: &str) -> Vec<Block> {
        blocks(&text.lines().collect::<Vec<_>>(), 0)
    }

    fn rich(text: &str) -> RichText {
        RichText::new(text)
    }

    #[test]
    fn words_are_marked() {
        let both = Mark::BOLD.and(Mark::ITALIC);
        assert_eq!(inline("a **b** c"), rich("a ").bold("b").push(" c"));
        assert_eq!(inline("*b*ๆ __c__"), rich("").italic("b").push("ๆ ").bold("c"));
        assert_eq!(inline("***x***"), rich("").marked("x", both));
        assert_eq!(inline("**a *b* c**").text(), "a b c");
        assert_eq!(inline("~~old~~"), rich("").marked("old", Mark::STRIKE));
        assert_eq!(inline("`a*b*` ``c`d``"), rich("").code("a*b*").push(" ").code("c`d"));
    }

    #[test]
    fn brackets_that_are_no_links_do_not_take_long() {
        let n = 300_000;
        let start = std::time::Instant::now();
        for text in ["[".repeat(n) + "](x)", "![".repeat(n) + "](x)", "[[](".repeat(n)] {
            let left = inline(&text).text().len();
            assert!(left + 1 >= n, "{left} of {}", text.len());
        }
        assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    }

    #[test]
    fn addresses_without_an_end_do_not_take_long() {
        let start = std::time::Instant::now();
        let text = "<http://".repeat(125_000);
        assert_eq!(inline(&text).text(), text);
        assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    }

    #[test]
    fn signs_without_a_partner_stay() {
        let texts =
            ["2 * 3 * 4", "snake_case_name", "a ** b", "**", "`", "[a", "[a](b", "* a", "~"];
        for text in texts {
            assert_eq!(inline(text), rich(text), "{text}");
        }
        assert_eq!(inline(r"\*a\* \[b\]").text(), "*a* [b]");
    }

    #[test]
    fn links_have_an_address() {
        let docs = rich("see ")
            .link("the ", "https://a.b")
            .link_marked("docs", "https://a.b", Mark::BOLD)
            .push(".");
        assert_eq!(inline("see [the **docs**](https://a.b \"title\")."), docs);
        assert_eq!(inline("<https://a.b>"), rich("").link("https://a.b", "https://a.b"));
        assert_eq!(inline("<b>"), rich("<b>"));
        assert_eq!(inline("![a cat](cat.png)"), rich("a cat"));
        assert_eq!(inline("[x] [a](b)"), rich("[x] ").link("a", "b"));
    }

    #[test]
    fn lines_become_blocks() {
        let text = "# One #\nfirst\nstill first\n\nline  \nbreak\n\n---\n- a\n  - [x] b\n12. c\n   \
                    more\n> q\n>\n> > r\n```rust\nlet a;\n\n  b\n```\nend";
        let item = |d, b, t| Block::Item(d, b, rich(t));
        let p = |t| Block::Paragraph(rich(t));
        let expected = [
            Block::Heading(1, rich("One")),
            p("first still first"),
            p("line\nbreak"),
            Block::Rule,
            item(0, Bullet::Dot, "a"),
            item(1, Bullet::Task(true), "b"),
            item(0, Bullet::Number("12.".into()), "c more"),
            Block::Quote(vec![p("q"), Block::Quote(vec![p("r")])]),
            Block::Code("let a;\n\n  b".into()),
            p("end"),
        ];
        assert_eq!(read_all(text), expected);
    }

    /// A text that is written letter by letter is read like one that was there at once.
    #[test]
    fn a_text_that_gets_longer_is_read_like_a_new_one() {
        let whole = "# Title\n\nSome **bold\nwords** go on  \nhere\n- one\n  more\n- [x] two\n\n\
            ```rust\nlet a = 1;\n\n# no title\n```\n> quote\n> > in it\n\na | b\nc | d\n- | -\n1 | 2\n\
            \n---\r\n1. first\r\n2) second\r\nงานวันนี้ `code`\n~~~\nopen";
        for step in 1..9 {
            let mut page = Page::default();
            for (n, (end, _)) in whole.char_indices().chain([(whole.len(), ' ')]).enumerate() {
                if n % step == 0 || end == whole.len() {
                    page.update(&whole[..end]);
                    assert_eq!(
                        page.blocks(),
                        read_all(&whole[..end]),
                        "{step}: {:?}",
                        &whole[..end]
                    );
                }
            }
            // Something else, and shorter.
            for text in ["# Title\n\nother\n\n\n\nend", "# Title", "", "x"] {
                page.update(text);
                assert_eq!(page.blocks(), read_all(text), "{text:?}");
            }
        }
        let mut page = Page::default();
        page.update(&"- one\n".repeat(100));
        assert!(page.settled.len() > 90, "most of it is not read again");
    }

    #[test]
    fn a_table_ends_the_text_above_it() {
        let got = read_all("Results:\n| a | b |\n|---|---|\n| 1 | 2 |");
        let rows = vec![vec![rich("a"), rich("b")], vec![rich("1"), rich("2")]];
        assert_eq!(got, [Block::Paragraph(rich("Results:")), Block::Table(rows)]);
    }

    #[test]
    fn tables_are_read() {
        let got = read_all("| a | b |\n|---|:-:|\n| 1 | **2** | 3 |\n| x \\| y |\nend");
        let rows = vec![
            vec![rich("a"), rich("b")],
            vec![rich("1"), rich("").bold("2")],
            vec![rich("x | y")],
        ];
        assert_eq!(got, [Block::Table(rows), Block::Paragraph(rich("end"))]);
        assert_eq!(read_all("a | b"), [Block::Paragraph(rich("a | b"))]);
    }

    #[test]
    fn odd_text_is_read_quickly() {
        let parts = [
            "*a ", "**a ", "_a", "`", "`a``", "[", "[a](", "[a]", "![", "<", "<http://", ">", "> ",
            "- ", "|-", "~~a", "\\", "# ", "กิ*", "*a*", "**a*",
        ];
        for part in parts {
            let start = std::time::Instant::now();
            read_all(&part.repeat(10_000));
            read_all(&format!("{part}\n").repeat(3_000));
            assert!(start.elapsed().as_secs() < 5, "{part:?} took {:?}", start.elapsed());
        }
    }
}
