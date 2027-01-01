//! A field that takes a shortcut of the keyboard.

use std::fmt;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::{Key, Modifiers};
use alovira_core::{Part, Response, Sense, Ui, Widget, vec2};

use crate::field::field_surface;
use crate::util::{Text, fade, medium, offer_hand, one_line, usual_width};

/// Keys that do something when they are pressed together.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_core::input::Key;
/// use alovira_widgets::Shortcut;
///
/// const SAVE: Shortcut = Shortcut::command(Key::Char('s'));
///
/// fn page(ui: &mut Ui) {
///     if SAVE.is_pressed(ui) {
///         // Write the file.
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Shortcut {
    /// The key that is pressed last.
    pub key: Key,
    /// The keys that are held.
    pub modifiers: Modifiers,
}

impl Shortcut {
    /// These keys together.
    pub const fn new(modifiers: Modifiers, key: Key) -> Self {
        Self { key, modifiers }
    }

    /// Control and a key, or Command and a key on macOS.
    pub const fn command(key: Key) -> Self {
        let mac = cfg!(target_os = "macos");
        Self { key, modifiers: Modifiers { shift: false, ctrl: !mac, alt: false, command: true } }
    }

    /// Takes a press of these keys. A field of text that has the focus takes them first.
    pub fn is_pressed(&self, ui: &mut Ui) -> bool {
        let usable = ui.is_enabled() && ui.ctx.has_keyboard();
        usable && self.is_held(ui.ctx.input.modifiers) && ui.ctx.input.take_key(self.key)
    }

    /// Whether exactly these keys are held. Control is the command key, but not on macOS.
    fn is_held(&self, held: Modifiers) -> bool {
        let own = |m: Modifiers| m.ctrl && (cfg!(target_os = "macos") || !m.command);
        let sides = |m: Modifiers| (m.command, m.alt, m.shift, own(m));
        sides(held) == sides(self.modifiers)
    }

    /// Letters alone are for writing.
    fn is_usable(&self) -> bool {
        let m = self.modifiers;
        let writes = matches!(self.key, Key::Char(_) | Key::Space | Key::Enter);
        !writes || m.ctrl || m.alt || m.command
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (m, mac) = (self.modifiers, cfg!(target_os = "macos"));
        let held = [
            (m.command && mac, "Cmd"),
            (m.ctrl || (m.command && !mac), "Ctrl"),
            (m.alt, if mac { "Option" } else { "Alt" }),
            (m.shift, "Shift"),
        ];
        for (_, name) in held.iter().filter(|(on, _)| *on) {
            write!(f, "{name}+")?;
        }
        match self.key {
            Key::Char(c) => write!(f, "{}", c.to_uppercase()),
            Key::PageUp => write!(f, "Page Up"),
            Key::PageDown => write!(f, "Page Down"),
            Key::F(n) => write!(f, "F{n}"),
            Key::PlayPause => write!(f, "Play/Pause"),
            Key::NextTrack => write!(f, "Next Track"),
            Key::PreviousTrack => write!(f, "Previous Track"),
            key => write!(f, "{key:?}"),
        }
    }
}

/// A field that takes the next keys that are pressed as a shortcut. The backspace key takes the shortcut
/// away, and Escape leaves it as it was.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Shortcut, ShortcutField};
///
/// fn keys(ui: &mut Ui, search: &mut Option<Shortcut>) {
///     ui.add(ShortcutField::new("Search", search));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct ShortcutField<'a> {
    name: Text<'a>,
    value: &'a mut Option<Shortcut>,
    width: Option<f32>,
}

impl<'a> ShortcutField<'a> {
    /// A field for a shortcut. The name is what a screen reader says.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut Option<Shortcut>) -> Self {
        Self { name: name.into(), value, width: None }
    }

    /// Width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Takes the keys while the field listens. Returns whether it goes on to do so.
    fn listen(&mut self, ui: &mut Ui) -> bool {
        let modifiers = ui.ctx.input.modifiers;
        for key in ui.ctx.input.take_keys() {
            let pressed = Shortcut::new(modifiers, key);
            match key {
                Key::Escape => return false,
                Key::Backspace | Key::Delete if modifiers == Modifiers::default() => {
                    *self.value = None;
                    return false;
                }
                _ if pressed.is_usable() => {
                    *self.value = Some(pressed);
                    return false;
                }
                _ => {}
            }
        }
        true
    }
}

impl Widget for ShortcutField<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("shortcut", &*self.name));
        let width = self.width.unwrap_or(usual_width(ui, 120.0).min(220.0));
        let mut r = ui.allocate_response(id, vec2(width, 36.0), Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let before = *self.value;
        let mut listens: bool = ui.ctx.get(id);
        if listens {
            listens = r.focused && ui.is_enabled() && self.listen(ui);
        } else if r.clicked {
            listens = true;
            ui.ctx.set_focus(Some(id));
        }
        ui.ctx.set(id, listens);
        r.changed = *self.value != before;

        let corners = ui.ctx.theme.corners_of(Part::Field, 10.0, r.rect.size());
        let hover = fade(ui.ctx, id.with("hover"), r.hovered || listens);
        let s = field_surface(ui, id, r.rect, corners, hover, true);
        if listens {
            let accent = ui.ctx.theme.accent;
            ui.painter().stroke(r.rect, corners, 2.0, accent.alpha(0.55));
        } else {
            ui.focus_ring(id, r.rect, corners);
        }
        let words = ui.ctx.theme.words;
        let said = self.value.map(|v| v.to_string());
        let (text, ink) = match (&said, listens) {
            (_, true) => (words.press_keys, s.secondary()),
            (Some(text), false) => (text.as_str(), s.text()),
            (None, false) => (words.no_shortcut, s.tertiary()),
        };
        let layout = one_line(ui, text, &medium(13.5), width - 24.0);
        ui.painter().text_centered(r.rect, &layout, ink, 1.0);
        ui.describe(|| AccessNode::new(id, Role::Button, r.rect, &*self.name).value(text));
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_have_names() {
        let shift = Modifiers { shift: true, ..Modifiers::default() };
        assert_eq!(Shortcut::new(shift, Key::PageDown).to_string(), "Shift+Page Down");
        assert_eq!(Shortcut::new(shift, Key::F(5)).to_string(), "Shift+F5");
        assert_eq!(Shortcut::new(Modifiers::default(), Key::Delete).to_string(), "Delete");
        let save = Shortcut::command(Key::Char('s'));
        let name = if cfg!(target_os = "macos") { "Cmd+S" } else { "Ctrl+S" };
        assert_eq!(save.to_string(), name);
        assert!(save.is_usable() && !Shortcut::new(shift, Key::Char('s')).is_usable());
    }
}
