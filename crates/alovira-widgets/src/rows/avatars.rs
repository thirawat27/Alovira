//! Avatars that lie on each other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Corners, Response, Sense, Ui, Widget, rect, vec2};

use crate::status::{Avatar, paper};
use crate::util::{one_line, semibold};

/// Pictures of several people that overlap, and how many more there are.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{Avatar, AvatarGroup};
///
/// fn guests(ui: &mut Ui, guests: &[String]) {
///     ui.add(AvatarGroup::new(guests.iter().map(Avatar::new)).most(6).diameter(28.0));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct AvatarGroup<'a> {
    avatars: Vec<Avatar<'a>>,
    most: usize,
    diameter: f32,
}

impl<'a> AvatarGroup<'a> {
    /// These people, of whom the first ones are shown.
    pub fn new(avatars: impl IntoIterator<Item = Avatar<'a>>) -> Self {
        Self { avatars: avatars.into_iter().collect(), most: 4, diameter: 32.0 }
    }

    /// How many are shown at most. The others are a number.
    pub fn most(mut self, most: usize) -> Self {
        self.most = most.max(1);
        self
    }

    /// Diameter of all of them in points, instead of their own.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(12.0);
        self
    }
}

impl Widget for AvatarGroup<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        /// Part of one that the next one leaves free, so that its letters can be read.
        const FREE: f32 = 0.84;
        /// Width of the gap that each one cuts out of the one before.
        const GAP: f32 = 2.0;
        let id = ui.name("avatar group");
        let d = self.diameter;
        let shown = self.avatars.len().min(self.most);
        let others = self.avatars.len() - shown;
        let circles = shown + usize::from(others > 0);
        let width = if circles > 0 { d + d * FREE * (circles - 1) as f32 } else { 0.0 };
        let r = ui.allocate_response(id, vec2(width, d), Sense::Hover);
        let (s, paper) = (ui.surface, paper(ui));
        for i in 0..circles {
            let place = rect(r.rect.min.x + d * FREE * i as f32, r.rect.min.y, d, d);
            if i > 0 {
                ui.painter().fill(place.expand(GAP), Corners::Capsule, paper);
            }
            // Behind the last one comes the number.
            if let Some(avatar) = self.avatars.get(i).filter(|_| i < shown) {
                avatar.draw(ui, place);
                continue;
            }
            let number = one_line(ui, &format!("+{others}"), &semibold(0.34 * d), d - 4.0);
            let mut painter = ui.painter();
            painter.fill(place, Corners::Capsule, s.strong_fill());
            painter.text_centered(place, &number, s.text(), 1.0);
        }
        ui.describe(|| {
            let names: Vec<&str> = self.avatars.iter().map(Avatar::name).collect();
            AccessNode::new(id, Role::Image, r.rect, names.join(", "))
        });
        r
    }
}
