//! Small things that tell what something is and how it is doing.

use std::f32::consts::TAU;

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Corners, Icon, Id, ImageId, Rect, Response, Sense, Theme, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::Button;
use crate::numbers::{Asked, arrows};
use crate::press::press;
use crate::util::{Text, fade, medium, offer_hand, one_line, readable, room, semibold};
use crate::window::corner_button;

/// A short word or number on a small plate, such as a state or how many are new.
#[derive(Clone, Debug)]
#[must_use = "a badge only appears with `ui.add`"]
pub struct Badge<'a> {
    text: Text<'a>,
    tint: Option<Color>,
    icon: Option<Icon>,
    solid: bool,
}

impl<'a> Badge<'a> {
    /// A badge with a text.
    pub fn new(text: impl Into<Text<'a>>) -> Self {
        Self { text: text.into(), tint: None, icon: None, solid: false }
    }

    /// Color of the plate.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Puts an icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Fills the plate with the whole color, for something that needs attention.
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
}

impl Widget for Badge<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("badge", &*self.text));
        let icon = if self.icon.is_some() { 15.0 } else { 0.0 };
        let room = room(ui) - icon - 16.0;
        let text = one_line(ui, &self.text, &semibold(11.5), room);
        let r = ui.allocate_response(
            id,
            vec2((text.size.x + icon + 16.0).max(20.0), 20.0),
            Sense::Hover,
        );
        let accent = ui.ctx.theme.accent;
        let (fill, ink) = match (self.solid, self.tint) {
            (true, tint) => {
                let tint = tint.unwrap_or(accent);
                (tint, tint.contrasting())
            }
            (false, Some(tint)) => (tint.alpha(0.2), readable(ui, tint)),
            (false, None) => (ui.surface.fill(), ui.surface.text()),
        };
        let left = r.rect.center().x - 0.5 * (text.size.x + icon);
        let y = r.rect.center().y;
        let mut painter = ui.painter();
        painter.fill(r.rect, Corners::Capsule, fill);
        if let Some(i) = self.icon {
            painter.icon(vec2(left + 5.5, y), 12.0, i, ink);
        }
        painter.text(vec2(left + icon, y - text.size.y * 0.5), &text, ink);
        ui.describe(|| AccessNode::new(id, Role::Label, r.rect, self.text));
        r
    }
}

/// A small label to click on, such as a filter that is on or off, or a tag that can be removed.
#[derive(Clone, Debug)]
#[must_use = "a chip only appears with `ui.add`"]
pub struct Chip<'a> {
    label: Text<'a>,
    icon: Option<Icon>,
    selected: Option<bool>,
    removable: bool,
    tint: Option<Color>,
}

impl<'a> Chip<'a> {
    const HEIGHT: f32 = 28.0;

    /// A chip with a label.
    pub fn new(label: impl Into<Text<'a>>) -> Self {
        Self { label: label.into(), icon: None, selected: None, removable: false, tint: None }
    }

    /// Puts an icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows whether it is on.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = Some(on);
        self
    }

    /// Adds a cross that removes it. The program does that when the response has `changed`.
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Color while it is on, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Its size, for placing several of them.
    pub(crate) fn size(&self, ui: &mut Ui) -> Vec2 {
        let text = ui.layout_text(&self.label, &medium(13.0), None).size.x;
        let icon = if self.icon.is_some() { 20.0 } else { 0.0 };
        vec2(text + icon + if self.removable { 38.0 } else { 24.0 }, Self::HEIGHT)
    }
}

impl Widget for Chip<'_> {
    /// `clicked` tells that the chip was clicked, `changed` that its cross was.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("chip", &*self.label));
        let size = self.size(ui);
        let size = size.min(vec2(room(ui), size.y));
        let mut r = ui.allocate_response(id, size, Sense::Click);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let on = fade(ui.ctx, id.with("on"), self.selected == Some(true));
        let p = press(ui, &r, 0.5);
        let (s, accent) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.accent));
        let fill = s.fill().fade(1.0 + 0.7 * p.hover).lerp(accent, on);
        let ink = s.text().lerp(accent.contrasting(), on);
        let (left, y) = (p.rect.min.x + 12.0, p.rect.center().y);
        let icon = if self.icon.is_some() { 20.0 } else { 0.0 };
        let cross = if self.removable { 26.0 } else { 12.0 };
        let room = p.rect.width() - 12.0 - icon - cross;
        let label = one_line(ui, &self.label, &medium(13.0), room);
        let mut painter = ui.painter();
        painter.fill(p.rect, Corners::Capsule, fill);
        if let Some(i) = self.icon {
            painter.icon(vec2(left + 7.0, y), 15.0, i, ink);
        }
        painter.text(vec2(left + icon, y - label.size.y * 0.5), &label, ink);
        ui.focus_ring(id, r.rect, Corners::Capsule);
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Button, r.rect, self.label.to_string());
            match self.selected {
                Some(on) => node.toggled(on),
                None => node,
            }
        });
        if self.removable {
            let at = Rect::from_center_size(vec2(r.rect.max.x - 14.0, y), Vec2::splat(24.0));
            let c = ui.interact(id.with("remove"), at, Sense::Click);
            let seen = fade(ui.ctx, c.id, c.hovered);
            ui.painter().icon(at.center(), 11.0, Icon::Close, ink.fade(0.6 + 0.4 * seen));
            let name = format!("{} {}", ui.ctx.theme.words.remove, self.label);
            ui.describe(|| AccessNode::new(c.id, Role::Button, at, name));
            let cocoa = cfg!(target_os = "macos")
                && ui.ctx.input.modifiers.ctrl
                && !ui.ctx.input.modifiers.command;
            let key = r.focused && {
                let input = &mut ui.ctx.input;
                let cocoa_key =
                    cocoa && (input.take_key(Key::Char('h')) || input.take_key(Key::Char('d')));
                input.take_key(Key::Delete) || input.take_key(Key::Backspace) || cocoa_key
            };
            r.changed = c.clicked || key;
        }
        r
    }
}

/// A picture of a person, round as long as nothing else is asked for, or their initials.
#[derive(Clone, Debug)]
#[must_use = "an avatar only appears with `ui.add`"]
pub struct Avatar<'a> {
    name: Text<'a>,
    image: Option<ImageId>,
    diameter: f32,
    corners: Corners,
    tint: Option<Color>,
    status: Option<Color>,
}

impl<'a> Avatar<'a> {
    /// The avatar of a person or a group. The color depends on the name.
    pub fn new(name: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            image: None,
            diameter: 36.0,
            corners: Corners::Capsule,
            tint: None,
            status: None,
        }
    }

    /// Shows a picture instead of initials.
    pub fn image(mut self, image: ImageId) -> Self {
        self.image = Some(image);
        self
    }

    /// Size in points.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter.max(12.0);
        self
    }

    /// Corners of a picture that is not round, such as the one of a team.
    pub fn corners(mut self, corners: impl Into<Corners>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Color behind the initials.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Adds a dot, such as a green one for somebody who is there.
    pub fn status(mut self, color: Color) -> Self {
        self.status = Some(color);
        self
    }
}

/// First letters of the first and the last word.
fn initials(name: &str) -> String {
    // Thai writes some vowels before the consonant that a word begins with.
    let first = |w: &str| {
        let mut letters = w.chars().filter(|c| c.is_alphanumeric());
        letters.find(|c| !('\u{E40}'..='\u{E44}').contains(c))
    };
    let mut words = name.split_whitespace().filter_map(first);
    let start = words.next();
    start.into_iter().chain(words.next_back()).flat_map(char::to_uppercase).collect()
}

impl Avatar<'_> {
    const COLORS: [Color; 8] = [
        Color::BLUE,
        Color::INDIGO,
        Color::PURPLE,
        Color::PINK,
        Color::ORANGE,
        Color::BROWN,
        Color::TEAL,
        Color::GREEN,
    ];

    /// Whose it is.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The color behind the letters, which is always the same for a name. It is dark enough for
    /// white ones.
    fn color(&self) -> Color {
        let sum: usize = self.name.bytes().map(usize::from).sum();
        let usual = Self::COLORS[sum % Self::COLORS.len()];
        self.tint.unwrap_or(usual.lerp(Color::BLACK, 0.28))
    }

    /// Draws it into a square of any size.
    pub(crate) fn draw(&self, ui: &mut Ui, place: Rect) {
        let d = place.width();
        if let Some(image) = self.image {
            ui.painter().image(place, self.corners, image);
        } else {
            let text = ui.layout_text(&initials(&self.name), &semibold(0.38 * d), None);
            let color = self.color();
            let mut painter = ui.painter();
            painter.fill(place, self.corners, color);
            painter.text_centered(place, &text, color.contrasting(), 1.0);
        }
        if let Some(status) = self.status {
            let center = place.center() + Vec2::splat(0.35 * d);
            let dot = Rect::from_center_size(center, Vec2::splat(0.3 * d));
            let paper = paper(ui);
            let mut painter = ui.painter();
            painter.fill(dot.expand(0.05 * d), Corners::Capsule, paper);
            painter.fill(dot, Corners::Capsule, status);
        }
    }
}

/// What seems to be behind everything, for a gap around something that lies on a picture.
pub(crate) fn paper(ui: &Ui) -> Color {
    if ui.surface.darkness > 0.5 { Color::gray(0.12) } else { Color::WHITE }
}

impl Widget for Avatar<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("avatar", &*self.name));
        let r = ui.allocate_response(id, Vec2::splat(self.diameter), Sense::Hover);
        self.draw(ui, r.rect);
        ui.describe(|| AccessNode::new(id, Role::Image, r.rect, self.name));
        r
    }
}

/// A message that stays on the page, such as an error with a way to fix it.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::Banner;
///
/// fn offline(ui: &mut Ui, shown: &mut bool) -> bool {
///     let banner = Banner::warning("You are offline").text("Changes are sent later.");
///     banner.action("Try again").dismissible(shown).show(ui).clicked()
/// }
/// ```
#[derive(Debug)]
#[must_use = "a banner only appears with `show`"]
pub struct Banner<'a> {
    title: Text<'a>,
    text: Text<'a>,
    icon: Icon,
    tint: Tone,
    action: Option<Text<'a>>,
    shown: Option<&'a mut bool>,
}

/// The color of a banner. Those of the theme are only known once it is shown.
#[derive(Clone, Copy, Debug)]
enum Tone {
    Own(Color),
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    fn color(self, theme: &Theme) -> Color {
        match self {
            Self::Own(c) => c,
            Self::Info => theme.info,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        }
    }
}

impl<'a> Banner<'a> {
    /// A message with an icon and a color.
    pub fn new(title: impl Into<Text<'a>>, icon: Icon, tint: Color) -> Self {
        Self::toned(title, icon, Tone::Own(tint))
    }

    fn toned(title: impl Into<Text<'a>>, icon: Icon, tint: Tone) -> Self {
        Self { title: title.into(), text: "".into(), icon, tint, action: None, shown: None }
    }

    /// Something good to know.
    pub fn info(title: impl Into<Text<'a>>) -> Self {
        Self::toned(title, Icon::Info, Tone::Info)
    }

    /// Something that worked.
    pub fn success(title: impl Into<Text<'a>>) -> Self {
        Self::toned(title, Icon::Check, Tone::Success)
    }

    /// Something to take care of.
    pub fn warning(title: impl Into<Text<'a>>) -> Self {
        Self::toned(title, Icon::Warning, Tone::Warning)
    }

    /// Something that failed.
    pub fn error(title: impl Into<Text<'a>>) -> Self {
        Self::toned(title, Icon::Warning, Tone::Danger)
    }

    /// Another icon than the usual one.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// More about it, below the title.
    pub fn text(mut self, text: impl Into<Text<'a>>) -> Self {
        self.text = text.into();
        self
    }

    /// Adds a button.
    pub fn action(mut self, label: impl Into<Text<'a>>) -> Self {
        self.action = Some(label.into());
        self
    }

    /// Adds a cross that hides it. It only shows while `shown` is true.
    pub fn dismissible(mut self, shown: &'a mut bool) -> Self {
        self.shown = Some(shown);
        self
    }

    /// Shows it. The response tells whether its button was clicked.
    pub fn show(self, ui: &mut Ui) -> Response {
        if self.shown.as_ref().is_some_and(|s| !**s) {
            let place = Rect::from_min_size(ui.cursor(), Vec2::ZERO);
            return Response::idle(ui.id().with(("banner", &*self.title)), place);
        }
        let id = ui.name(("banner", &*self.title));
        let width = ui.available_width();
        let cross = if self.shown.is_some() { 30.0 } else { 0.0 };
        let button = self.action.as_ref().map_or(0.0, |a| {
            // As wide as a small button gets.
            let natural = ui.layout_text(a, &semibold(ui.ctx.theme.body_size), None).size.x + 40.0;
            natural.min(width - 50.0)
        });
        // The button goes below the text where there is little room.
        let below = button > 0.0 && width < 260.0 + button;
        let beside = if below { 0.0 } else { button };
        let room = (width - 44.0 - 14.0 - cross - beside).max(40.0);
        let size = ui.ctx.theme.body_size;
        let title = ui.layout_text(&self.title, &semibold(size), Some(room));
        let text = (!self.text.is_empty())
            .then(|| ui.layout_text(&self.text, &ui.ctx.theme.body(), Some(room)));
        let words = title.size.y + text.as_ref().map_or(0.0, |t| t.size.y + 2.0);
        let line = ui.ctx.theme.control_height + 8.0;
        let height = (words + 24.0).max(48.0) + if below { line } else { 0.0 };

        let r = ui.allocate(vec2(width, height));
        let tint = self.tint.color(&ui.ctx.theme);
        let (s, ink) = (ui.surface, readable(ui, tint));
        let corners = ui.ctx.theme.corners(14.0, r.size());
        let top = r.min.y + if below { 12.0 } else { (height - words) * 0.5 };
        let mut painter = ui.painter();
        painter.fill(r, corners, tint.alpha(0.14));
        painter.stroke(r, corners, 1.0, tint.alpha(0.35));
        painter.icon(vec2(r.min.x + 23.0, top + title.size.y * 0.5), 19.0, self.icon, ink);
        painter.text(vec2(r.min.x + 44.0, top), &title, s.text());
        if let Some(t) = &text {
            painter.text(vec2(r.min.x + 44.0, top + title.size.y + 2.0), t, s.secondary());
        }
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Label, r, &*self.title);
            if self.text.is_empty() { node } else { node.value(self.text.to_string()) }
        });

        let mut response = Response::idle(id, r);
        if let Some(label) = self.action {
            let h = ui.ctx.theme.control_height;
            let place = if below {
                rect(r.min.x + 40.0, r.max.y - h - 10.0, button, h)
            } else {
                rect(r.max.x - 10.0 - cross - button, r.center().y - h * 0.5, button, h)
            };
            let add = |ui: &mut Ui| ui.row(|ui| ui.add(Button::new(label))).inner;
            response.clicked = ui.at(id.with("action"), place, add).inner.clicked;
        }
        if let Some(shown) = self.shown {
            let y = if below { top + title.size.y * 0.5 } else { r.center().y };
            let name = ui.ctx.theme.words.close;
            let close =
                corner_button(ui, id.with("close"), vec2(r.max.x - 24.0, y), Icon::Close, name);
            if close.clicked {
                *shown = false;
            }
        }
        response
    }
}

impl Widget for Banner<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}

/// Shows where something will be that is still loading.
pub(crate) fn skeleton(ui: &mut Ui, size: Vec2, corners: Corners) -> Response {
    let id = ui.name("skeleton");
    let r = ui.allocate_response(id, size, Sense::Hover);
    let mut seen = 1.0;
    if !ui.ctx.theme.reduce_motion && !r.rect.intersect(ui.clip()).is_empty() {
        let t = (ui.ctx.time() * 0.7).fract() as f32;
        seen = 0.75 + 0.25 * (t * TAU).cos();
        ui.ctx.request_repaint();
    }
    let color = ui.surface.strong_fill().fade(seen);
    ui.painter().fill(r.rect, corners, color);
    r
}

/// Stars to click on.
#[derive(Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Rating<'a> {
    name: Text<'a>,
    value: &'a mut u32,
    most: u32,
    size: f32,
    icon: Icon,
    tint: Color,
    read_only: bool,
}

impl<'a> Rating<'a> {
    /// A rating of up to five stars, where 0 is none. The name is for screen readers.
    pub fn new(name: impl Into<Text<'a>>, value: &'a mut u32) -> Self {
        let (icon, tint) = (Icon::Star, Color::hex(0xF5A800));
        Self { name: name.into(), value, most: 5, size: 22.0, icon, tint, read_only: false }
    }

    /// Number of stars.
    pub fn most(mut self, most: u32) -> Self {
        self.most = most.clamp(1, 20);
        self
    }

    /// Size of a star in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Something else than stars, such as hearts.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Color of the stars.
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = color;
        self
    }

    /// Only shows the rating, such as the one that others gave.
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

impl Widget for Rating<'_> {
    /// A click on the last star that is on takes the rating back.
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name(("rating", &*self.name));
        let step = self.size * 1.25;
        let size = vec2(step * self.most as f32, self.size.max(28.0));
        // Not a click, or Enter and Space would set it to what is below the pointer.
        let sense = if self.read_only { Sense::Hover } else { Sense::Drag };
        let mut r = ui.allocate_response(id, size, sense);
        let before = (*self.value).min(self.most);
        if self.read_only {
            self.draw(ui, id, r.rect, (before, None));
            return r;
        }
        ui.focusable(&r);
        let under = r.pointer.map(|p| ((p.x - r.rect.min.x) / step).floor().max(0.0) as u32 + 1);
        let under = under.map(|n| n.min(self.most));
        let mut now = before;
        if let Some(n) = under.filter(|_| r.clicked && r.released) {
            now = if n == before { 0 } else { n };
        }
        let by = if r.focused { arrows(ui) } else { 0.0 };
        let wanted = Asked::take(ui, id).apply(f64::from(now) + by, 1.0);
        now = wanted.round().clamp(0.0, self.most.into()) as u32;
        if now != before {
            *self.value = now;
            r.changed = true;
        }
        offer_hand(ui, &r);
        // What a click would give.
        let preview = under.filter(|_| r.hovered && !ui.ctx.input.touch);
        self.draw(ui, id, r.rect, (now, preview));
        ui.focus_ring(id, r.rect, 6.0);
        r
    }
}

impl Rating<'_> {
    /// Draws `now` stars, and lights up those that a click would give.
    fn draw(self, ui: &mut Ui, id: Id, area: Rect, (now, preview): (u32, Option<u32>)) {
        let step = area.width() / self.most as f32;
        for i in 0..self.most {
            let lit = fade(ui.ctx, id.with(i), i < now);
            let over = fade(ui.ctx, id.with((i, "over")), preview.is_some_and(|n| i < n));
            let center = vec2(area.min.x + step * (i as f32 + 0.5), area.center().y);
            let off = ui.surface.strong_fill().lerp(self.tint.alpha(0.5), over);
            let grown = self.size * (1.0 + 0.08 * over);
            ui.painter().icon(center, grown, self.icon, off.lerp(self.tint, lit));
        }
        ui.describe(|| {
            let role = if self.read_only { Role::Meter } else { Role::Slider };
            let node = AccessNode::new(id, role, area, self.name);
            node.number(now.into(), 0.0, self.most.into(), 1.0)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_first_and_the_last_word() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("  jean-luc de la  croix "), "JC");
        assert_eq!(initials("Cher"), "C");
        assert_eq!(initials("เอกชัย ใจดี"), "อจ", "without the vowels in front");
        assert_eq!(initials("(3) !"), "3");
        assert_eq!(initials(""), "");
    }
}
