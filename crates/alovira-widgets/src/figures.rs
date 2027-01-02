//! Numbers to see at a glance.

mod breakdown;
mod bullet;
mod funnel;
mod heatmap;
mod people;
mod pivot;
mod radar;
mod rings;
mod sankey;
mod sparkline;
mod sunburst;
mod treemap;
mod waveform;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{Color, Corners, Icon, Rect, Response, Sense, Ui, Widget, rect, vec2};

pub use self::breakdown::Breakdown;
use self::breakdown::percent;
pub use self::bullet::Bullet;
pub use self::funnel::Funnel;
pub use self::heatmap::Heatmap;
pub use self::people::OrgChart;
pub use self::pivot::Pivot;
pub use self::radar::Radar;
pub use self::rings::Rings;
pub use self::sankey::Sankey;
pub use self::sparkline::Sparkline;
pub use self::sunburst::Sunburst;
pub use self::treemap::Treemap;
pub use self::waveform::Waveform;
use crate::chart::Chart;
use crate::numbers::digits;
use crate::util::{Text, is_idle_unseen, medium, one_line, readable, semibold};

/// Shows the names and colors of things, as many in a line as fit.
fn legend(ui: &mut Ui, names: &[(&str, Color)]) {
    const DOT: f32 = 9.0;
    crate::navigate::flow(ui, names.len(), |ui, i| {
        let (name, color) = names[i];
        let room = ui.area().width().max(80.0) - DOT - 6.0;
        let name = one_line(ui, name, &medium(12.5), room);
        let r = ui.allocate(vec2(DOT + 6.0 + name.size.x, 20.0));
        let (y, ink) = (r.center().y, ui.surface.text());
        let mut painter = ui.painter();
        painter.fill(rect(r.min.x, y - 0.5 * DOT, DOT, DOT), Corners::Capsule, color);
        painter.text(vec2(r.min.x + DOT + 6.0, y - 0.5 * name.size.y), &name, ink);
    });
}

/// One important number: what it is called, how it changed, and how it got there.
///
/// ```
/// use alovira_core::{Icon, Ui};
/// use alovira_widgets::Stat;
///
/// fn server(ui: &mut Ui, load: &[f32]) {
///     ui.add(Stat::new("Load", "42%").icon(Icon::Bolt).change(3.5).less_is_better().values(load));
///     ui.add(Stat::new("Visitors", "1,284").change(12.0).note("since Monday"));
/// }
/// ```
#[derive(Clone, Debug)]
#[must_use = "it only appears with `ui.add`"]
pub struct Stat<'a> {
    name: Text<'a>,
    value: Text<'a>,
    note: Text<'a>,
    icon: Option<Icon>,
    change: Option<f32>,
    less_is_better: bool,
    values: &'a [f32],
    tint: Option<Color>,
}

/// How a change reads: its text, and whether it goes up and is good. The latter is not there for
/// one that is too small to be seen.
#[derive(Debug, PartialEq)]
struct Change {
    text: String,
    way: Option<(bool, bool)>,
}

impl<'a> Stat<'a> {
    const GAP: f32 = 4.0;
    /// Height of the line with the change and the note.
    const NEWS: f32 = 20.0;
    /// Height of the picture of its values.
    const PICTURE: f32 = 44.0;

    /// A name, and the number as people should read it.
    pub fn new(name: impl Into<Text<'a>>, value: impl Into<Text<'a>>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            note: "".into(),
            icon: None,
            change: None,
            less_is_better: false,
            values: &[],
            tint: None,
        }
    }

    /// Shows an icon beside the name.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// By how many percent it changed. It got less when this is below zero.
    pub fn change(mut self, percent: f32) -> Self {
        self.change = percent.is_finite().then_some(percent);
        self
    }

    /// Small words beside the change, such as what it is compared with.
    pub fn note(mut self, note: impl Into<Text<'a>>) -> Self {
        self.note = note.into();
        self
    }

    /// Shows a loss as something good, such as for costs.
    pub fn less_is_better(mut self) -> Self {
        self.less_is_better = true;
        self
    }

    /// Draws a small line of the values up to now.
    pub fn values(mut self, values: &'a [f32]) -> Self {
        self.values = values;
        self
    }

    /// Color of the icon and the line, instead of [`Theme::accent`](alovira_core::Theme::accent).
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    fn changed(&self) -> Option<Change> {
        let tenths = (f64::from(self.change?) * 10.0).round();
        let number = digits(tenths / 10.0, usize::from(tenths % 10.0 != 0.0));
        let sign = if tenths > 0.0 { "+" } else { "" };
        let up = tenths > 0.0;
        let way = (tenths != 0.0).then_some((up, up != self.less_is_better));
        Some(Change { text: format!("{sign}{number}%"), way })
    }

    /// What a screen reader says after the name.
    fn spoken(&self, change: Option<&Change>) -> String {
        let mut said = self.value.to_string();
        let change = change.map_or("", |c| &c.text);
        for more in [change, &*self.note].into_iter().filter(|t| !t.is_empty()) {
            said.push(' ');
            said.push_str(more);
        }
        said
    }

    /// Draws the change on a plate, and the note behind it.
    fn draw_news(&self, ui: &mut Ui, line: Rect, change: Option<&Change>) {
        const PADDING: f32 = 7.0;
        const ARROW: f32 = 14.0;
        let (mut x, y) = (line.min.x, line.center().y);
        if let Some(Change { text, way }) = change {
            let label = ui.layout_text(text, &semibold(11.5), None);
            let (theme, s) = (&ui.ctx.theme, ui.surface);
            let (fill, ink) = way.map_or((s.fill(), s.secondary()), |(_, good)| {
                let tint = if good { theme.success } else { theme.danger };
                (tint.alpha(0.18), readable(ui, tint))
            });
            let arrow = if way.is_some() { ARROW } else { 0.0 };
            let width = label.size.x + arrow + 2.0 * PADDING;
            let plate = rect(x, line.min.y, width, line.height());
            let mut painter = ui.painter();
            painter.fill(plate, Corners::Capsule, fill);
            if let Some((up, _)) = way {
                let icon = if *up { Icon::ArrowUp } else { Icon::ArrowDown };
                painter.icon(vec2(x + 12.0, y), 11.0, icon, ink);
            }
            let at = vec2(x + PADDING + arrow, y - 0.5 * label.size.y);
            painter.text(at, &label, ink);
            x = plate.max.x + 8.0;
        }
        if !self.note.is_empty() {
            let style = ui.ctx.theme.caption();
            let note = one_line(ui, &self.note, &style, line.max.x - x);
            let ink = ui.surface.secondary();
            ui.painter().text(vec2(x, y - 0.5 * note.size.y), &note, ink);
        }
    }
}

impl Widget for Stat<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        const ICON: f32 = 22.0;
        /// Among others in a row, which would leave them no room.
        const IN_ROW: f32 = 180.0;
        let id = ui.name(("stat", &*self.name));
        let room = ui.available_width();
        let width = if ui.is_horizontal() { room.min(IN_ROW) } else { room };
        let inset = if self.icon.is_some() { ICON } else { 0.0 };
        let name = one_line(ui, &self.name, &medium(13.0), width - inset);
        let value = one_line(ui, &self.value, &semibold(27.0), width);
        let change = self.changed();
        let news = change.is_some() || !self.note.is_empty();

        let below_name = name.size.y + Self::GAP;
        let below_value = below_name + value.size.y;
        let mut height = below_value;
        if news {
            height += Self::GAP + Self::NEWS;
        }
        let top = height + 2.0 * Self::GAP;
        if !self.values.is_empty() {
            height = top + Self::PICTURE;
        }
        let r = ui.allocate_response(id, vec2(width, height), Sense::Hover);

        let (s, tint) = (ui.surface, self.tint.unwrap_or(ui.ctx.theme.accent));
        let corner = r.rect.min;
        if is_idle_unseen(ui, &r) {
            return r;
        }
        let mut painter = ui.painter();
        if let Some(icon) = self.icon {
            painter.icon(corner + vec2(8.0, 0.5 * name.size.y), 16.0, icon, tint);
        }
        painter.text(corner + vec2(inset, 0.0), &name, s.secondary());
        painter.text(corner + vec2(0.0, below_name), &value, s.text());
        if news {
            let y = corner.y + below_value + Self::GAP;
            self.draw_news(ui, rect(corner.x, y, r.rect.width(), Self::NEWS), change.as_ref());
        }
        ui.describe(|| {
            let said = self.spoken(change.as_ref());
            AccessNode::new(id, Role::Label, r.rect, &*self.name).value(said)
        });
        if !self.values.is_empty() {
            let place = rect(corner.x, corner.y + top, r.rect.width(), Self::PICTURE);
            ui.at(id.with("values"), place, |ui| {
                let chart = Chart::new(&*self.name).area(&*self.name, self.values).tint(tint);
                ui.add(chart.plain().height(Self::PICTURE))
            });
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_has_a_sign_and_is_good_or_bad() {
        let read = |stat: Stat| stat.changed().map(|c| (c.text, c.way));
        let change = |percent| Stat::new("", "").change(percent);
        assert_eq!(read(change(8.0)), Some(("+8%".into(), Some((true, true)))));
        assert_eq!(read(change(-0.25)), Some(("-0.3%".into(), Some((false, false)))));
        let costs = change(-0.25).less_is_better();
        assert_eq!(read(costs), Some(("-0.3%".into(), Some((false, true)))));
        assert_eq!(read(change(-0.01)), Some(("0%".into(), None)), "nobody sees that");
        assert_eq!(read(change(f32::INFINITY)), None);
    }
}
