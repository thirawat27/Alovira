//! Long texts that are laid out again after an edit, without the paragraphs that stayed the same.

use std::sync::{Arc, Weak};

use super::cache::{Cached, LayoutLook};
use super::layout::TextLayout;
use super::{TextAlign, TextEngine, TextStyle};

/// Bytes of the paragraphs that two texts have in common at their start and at their end. Both
/// parts are whole paragraphs, with the line break before and the one after them left intact.
fn same_paragraphs(a: &str, b: &str) -> (usize, usize) {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let head = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let head = b[..head].iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
    let ends = a[head..].iter().rev().zip(b[head..].iter().rev());
    let tail = ends.take_while(|(a, b)| a == b).count();
    let start = b.len() - tail;
    (head, b[start..].iter().position(|c| *c == b'\n').map_or(0, |i| tail - i - 1))
}

/// A layout of several lines that was made lately. When its text is edited, the new layout takes
/// over all paragraphs that stayed the same.
pub(super) struct Long {
    pub(super) layout: Weak<TextLayout>,
    pub(super) style: TextStyle,
    pub(super) width: Option<f32>,
    pub(super) mirrored: bool,
}

impl TextEngine {
    /// Most long texts that are watched for edits.
    pub(super) const MOST_LONG: usize = 8;

    /// Whether a text is long enough to look for an earlier state of it, and only has line
    /// breaks that are one byte long. The lines of an aligned one may depend on each other.
    pub(super) fn can_be_edited(text: &str, style: &TextStyle) -> bool {
        style.max_lines == 0
            && style.align == TextAlign::Start
            && text.len() >= 256
            && text.contains('\n')
            && !text.contains('\r')
    }

    /// Lays out a text that differs little from one that was laid out before. Only paragraphs
    /// that changed are shaped. The old layout is forgotten unless it is still shown, because
    /// typing would leave one behind with every key.
    pub(super) fn shape_edited(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
    ) -> Option<TextLayout> {
        if !Self::can_be_edited(text, style) {
            return None;
        }
        self.long.retain(|l| l.layout.strong_count() > 0);
        let (at, old, (head, tail)) = self.long.iter().enumerate().rev().find_map(|(i, l)| {
            let alike = l.style == *style && l.width == width && l.mirrored == self.mirrored;
            let old = l.layout.upgrade().filter(|_| alike)?;
            let same = same_paragraphs(&old.text, text);
            (2 * (same.0 + same.1) >= text.len().max(old.text.len())).then_some((i, old, same))
        })?;
        let end = text.len() - tail;
        // With something after it, the last line break does not open another line.
        let middle = &text[head..if tail > 0 { end - 1 } else { end }];
        let middle = self.shape(middle, &[], style, width);

        let mut out = TextLayout::empty(text);
        out.lines.reserve(old.lines.len() + middle.lines.len());
        out.glyphs.reserve(old.glyphs.len() + middle.glyphs.len());
        let old_end = old.text.len() - tail;
        let first = old.lines.partition_point(|l| l.start < head);
        out.add_lines(&old, 0..first, |i| i);
        out.add_lines(&middle, 0..middle.lines.len(), |i| i + head);
        if tail > 0 {
            let last = old.lines.partition_point(|l| l.start < old_end);
            out.add_lines(&old, last..old.lines.len(), |i| i - old_end + end);
        }

        if self.mirrored {
            out.align(style.align, width, true);
        }

        let key = LayoutLook::new(style, width, self.mirrored).key(&old.text, &[]);
        let unused = |c: &Cached| Arc::ptr_eq(&c.layout, &old) && c.used != self.frame;
        if self.cache.get(&key).is_some_and(unused) {
            self.cache.remove(&key);
            self.kept = self.kept.saturating_sub(old.bytes());
            self.long.remove(at);
        }
        Some(out)
    }
}
