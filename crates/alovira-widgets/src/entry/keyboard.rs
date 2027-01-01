//! A keyboard on the screen.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Icon, Id, Rect, Response, Sense, Ui, Widget, rect, vec2};

use super::pad::BACKSPACE;
use crate::field::submitted_key;
use crate::press::press;
use crate::util::{Text, changed, medium, offer_hand, one_line};

/// Which letters a [`ScreenKeyboard`] has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KeyLayout {
    /// The letters of English, with digits and signs.
    English,
    /// The letters of Thai, as they are on most keyboards.
    Thai,
}

impl KeyLayout {
    /// Four rows, first without and then with the shift key.
    const fn rows(self) -> [[&'static str; 4]; 2] {
        match self {
            Self::English => [
                ["1234567890-=", "qwertyuiop[]", "asdfghjkl;'", "zxcvbnm,./"],
                ["!@#$%^&*()_+", "QWERTYUIOP{}", "ASDFGHJKL:\"", "ZXCVBNM<>?"],
            ],
            Self::Thai => [
                ["ๅ/-ภถุึคตจขช", "ๆไำพะัีรนยบล", "ฟหกดเ้่าสวง", "ผปแอิืทมใฝ"],
                ["+๑๒๓๔ู฿๕๖๗๘๙", "๐\"ฎฑธํ๊ณฯญฐ,", "ฤฆฏโฌ็๋ษศซ.", "()ฉฮฺ์?ฒฬฦ"],
            ],
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Thai => "ไทย",
        }
    }
}

/// Keys to write a text by touch, for a screen without a keyboard such as in a shop. It only changes the text;
/// show that above it, for example with a [`TextField`](crate::TextField).
///
/// [`ResponseExt::submitted`](crate::ResponseExt::submitted) tells that the key at the end was pressed.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{KeyLayout, ResponseExt, ScreenKeyboard};
///
/// fn name(ui: &mut Ui, name: &mut String) -> bool {
///     let keys = ScreenKeyboard::new("Name", name).layouts(&[KeyLayout::Thai, KeyLayout::English]);
///     ui.add(keys.max_length(40)).submitted(ui)
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct ScreenKeyboard<'a> {
    name: Text<'a>,
    text: &'a mut String,
    layouts: &'a [KeyLayout],
    most: usize,
    width: f32,
    key: f32,
}

#[derive(Clone, Copy, Default)]
struct State {
    shift: bool,
    /// Which of the layouts is shown.
    layout: usize,
    /// When the key that takes letters away does so again while it is held.
    again: f64,
    repeated: bool,
}

/// The large keys around the letters.
#[derive(Clone, Copy, Hash)]
enum Special {
    Shift,
    Remove,
    Layout,
    Space,
    Enter,
}

const SHIFT: Icon = Icon::line("Shift", "M12 4L20 12H16V19H8V12H4Z");
const ENTER: Icon = Icon::line("Enter", "M20 6V13H5M9 9L5 13L9 17");
const GAP: f32 = 6.0;

impl<'a> ScreenKeyboard<'a> {
    /// Keys that write into a text, in English.
    pub fn new(name: impl Into<Text<'a>>, text: &'a mut String) -> Self {
        let layouts = &[KeyLayout::English];
        Self { name: name.into(), text, layouts, most: usize::MAX, width: 760.0, key: 48.0 }
    }

    /// Which letters there are. With more than one, a key goes on to the next.
    pub fn layouts(mut self, layouts: &'a [KeyLayout]) -> Self {
        if !layouts.is_empty() {
            self.layouts = layouts;
        }
        self
    }

    /// Most characters.
    pub fn max_length(mut self, characters: usize) -> Self {
        self.most = characters;
        self
    }

    /// Width of all keys in points, where there is as much room.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(200.0);
        self
    }

    /// Height of a key in points.
    pub fn key_height(mut self, height: f32) -> Self {
        self.key = height.max(24.0);
        self
    }

    fn write(&mut self, c: char) -> bool {
        let fits = self.text.chars().count() < self.most;
        if fits {
            self.text.push(c);
        }
        fits
    }

    /// Shows the rows of letters, and returns the one that was pressed.
    fn show_letters(
        &self,
        ui: &mut Ui,
        id: Id,
        rows: [&str; 4],
        (area, wide, gap): (Rect, f32, f32),
    ) -> Option<char> {
        let mut pressed = None;
        for (row, letters) in rows.iter().enumerate() {
            let count = letters.chars().count() as f32;
            let left = area.min.x + 0.5 * (area.width() - count * (wide + gap) + gap);
            for (i, c) in letters.chars().enumerate() {
                let x = left + i as f32 * (wide + gap);
                let y = area.min.y + row as f32 * (self.key + GAP);
                let place = rect(x, y, wide, self.key);
                let name = c.to_string();
                // A mark that belongs above or below a letter needs one to be seen well.
                let label = if is_mark(c) { format!("\u{25CC}{c}") } else { name.clone() };
                if key(ui, id.with((row, i)), place, false, (None, &label, &name)).clicked {
                    pressed = Some(c);
                }
            }
        }
        pressed
    }

    /// Shows the key that takes the last letter away, again and again while it is held. Returns whether it
    /// did.
    fn show_remove(&mut self, ui: &mut Ui, id: Id, place: Rect, s: &mut State) -> bool {
        /// Seconds until a held key begins again, and from then on.
        const AGAIN: (f64, f64) = (0.5, 0.07);
        let name = ui.ctx.theme.words.remove;
        let r = ui.enabled(!self.text.is_empty(), |ui| {
            key(ui, id, place, false, (Some(BACKSPACE), "", name))
        });
        let time = ui.ctx.time();
        if r.pressed || !(r.held || r.clicked) {
            (s.again, s.repeated) = (time + AGAIN.0, false);
        }
        let again = r.held && time >= s.again;
        if again {
            (s.again, s.repeated) = (time + AGAIN.1, true);
        }
        if r.held {
            ui.ctx.request_repaint();
        }
        // Letting go of a key that was held takes no more away.
        (again || (r.clicked && !s.repeated)) && self.text.pop().is_some()
    }
}

/// Whether a sign of Thai lies above or below the letter before it.
const fn is_mark(c: char) -> bool {
    matches!(c, '\u{E31}' | '\u{E34}'..='\u{E3A}' | '\u{E47}'..='\u{E4E}')
}

/// A key with its label. `held` one is one that stays down.
fn key(
    ui: &mut Ui,
    id: Id,
    place: Rect,
    held: bool,
    (icon, label, name): (Option<Icon>, &str, &str),
) -> Response {
    let r = ui.interact(id, place, Sense::Click);
    offer_hand(ui, &r);
    let p = press(ui, &r, 1.0);
    let (s, accent) = (ui.surface, ui.ctx.theme.accent);
    let corners = ui.ctx.theme.corners(9.0, place.size());
    let (fill, ink) = if held {
        (accent, accent.contrasting())
    } else {
        (s.fill().fade(1.0 + p.hover), s.text())
    };
    ui.painter().fill(p.rect, corners, fill);
    if let Some(icon) = icon {
        ui.painter().icon(p.rect.center(), 19.0 * p.scale, icon, ink);
    } else {
        let size = (0.42 * place.height()).clamp(12.0, 22.0);
        let text = one_line(ui, label, &medium(size), place.width() - 4.0);
        ui.painter().text_centered(p.rect, &text, ink, p.scale);
    }
    ui.focus_ring(id, place, corners);
    ui.describe(|| AccessNode::new(id, Role::Button, place, name));
    r
}

impl Widget for ScreenKeyboard<'_> {
    /// The response tells whether the text changed.
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("keyboard", &*self.name));
        let mut s: State = ui.ctx.get(id);
        let width = self.width.min(ui.available_width()).max(1.0);
        let r = ui.allocate_response(id, vec2(width, 5.0 * self.key + 4.0 * GAP), Sense::Hover);
        ui.describe(|| AccessNode::new(id, Role::Group, r.rect, &*self.name));
        let area = r.rect;
        let at = s.layout % self.layouts.len();
        let layout = self.layouts[at];
        let rows = layout.rows()[usize::from(s.shift)];
        // On a narrow screen the gaps get smaller too.
        let gap = GAP.min(0.01 * width);
        // The widest row fills the width, and the others have keys of the same size.
        let wide = (width + gap) / 12.0 - gap;
        let mut edited = false;
        if let Some(c) = self.show_letters(ui, id, rows, (area, wide, gap)) {
            edited |= self.write(c);
            s.shift = false;
        }
        let y = area.min.y + 4.0 * (self.key + GAP);
        let several = self.layouts.len() > 1;
        // Widths in keys. All together are twelve.
        let language = if several { 1.6 } else { 0.0 };
        let keys = [
            (Special::Shift, 1.6),
            (Special::Layout, language),
            (Special::Space, 12.0 - 1.6 - language - 1.6 - 2.0),
            (Special::Remove, 1.6),
            (Special::Enter, 2.0),
        ];
        let words = ui.ctx.theme.words;
        let mut x = area.min.x;
        let mut sent = false;
        for (special, count) in keys.into_iter().filter(|k| k.1 > 0.0) {
            let place = rect(x, y, count * (wide + gap) - gap, self.key);
            x += count * (wide + gap);
            let id = id.with(special);
            match special {
                Special::Shift => {
                    if key(ui, id, place, s.shift, (Some(SHIFT), "", words.shift)).clicked {
                        s.shift = !s.shift;
                    }
                }
                Special::Layout => {
                    let next = self.layouts[(at + 1) % self.layouts.len()].name();
                    if key(ui, id, place, false, (None, next, next)).clicked {
                        (s.layout, s.shift) = (at + 1, false);
                    }
                }
                Special::Space => {
                    if key(ui, id, place, false, (None, layout.name(), words.space)).clicked {
                        edited |= self.write(' ');
                    }
                }
                Special::Remove => {
                    edited |= self.show_remove(ui, id, place, &mut s);
                }
                Special::Enter => {
                    sent = key(ui, id, place, true, (Some(ENTER), "", words.enter)).clicked;
                }
            }
        }
        if sent {
            let frame = ui.ctx.frame();
            ui.ctx.set(submitted_key(id), frame);
        }
        ui.ctx.set(id, s);
        changed(r, edited)
    }
}

#[cfg(test)]
mod tests {
    use super::KeyLayout;

    #[test]
    fn every_letter_has_one_key() {
        for layout in [KeyLayout::English, KeyLayout::Thai] {
            let all: Vec<char> = layout.rows().concat().iter().flat_map(|r| r.chars()).collect();
            let mut once = all.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), all.len(), "{layout:?}");
            for [a, b] in [0, 1, 2, 3].map(|i| layout.rows().map(|r| r[i].chars().count())) {
                assert!(a == b && a <= 12, "{layout:?}");
            }
        }
        let thai: String = KeyLayout::Thai.rows().concat().concat();
        // All letters, vowels and marks, besides the two that nobody writes any more.
        for c in ('ก'..='ฺ').chain('เ'..='๙').filter(|c| !"ฃฅ๎ํ๏".contains(*c)) {
            assert!(thai.contains(c), "{c}");
        }
        let english: String = KeyLayout::English.rows().concat().concat();
        assert!(('a'..='z').chain('A'..='Z').chain('0'..='9').all(|c| english.contains(c)));
        assert!("@._-+".chars().all(|c| english.contains(c)), "for an address");
    }
}
