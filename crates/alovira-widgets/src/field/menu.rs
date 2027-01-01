//! What a finger that rests on a field can do with the text, where there is no key for it.

use alovira_core::context::Command;
use alovira_core::{Icon, Id, Rect, Response, Ui, Vec2, Widget, vec2};

use super::{Form, State, TextField};
use crate::popup::{MenuItem, popup_beside};
use crate::util::with;

/// Room around the finger, so that the menu is not below it.
const FINGER: Vec2 = vec2(44.0, 44.0);

fn menu_of(field: Id) -> Id {
    field.with("menu")
}

/// The field keeps the focus, and with it the keyboard of the phone, while its menu is open.
pub(super) fn keep_focus(ui: &mut Ui, field: Id) {
    if ui.ctx.is_open(menu_of(field)) && ui.ctx.focus().is_none() {
        ui.ctx.set_focus(Some(field));
    }
}

impl TextField<'_> {
    /// Opens the menu where a finger rested, and does what is chosen there.
    pub(super) fn finger_menu(&mut self, ui: &mut Ui, s: &mut State, r: &Response, form: &Form) {
        let id = menu_of(r.id);
        let place = id.with("place");
        let edits = !self.read_only;
        if r.secondary_clicked && ui.ctx.has_finger() && (edits || !self.text.is_empty()) {
            let at = r.pointer.unwrap_or(r.rect.center());
            if s.editor.selection().is_empty() {
                let press = with(*r, |r| (r.pressed, r.double_clicked) = (true, false));
                self.point(ui, s, &press, form);
            }
            ui.ctx.set_focus(Some(r.id));
            ui.ctx.set(place, at);
            ui.ctx.set_open(id, true);
        }
        // The program may have a menu of its own for the field.
        if ui.ctx.is_open(r.id.with("context menu")) {
            ui.ctx.set_open(id, false);
        }
        let Some(at) = ui.ctx.try_get::<Vec2>(place) else { return };

        let words = ui.ctx.theme.words;
        let chosen = s.editor.selection();
        let copies = !chosen.is_empty() && !self.password;
        let all = chosen.len() == self.text.len();
        let anchor = Rect::from_center_size(at, FINGER);
        let wanted = popup_beside(ui, id, anchor, 190.0, |ui| {
            let mut wanted = None;
            let mut item = |ui: &mut Ui, on: bool, item: MenuItem<'_>, key| {
                if on && item.show(ui).clicked {
                    wanted = Some(key);
                }
            };
            item(ui, copies && edits, MenuItem::new(words.cut).icon(Icon::Cut), 'x');
            item(ui, copies, MenuItem::new(words.copy).icon(Icon::Copy), 'c');
            item(ui, edits, MenuItem::new(words.paste).icon(Icon::Paste), 'v');
            item(ui, !all, MenuItem::new(words.select_all).keep_open(), 'a');
            wanted
        });
        let Some(key) = wanted.flatten() else { return };
        if key == 'v' {
            // It comes with one of the next frames, to what has the focus then.
            ui.ctx.command(Command::Paste);
        } else {
            self.shortcut(ui, s, key);
        }
        ui.ctx.set_focus(Some(r.id));
        s.active = ui.ctx.time();
        ui.ctx.request_repaint();
    }
}
