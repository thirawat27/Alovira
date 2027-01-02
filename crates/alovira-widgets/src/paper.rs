//! Pages of a document, one below the other.

use alovira_core::access::{AccessNode, Role};
use alovira_core::input::Key;
use alovira_core::{
    Color, Context, Corners, Icon, Id, ImageId, Rect, Response, Sense, Ui, Vec2, Widget, rect, vec2,
};

use crate::button::Button;
use crate::numbers::steps;
use crate::scroll::Scroll;
use crate::tooltip::tooltip;
use crate::util::{Text, medium};

/// Between pages, and around them.
const GAP: f32 = 18.0;
/// The widest a page gets without zooming in.
const WIDEST: f32 = 860.0;
/// How much a button or a key zooms.
const ZOOM_IN: f32 = 1.25;
const ZOOM_OUT: f32 = 0.8;

/// A document that a [`PageView`] shows: a [`PdfFile`](crate::PdfFile), what is about to be printed, or
/// one of your own.
pub trait Pages {
    /// How many pages there are.
    fn count(&self) -> usize;

    /// Size of a page, counted from 0. Only its proportions and what it is next to the others matter.
    fn size(&self, page: usize) -> Vec2;

    /// A picture of a page about this many pixels wide, or nothing as long as there is none. This may be
    /// one of another size until the right one is there. Runs in every frame for the pages that
    /// can be seen.
    fn picture(&mut self, ctx: &mut Context, page: usize, width: u32) -> Option<ImageId>;

    /// Runs before the pictures of a frame are asked for.
    fn begin(&mut self, _ctx: &mut Context) {}

    /// Runs after that.
    fn end(&mut self, _ctx: &mut Context) {}
}

/// Shows a document with a bar that turns the pages and zooms. Ctrl with the wheel, two fingers and the
/// keys + and \u{2212} zoom too.
///
/// ```
/// use alovira_core::Ui;
/// use alovira_widgets::{PageView, Pages};
///
/// fn read(ui: &mut Ui, document: &mut impl Pages) {
///     ui.add(PageView::new("Manual", document));
/// }
/// ```
#[must_use = "it only appears with `ui.add`"]
pub struct PageView<'a> {
    name: Text<'a>,
    pages: &'a mut dyn Pages,
    height: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
struct State {
    /// 1 fits a page into the width.
    zoom: f32,
    /// How wide pages were in the last frame, in points for each of theirs.
    scale: f32,
    /// Where to scroll to once the scrolled area knows how large the pages are now.
    goal: Option<Vec2>,
}

impl Default for State {
    fn default() -> Self {
        Self { zoom: 1.0, scale: 0.0, goal: None }
    }
}

/// Where every page is.
struct Places {
    pages: Vec<Rect>,
    size: Vec2,
}

impl<'a> PageView<'a> {
    /// Shows a document. Screen readers read the name.
    pub fn new(name: impl Into<Text<'a>>, pages: &'a mut dyn Pages) -> Self {
        Self { name: name.into(), pages, height: None }
    }

    /// Height in points, with the bar. Otherwise it takes what is left.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    fn sizes(&self) -> Vec<Vec2> {
        let fine = |v: f32| if v.is_finite() { v.clamp(1.0, 1e5) } else { 1.0 };
        let size = |i| self.pages.size(i);
        (0..self.pages.count()).map(size).map(|s| vec2(fine(s.x), fine(s.y))).collect()
    }
}

/// Places pages below each other, in the middle of a view.
fn places(sizes: &[Vec2], scale: f32, view: f32) -> Places {
    let widest = sizes.iter().map(|s| s.x).fold(0.0, f32::max) * scale;
    let width = (widest + 2.0 * GAP).max(view);
    let mut y = GAP;
    let mut pages = Vec::with_capacity(sizes.len());
    for size in sizes {
        let size = *size * scale;
        pages.push(rect(0.5 * (width - size.x), y, size.x, size.y));
        y += size.y + GAP;
    }
    Places { pages, size: vec2(width, y) }
}

/// The page that takes the middle of the view.
fn current(places: &Places, middle: f32) -> usize {
    let after = places.pages.partition_point(|p| p.min.y - GAP <= middle);
    after.saturating_sub(1)
}

/// Where to scroll to when the pages get `k` times as large, from the places `before` to those `now`.
/// What is at `center` of the view stays there. The gaps do not grow with the pages.
fn zoomed(offset: Vec2, center: Vec2, (before, now): (&Places, &Places), k: f32) -> Vec2 {
    let at = offset + center;
    let page = current(before, at.y);
    match (before.pages.get(page), now.pages.get(page)) {
        (Some(a), Some(b)) => b.min + (at - a.min) * k - center,
        _ => offset,
    }
}

/// What the keys ask for.
#[derive(Default)]
struct Keys {
    /// Points to scroll down, and pages to turn.
    by: f32,
    turn: isize,
    /// Where to scroll to instead, for one of the two ends.
    end: Option<f32>,
    text: String,
}

impl Keys {
    fn take(ui: &mut Ui) -> Self {
        let by = 60.0 * steps(ui, [Key::Down, Key::Up]) as f32;
        let turn = steps(ui, [Key::PageDown, Key::PageUp]) as isize;
        let mut end = None;
        for (key, to) in [(Key::Home, 0.0), (Key::End, f32::MAX)] {
            if ui.ctx.input.take_key(key) {
                end = Some(to);
            }
        }
        Self { by, turn, end, text: std::mem::take(&mut ui.ctx.input.text) }
    }
}

/// What the bar was asked for.
enum Ask {
    Page(isize),
    Zoom(f32),
    Fit,
}

impl PageView<'_> {
    /// The bar with the number of the page and the buttons.
    fn bar(&self, ui: &mut Ui, (id, bar): (Id, Rect), page: usize, zoom: f32) -> Option<Ask> {
        let words = ui.ctx.theme.words;
        let count = self.pages.count();
        let mut ask = None;
        let mut button = |ui: &mut Ui, icon, name: &str, on: bool, asks: Ask| {
            let r = ui.enabled(on, |ui| {
                ui.add(Button::icon_only(icon).plain().small().name(name.to_owned()))
            });
            tooltip(ui, &r, name);
            if r.clicked {
                ask = Some(asks);
            }
        };
        let says = |ui: &mut Ui, text: &str, width: f32| {
            let layout = ui.layout_text(text, &medium(12.5).max_lines(1), Some(width));
            let place = ui.allocate(vec2(width, ui.ctx.theme.control_height));
            let ink = ui.surface.secondary();
            let at = place.center() - layout.size * 0.5;
            ui.painter().text(at, &layout, ink);
        };
        ui.at(id.with("bar"), bar.expand2(vec2(-8.0, -4.0)), |ui| {
            ui.row(|ui| {
                ui.spacing = 4.0;
                button(ui, Icon::ChevronUp, words.previous_page, page > 0, Ask::Page(-1));
                button(ui, Icon::ChevronDown, words.next_page, page + 1 < count, Ask::Page(1));
                says(ui, &format!("{} / {count}", (page + 1).min(count)), 72.0);
                let right = 3.0 * (ui.ctx.theme.control_height + 4.0) + 60.0;
                let room = ui.available_width() - right;
                if room > 0.0 {
                    ui.space(room);
                }
                button(ui, Icon::Minus, words.zoom_out, zoom > 0.25, Ask::Zoom(ZOOM_OUT));
                says(ui, &format!("{:.0}%", zoom * 100.0), 52.0);
                button(ui, Icon::Plus, words.zoom_in, zoom < 6.0, Ask::Zoom(ZOOM_IN));
                button(ui, Icon::Maximize, words.show_all, zoom != 1.0, Ask::Fit);
            });
        });
        ask
    }

    fn draw(&mut self, ui: &mut Ui, id: Id, places: &Places, still: bool) {
        let whole = ui.allocate(places.size);
        let seen = ui.clip().expand(120.0);
        let ppp = ui.ctx.pixels_per_point();
        let word = ui.ctx.theme.words.page;
        let first = places.pages.partition_point(|p| p.max.y + whole.min.y < seen.min.y);
        for (i, page) in places.pages.iter().enumerate().skip(first) {
            let place = page.translate(whole.min).snap(ppp);
            if place.min.y > seen.max.y {
                break;
            }
            let shade = Color::BLACK.alpha(0.18);
            let mut painter = ui.painter();
            painter.shadow(place.translate(vec2(0.0, 2.0)), Corners::Sharp, 10.0, shade);
            painter.fill(place, Corners::Sharp, Color::WHITE);
            // While it zooms, a picture of the size before does.
            let key = id.with(("width", i));
            let wanted = (place.width() * ppp).round().clamp(1.0, 6000.0) as u32;
            let width = if still { wanted } else { ui.ctx.try_get(key).unwrap_or(wanted) };
            ui.ctx.set(key, width);
            if let Some(image) = self.pages.picture(ui.ctx, i, width) {
                ui.painter().image(place, Corners::Sharp, image);
            }
            let name = format!("{word} {}", i + 1);
            ui.describe(|| AccessNode::new(id.with(("page", i)), Role::Image, place, name));
        }
    }
}

impl Widget for PageView<'_> {
    fn show(mut self, ui: &mut Ui) -> Response {
        if ui.ctx.is_mirrored() {
            return ui.widget_from_left(|ui| self.show(ui));
        }
        let id = ui.name(("page view", &*self.name));
        let height = self.height.unwrap_or(ui.available_height());
        let height = if height.is_finite() { height.max(120.0) } else { 600.0 };
        let whole = ui.allocate(vec2(ui.available_width(), height));
        let line = whole.min.y + ui.ctx.theme.control_height + 8.0;
        let bar = Rect::from_min_max(whole.min, vec2(whole.max.x, line));
        let area = Rect::from_min_max(vec2(whole.min.x, line), whole.max);
        let corners = ui.ctx.theme.corners(12.0, whole.size());
        let fill = ui.surface.fill();
        ui.painter().fill(whole, corners, fill);

        let mut s: State = ui.ctx.get(id);
        let sizes = self.sizes();
        let widest = sizes.iter().map(|s| s.x).fold(1.0, f32::max);
        let fit = (area.width() - 2.0 * GAP).clamp(20.0, WIDEST) / widest;
        let r = ui.interact(id, area, Sense::Click);
        ui.focusable(&r);
        if r.pressed {
            ui.ctx.set_focus(Some(id));
        }
        let mut factor = 1.0;
        let mut center = area.size() * 0.5;
        if let Some(p) = ui.ctx.pinch(id, area.intersect(ui.clip())) {
            factor = p.scale;
            center = p.center - area.min;
        }
        let keys = if r.focused { Keys::take(ui) } else { Keys::default() };
        let mut turn = keys.turn;
        for key in keys.text.chars() {
            match key {
                '+' | '=' => factor *= ZOOM_IN,
                '-' => factor *= ZOOM_OUT,
                '0' => factor = 1.0 / s.zoom,
                _ => {}
            }
        }
        ui.at(id.with("pages"), area, |ui| {
            let scroll = || Scroll::both().id("pages").height(area.height());
            let offset = scroll().offset(ui);
            let goal = s.goal.take();
            let offset = goal.unwrap_or(offset);
            // The bar comes before the pages, since it may turn them.
            let known = places(&sizes, if s.scale > 0.0 { s.scale } else { fit }, area.width());
            // Several short ones are seen at once, and then the one that was turned to counts.
            let first = known.pages.iter().position(|p| (p.min.y - GAP - offset.y).abs() < 1.0);
            let page = first.unwrap_or_else(|| current(&known, offset.y + 0.5 * area.height()));
            match self.bar(ui, (id, bar), page, s.zoom) {
                Some(Ask::Page(by)) => turn += by,
                Some(Ask::Zoom(by)) => factor *= by,
                Some(Ask::Fit) => factor = 1.0 / s.zoom,
                None => {}
            }
            s.zoom = (s.zoom * factor).clamp(0.2, 8.0);
            let scale = fit * s.zoom;
            let now = places(&sizes, scale, area.width());
            let still = (scale - s.scale).abs() < 1e-4 * scale;
            let mut to = offset;
            if !still && s.scale > 0.0 {
                to = zoomed(offset, center, (&known, &now), scale / s.scale);
                ui.ctx.request_repaint();
            }
            s.scale = scale;
            to.y += keys.by;
            if turn != 0 && !now.pages.is_empty() {
                let mut page = page.saturating_add_signed(turn).min(now.pages.len() - 1);
                if turn < 0 {
                    // The last ones cannot go to the top, so one of them may already be there.
                    let above = now.pages.iter().rposition(|p| p.min.y - GAP < to.y - 0.5);
                    page = page.min(above.unwrap_or(0));
                }
                to.y = now.pages[page].min.y - GAP;
            }
            to.y = keys.end.unwrap_or(to.y);
            if to != offset || goal.is_some() {
                let most = (now.size - area.size()).max(Vec2::ZERO);
                let to = vec2(to.x.clamp(0.0, most.x), to.y.clamp(0.0, most.y));
                scroll().scroll_to(ui, to);
                if to != offset {
                    s.goal = Some(to);
                    ui.ctx.request_relayout();
                }
            }
            self.pages.begin(ui.ctx);
            scroll().show(ui, |ui| self.draw(ui, id, &now, still));
            self.pages.end(ui.ctx);
        });
        ui.ctx.set(id, s);
        ui.focus_ring(id, whole, corners);
        ui.describe(|| AccessNode::new(id, Role::Group, area, &*self.name));
        r
    }
}
