//! What plays sound or a film is worked with.

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Corners, FontFeature, Icon, Id, Length, Rect, Room, Sense, Ui, Vec2, rect, vec2,
};

use crate::button::Button;
use crate::numbers::part_by_keys;
use crate::tooltip::tooltip;
use crate::util::{Text, fade, medium, offer_hand, one_line, semibold};

/// The buttons and the time of something that plays. It plays nothing by itself: the program does that,
/// and moves the time on.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{PlayerBar, PlayerEvent};
///
/// fn music(ui: &mut Ui, playing: &mut bool, at: &mut f32) {
///     let bar = PlayerBar::new("Slow boat", playing, at, 214.0).by("The Oars").skips(false, true);
///     match bar.show(ui) {
///         Some(PlayerEvent::Toggled) => { /* `playing` is another one now. */ }
///         Some(PlayerEvent::Sought) => { /* So is `at`. */ }
///         _ => {}
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "it only appears with `show`"]
pub struct PlayerBar<'a> {
    title: Text<'a>,
    by: Text<'a>,
    playing: &'a mut bool,
    at: &'a mut f32,
    seconds: f32,
    skips: Option<(bool, bool)>,
    tint: Option<Color>,
}

/// What the user did with a [`PlayerBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlayerEvent {
    /// It should play, or stop for a while.
    Toggled,
    /// It should go on from another time.
    Sought,
    /// The one before is wanted.
    Previous,
    /// The next one is wanted.
    Next,
}

/// Minutes and seconds, such as `1:05`, and hours where there are any.
pub(crate) fn clock(seconds: f32) -> String {
    let whole = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

impl<'a> PlayerBar<'a> {
    /// The title, whether it plays, and the time it is at. It takes `seconds` as a whole.
    pub fn new(
        title: impl Into<Text<'a>>,
        playing: &'a mut bool,
        at: &'a mut f32,
        seconds: f32,
    ) -> Self {
        let seconds = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
        Self { title: title.into(), by: "".into(), playing, at, seconds, skips: None, tint: None }
    }

    /// Who made it, beside the title.
    pub fn by(mut self, by: impl Into<Text<'a>>) -> Self {
        self.by = by.into();
        self
    }

    /// Adds buttons for the previous and the next one, and tells whether there is one.
    pub fn skips(mut self, previous: bool, next: bool) -> Self {
        self.skips = Some((previous, next));
        self
    }

    /// Color of the time that has passed, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    /// Shows it. In a narrow region the buttons are below the time.
    pub fn show(mut self, ui: &mut Ui) -> Option<PlayerEvent> {
        if ui.ctx.is_mirrored() {
            return ui.left_to_right(|ui| self.show(ui));
        }
        const GAP: f32 = 14.0;
        let id = ui.name(("player", &*self.title));
        let mut event = None;
        ui.keyed(id, |ui| {
            if ui.room() == Room::Narrow {
                ui.spacing = 8.0;
                self.show_time(ui, id, &mut event);
                ui.row_centered(|ui| self.show_buttons(ui, &mut event));
                return;
            }
            let buttons = if self.skips.is_some() { 152.0 } else { 44.0 };
            ui.spacing = GAP;
            ui.columns(&[Length::Fixed(buttons), Length::Fill(1.0)], |ui, i| {
                if i == 0 {
                    ui.row(|ui| self.show_buttons(ui, &mut event));
                } else {
                    self.show_time(ui, id, &mut event);
                }
            });
        });
        event
    }

    fn show_buttons(&mut self, ui: &mut Ui, event: &mut Option<PlayerEvent>) {
        ui.spacing = 10.0;
        let words = ui.ctx.theme.words;
        // The same button plays and stops, so it keeps the focus.
        let mut button = |ui: &mut Ui, on: bool, icon: Icon, name: &str, what: PlayerEvent| {
            let main = what == PlayerEvent::Toggled;
            let b = Button::icon_only(icon).name(name).id(what as u8);
            let b = if main { b.prominent().large() } else { b.plain() };
            let r = ui.enabled(on, |ui| ui.add(b));
            tooltip(ui, &r, name);
            if r.clicked {
                *event = Some(what);
            }
        };
        if let Some((there, _)) = self.skips {
            button(ui, there, Icon::Backward, words.previous, PlayerEvent::Previous);
        }
        let (icon, name) =
            if *self.playing { (Icon::Pause, words.pause) } else { (Icon::Play, words.play) };
        button(ui, true, icon, name, PlayerEvent::Toggled);
        if let Some((_, there)) = self.skips {
            button(ui, there, Icon::Forward, words.next, PlayerEvent::Next);
        }
        if *event == Some(PlayerEvent::Toggled) {
            *self.playing = !*self.playing;
            ui.ctx.request_repaint();
        }
    }

    /// Shows the title, the time, and the line to go to another one.
    fn show_time(&mut self, ui: &mut Ui, id: Id, event: &mut Option<PlayerEvent>) {
        const LINE: f32 = 20.0;
        const TRACK: f32 = 18.0;
        let s = ui.surface;
        let all = ui.allocate(vec2(ui.available_width(), LINE + TRACK));
        let at = if self.at.is_finite() { self.at.clamp(0.0, self.seconds) } else { 0.0 };
        let track = rect(all.min.x, all.min.y + LINE, all.width(), TRACK);
        let r = ui.interact(id.with("time"), track, Sense::Drag);
        ui.focusable(&r);
        offer_hand(ui, &r);
        let kept = if self.seconds > 0.0 { at / self.seconds } else { 0.0 };
        let mut part = kept;
        let moves = r.pressed || r.held && r.delta.x != 0.0;
        if let Some(p) = r.pointer.filter(|_| moves && track.width() > 0.0) {
            part = ((p.x - track.min.x) / track.width()).clamp(0.0, 1.0);
        }
        // Five seconds with each press.
        let step = if self.seconds > 0.0 { (5.0 / self.seconds).min(1.0) } else { 1.0 };
        part = part_by_keys(ui, &r, part, step);
        if part != kept && self.seconds > 0.0 {
            *self.at = part * self.seconds;
            *event = Some(PlayerEvent::Sought);
            ui.ctx.request_repaint();
        }
        let time = format!("{} / {}", clock(part * self.seconds), clock(self.seconds));
        let digits = medium(12.0).features(&[FontFeature::TABULAR_DIGITS]);
        let right = ui.layout_text(&time, &digits, None);
        let room = all.width() - right.size.x - 12.0;
        let title = one_line(ui, &self.title, &semibold(13.5), room);
        let by = one_line(ui, &self.by, &medium(12.5), room - title.size.x - 8.0);
        let mut painter = ui.painter();
        painter.text(all.min, &title, s.text());
        if room - title.size.x > 40.0 {
            painter.text(all.min + vec2(title.size.x + 8.0, 1.0), &by, s.secondary());
        }
        painter.text(vec2(all.max.x - right.size.x, all.min.y + 1.0), &right, s.secondary());

        let hover = fade(ui.ctx, id.with("hover"), r.hovered || r.held);
        let tint = self.tint.unwrap_or(ui.ctx.theme.accent);
        let line = Rect::from_center_size(track.center(), vec2(track.width(), 4.0 + 2.0 * hover));
        let past = rect(line.min.x, line.min.y, line.width() * part, line.height());
        let edge = (0.5 * line.width()).min(5.0);
        // In a line without room for it, both ends are the same but for what the sums are off.
        let room = (line.min.x + edge, (line.max.x - edge).max(line.min.x + edge));
        let knob = vec2(past.max.x.clamp(room.0, room.1), line.center().y);
        let knob = Rect::from_center_size(knob, Vec2::splat(12.0 * hover));
        let mut painter = ui.painter();
        painter.fill(line, Corners::Capsule, s.strong_fill());
        painter.clipped(past).fill(line, Corners::Capsule, tint);
        ui.painter().fill(knob, Corners::Capsule, tint);
        ui.focus_ring(r.id, track, 6.0);
        ui.describe(|| {
            let node = AccessNode::new(r.id, Role::Slider, track, &*self.title).value(time);
            node.number(f64::from(100.0 * part), 0.0, 100.0, f64::from(100.0 * step))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn times_have_hours_only_when_needed() {
        let times = [0.0, 9.9, 65.9, 3600.0, 3725.0, -4.0].map(clock);
        assert_eq!(times, ["0:00", "0:09", "1:05", "1:00:00", "1:02:05", "0:00"]);
    }
}
