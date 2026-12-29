//! Messages that stay in the page.

use std::sync::Arc;

use alovira_core::access::{AccessNode, Role};
use alovira_core::{
    Color, Icon, Id, Rect, Response, TextLayout, Theme, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::Button;
use crate::util::{Text, readable, semibold};
use crate::window::corner_button;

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
        let button = self.action_width(ui, width);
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
        let top = r.min.y + if below { 12.0 } else { (height - words) * 0.5 };
        self.draw(ui, id, r, top, (&title, text.as_ref()));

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

impl Banner<'_> {
    /// Width of its button, which gets as wide as a small one does.
    fn action_width(&self, ui: &mut Ui, width: f32) -> f32 {
        let Some(label) = &self.action else { return 0.0 };
        let label = ui.layout_text(label, &semibold(ui.ctx.theme.body_size), None);
        (label.size.x + 40.0).min(width - 50.0)
    }

    /// Draws all but the buttons. The words begin at `top`.
    fn draw(
        &self,
        ui: &mut Ui,
        id: Id,
        r: Rect,
        top: f32,
        (title, text): (&Arc<TextLayout>, Option<&Arc<TextLayout>>),
    ) {
        let tint = self.tint.color(&ui.ctx.theme);
        let (s, ink) = (ui.surface, readable(ui, tint));
        let corners = ui.ctx.theme.corners(14.0, r.size());
        let mut painter = ui.painter();
        painter.fill(r, corners, tint.alpha(0.14));
        painter.stroke(r, corners, 1.0, tint.alpha(0.35));
        painter.icon(vec2(r.min.x + 23.0, top + title.size.y * 0.5), 19.0, self.icon, ink);
        painter.text(vec2(r.min.x + 44.0, top), title, s.text());
        if let Some(t) = text {
            painter.text(vec2(r.min.x + 44.0, top + title.size.y + 2.0), t, s.secondary());
        }
        ui.describe(|| {
            let node = AccessNode::new(id, Role::Label, r, &*self.title);
            if self.text.is_empty() { node } else { node.value(self.text.to_string()) }
        });
    }
}

impl Widget for Banner<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        Self::show(self, ui)
    }
}
