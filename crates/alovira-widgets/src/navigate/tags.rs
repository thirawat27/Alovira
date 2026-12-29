//! A field that turns what is typed into tags.

use alovira_core::input::Key;
use alovira_core::{Id, Rect, Response, Ui, Vec2, Widget, vec2};

use crate::ResponseExt;
use crate::field::TextField;
use crate::status::Chip;
use crate::util::Text;

/// A field for several short texts. Enter or a comma ends one, and Backspace in the empty field
/// removes the last one.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::TagField;
///
/// fn tags(ui: &mut Ui, tags: &mut Vec<String>) {
///     ui.add(TagField::new("Add a tag", tags));
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct TagField<'a> {
    hint: Text<'a>,
    tags: &'a mut Vec<String>,
    most: usize,
    width: Option<f32>,
}

#[derive(Clone, Default)]
pub(super) struct Draft {
    text: String,
    field: Option<Id>,
}

impl<'a> TagField<'a> {
    /// A field with a hint that shows while nothing is typed.
    pub fn new(hint: impl Into<Text<'a>>, tags: &'a mut Vec<String>) -> Self {
        Self { hint: hint.into(), tags, most: usize::MAX, width: None }
    }

    /// Takes no more tags than this. The field goes away while there are as many.
    pub fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Width in points. Otherwise it fills the space.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Adds a text, unless it is empty or there already.
    fn push(&mut self, text: &str) {
        let text = text.trim();
        let free = self.tags.len() < self.most;
        if free && !text.is_empty() && !self.tags.iter().any(|t| t == text) {
            self.tags.push(text.into());
        }
    }
}

/// Space between tags, and between their lines.
const GAP: f32 = 6.0;

impl TagField<'_> {
    /// Makes tags of what was typed up to the last comma, or of all of it once that is `sent`.
    /// Returns whether it did.
    fn take_typed(&mut self, typed: &mut String, sent: bool) -> bool {
        if sent {
            self.push(&std::mem::take(typed));
            return true;
        }
        if !typed.contains(',') {
            return false;
        }
        // What follows the last comma is still being typed.
        let text = std::mem::take(typed);
        let mut parts = text.rsplitn(2, ',');
        *typed = parts.next().unwrap_or_default().trim_start().into();
        parts.next().unwrap_or_default().split(',').for_each(|t| self.push(t));
        true
    }

    /// Shows the tags. Returns where the next thing goes, counted from the start, and the tag that
    /// is to go away.
    fn show_tags(&self, ui: &mut Ui, id: Id, room: f32) -> (Vec2, Option<usize>) {
        let (start, line) = (ui.cursor(), ui.ctx.theme.control_height);
        let (mut at, mut removed) = (Vec2::ZERO, None);
        for (i, tag) in self.tags.iter().enumerate() {
            let chip = Chip::new(tag.as_str()).removable();
            let size = chip.size(ui).min(vec2(room, line));
            if at.x > 0.0 && at.x + size.x > room {
                at = vec2(0.0, at.y + line + GAP);
            }
            let y = 0.5 * (line - size.y);
            let place = Rect::from_min_size(start + at + vec2(0.0, y), size);
            if ui.at(id.with(tag), place, |ui| ui.add(chip)).inner.changed {
                removed = Some(i);
            }
            at.x += size.x + GAP;
        }
        (at, removed)
    }
}

impl Widget for TagField<'_> {
    /// The response is the one of the field, and `changed` tells that the tags changed.
    fn show(mut self, ui: &mut Ui) -> Response {
        const LEAST: f32 = 150.0;
        let id = ui.name(("tags", &*self.hint));
        let mut draft: Draft = ui.ctx.take(id).unwrap_or_default();
        let before = self.tags.len();
        let writes = draft.field.is_some() && ui.ctx.focus() == draft.field;
        let mut removed = None;
        if writes
            && draft.text.is_empty()
            && ui.ctx.input.composition.is_empty()
            && ui.ctx.input.take_key(Key::Backspace)
        {
            removed = before.checked_sub(1);
        }

        let room = self.width.unwrap_or(ui.available_width());
        let (start, line) = (ui.cursor(), ui.ctx.theme.control_height);
        let (mut at, clicked) = self.show_tags(ui, id, room);
        removed = clicked.or(removed);
        if at.x > 0.0 && at.x + LEAST > room {
            at = vec2(0.0, at.y + line + GAP);
        }
        let place = Rect::from_min_size(start + at, vec2(room - at.x, line));
        let mut r = if before < self.most {
            let field = TextField::new(&*self.hint, &mut draft.text);
            let field = field.width(place.width().min(260.0));
            ui.at(id.with("field"), place, |ui| ui.add(field)).inner
        } else {
            draft.text.clear();
            Response::idle(id, place)
        };
        ui.allocate(vec2(room, at.y + line));
        draft.field = Some(r.id);

        if let Some(i) = removed {
            self.tags.remove(i);
        }
        let added = self.take_typed(&mut draft.text, r.submitted(ui));
        r.changed = self.tags.len() != before || removed.is_some();
        if added || r.changed {
            ui.ctx.request_repaint();
        }
        ui.ctx.set(id, draft);
        r
    }
}
