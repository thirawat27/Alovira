//! The window of the system: how it is made, where it opens, and how it looks.

use std::ops::Range;

use alovira_core::context::Viewport;
use alovira_core::{Color, Cursor};
use alovira_wgpu::Card;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::InnerSizeWriter;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Icon, ResizeDirection, Window, WindowAttributes, WindowLevel};

use super::kept::is_reachable;
use crate::{Options, Place, TitleBarColors, display, viewport};

/// Icons for the title bar and the task bar. Programs without their own get the one of
/// Alovira.
fn icons(own: Option<&(u32, u32, Vec<u8>)>) -> [Option<Icon>; 2] {
    let icon = |w, h, rgba: &[u8]| Icon::from_rgba(rgba.to_vec(), w, h).ok();
    match own {
        Some((w, h, rgba)) => [icon(*w, *h, rgba), icon(*w, *h, rgba)],
        None => [
            icon(32, 32, include_bytes!("../../icon/32.rgba")),
            icon(128, 128, include_bytes!("../../icon/128.rgba")),
        ],
    }
}

/// A hidden window with these options.
pub fn attributes(o: &Options) -> WindowAttributes {
    let [icon, large] = icons(o.icon.as_ref());
    let attributes = Window::default_attributes()
        .with_title(&o.title)
        .with_inner_size(LogicalSize::new(o.size.0, o.size.1))
        .with_min_inner_size(LogicalSize::new(o.min_size.0, o.min_size.1))
        .with_window_icon(icon)
        .with_resizable(o.resizable)
        .with_decorations(!o.frameless)
        .with_transparent(o.see_through)
        .with_blur(o.frosted)
        .with_window_level(level(o.on_top))
        .with_visible(false);
    // Window managers of X11 choose a place of their own for a window that is made without one, no
    // matter where `fit` puts it before it appears.
    #[cfg(all(unix, not(target_os = "macos")))]
    let attributes = attributes.with_position(PhysicalPosition::new(0, 0));
    #[cfg(windows)]
    let attributes = {
        use winit::platform::windows::{
            BackdropType, CornerPreference, WindowAttributesExtWindows,
        };
        let attributes = attributes
            .with_taskbar_icon(large)
            .with_skip_taskbar(!o.in_task_bar)
            // The usual bitmap behind the window would hide the desktop.
            .with_no_redirection_bitmap(o.see_through)
            .with_undecorated_shadow(!o.see_through || o.frosted);
        if o.frosted {
            attributes
                .with_system_backdrop(BackdropType::TransientWindow)
                .with_corner_preference(CornerPreference::Round)
        } else {
            attributes
        }
    };
    #[cfg(not(windows))]
    let _ = large;
    attributes
}

/// Shows a window. Window managers of X11 know nothing of a hidden one, so what was asked of it
/// before got lost, and they hear it again.
pub fn appear(window: &Window, on_top: bool, maximized: bool) {
    let hidden = window.is_visible() == Some(false);
    window.set_visible(true);
    if cfg!(all(unix, not(target_os = "macos"))) && hidden {
        if on_top {
            window.set_window_level(level(true));
        }
        if maximized {
            window.set_maximized(true);
        }
    }
}

pub fn level(on_top: bool) -> WindowLevel {
    if on_top { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal }
}

/// Finds the edge or corner of a window within `reach` pixels of a point.
pub fn edge_at(
    p: PhysicalPosition<f64>,
    size: PhysicalSize<u32>,
    reach: f64,
) -> Option<ResizeDirection> {
    let (w, h) = (f64::from(size.width), f64::from(size.height));
    if p.x.min(p.y).min(w - p.x).min(h - p.y) >= reach {
        return None;
    }
    // Corners reach further along the edges, so they are easy to hit.
    let corner = 2.5 * reach;
    let (left, right) = (p.x < corner, w - p.x < corner);
    let (top, bottom) = (p.y < corner, h - p.y < corner);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::West,
        (_, true, ..) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        _ => ResizeDirection::South,
    })
}

pub fn edge_cursor(edge: ResizeDirection) -> Cursor {
    match edge {
        ResizeDirection::East | ResizeDirection::West => Cursor::ResizeHorizontal,
        ResizeDirection::North | ResizeDirection::South => Cursor::ResizeVertical,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => Cursor::ResizeDiagonal,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => Cursor::ResizeAntiDiagonal,
    }
}

/// Colors of the title bar, where the system can change them.
pub fn set_title_bar(window: &Window, dark: bool, colors: Option<TitleBarColors>) {
    let theme = if dark { winit::window::Theme::Dark } else { winit::window::Theme::Light };
    window.set_theme(Some(theme));
    #[cfg(windows)]
    if let Some(colors) = colors {
        use winit::platform::windows::{Color, WindowExtWindows};
        let [r, g, b] = bytes(colors[usize::from(dark)]);
        window.set_title_background_color(Some(Color::from_rgb(r, g, b)));
        let text = if dark { 255 } else { 0 };
        window.set_title_text_color(Color::from_rgb(text, text, text));
    }
    #[cfg(not(windows))]
    let _ = colors;
}

/// Whether the system shows programs dark, if it tells.
pub fn is_dark(events: &ActiveEventLoop) -> Option<bool> {
    events.system_theme().map(|t| t == winit::window::Theme::Dark)
}

/// A color without its opacity.
pub fn bytes(c: Color) -> [u8; 3] {
    let [r, g, b, _] = c.to_array().map(|v| (v * 255.0).round() as u8);
    [r, g, b]
}

/// What a window shows. `None` when it has no size.
pub fn viewport_of(window: &Window, scale: f64) -> Option<Viewport> {
    let size = window.inner_size();
    (size.width > 0 && size.height > 0).then(|| viewport((size.width, size.height), scale as f32))
}

/// Keeps the size of a window of X11 in points when its scale changes. Returns whether [`limit`] has
/// to follow.
///
/// winit tells of a new scale once more when the window moves, and wants it to grow again. It also
/// leaves the limits of the size as they were, which may not let the window grow at all.
pub fn rescale(
    window: &Window,
    o: &Options,
    (old, new): (f64, f64),
    answer: &mut InnerSizeWriter,
) -> bool {
    let (mut size, changes, full) = (window.inner_size(), old != new, fills_screen(window));
    if changes && !full {
        size = scaled(size, new / old);
        let fixed = (!o.resizable).then_some(size);
        window.set_min_inner_size(Some(fixed.unwrap_or_else(|| smallest(o, new))));
        window.set_max_inner_size(fixed);
    }
    // It only fails when the system no longer waits for the answer.
    _ = answer.request_inner_size(size);
    changes && full
}

/// Tells X11 the smallest size of a window whose scale changed while it filled the screen. Returns
/// whether that has to wait: Xfwm4 never gives a window its old size back when that is too small by
/// now.
pub fn limit(window: &Window, o: &Options, scale: f64) -> bool {
    if fills_screen(window) {
        return true;
    }
    let min = smallest(o, scale);
    window.set_min_inner_size(Some(min));
    let size = window.inner_size();
    if size.width < min.width || size.height < min.height {
        let (w, h) = (size.width.max(min.width), size.height.max(min.height));
        _ = window.request_inner_size(PhysicalSize::new(w, h));
    }
    false
}

fn smallest(o: &Options, scale: f64) -> PhysicalSize<u32> {
    LogicalSize::<f32>::from(o.min_size).to_physical(scale)
}

fn fills_screen(window: &Window) -> bool {
    window.is_maximized() || window.fullscreen().is_some()
}

fn scaled(size: PhysicalSize<u32>, by: f64) -> PhysicalSize<u32> {
    let side = |v: u32| (f64::from(v) * by).round() as u32;
    PhysicalSize::new(side(size.width), side(size.height))
}

/// Whether a window can show a frame. A minimized window keeps its size on some systems, and
/// still has to rest until it is back.
pub fn can_show(window: &Window, occluded: bool) -> bool {
    can_show_state(occluded, window.is_minimized(), window.inner_size())
}

fn can_show_state(occluded: bool, minimized: Option<bool>, size: PhysicalSize<u32>) -> bool {
    !occluded && minimized != Some(true) && size.width > 0 && size.height > 0
}

/// The card that the screen of a window is connected to.
pub fn card_of(window: &Window) -> Option<Card> {
    let screen = window.current_monitor().or_else(|| window.primary_monitor());
    screen.and_then(|s| display::card_of(&s))
}

/// Shrinks the window to the screen if needed and puts it in the given place, or in the middle,
/// a little above the center. A corner that is given in pixels goes first, if it is on a screen.
pub fn fit(window: &Window, place: Place, corner: Option<(i32, i32)>) {
    let kept = corner.map(PhysicalPosition::from).filter(|c| is_reachable(window, *c));
    if let Some(c) = kept {
        // Before the size, because that depends on the screen the window is on.
        window.set_outer_position(c);
    }
    let Some(m) = window.current_monitor().or_else(|| window.primary_monitor()) else { return };
    let (screen, corner) = (m.size(), m.position());
    // Room for the title bar and the task bar.
    let reserve = (96.0 * m.scale_factor()) as u32;
    let size = window.inner_size();
    let w = size.width.min(screen.width.saturating_sub(reserve / 4));
    let h = size.height.min(screen.height.saturating_sub(reserve));
    if (w, h) != (size.width, size.height) && w > 0 && h > 0 {
        _ = window.request_inner_size(PhysicalSize::new(w, h));
    }
    if kept.is_some() {
        return;
    }
    let (x, y) = match place {
        Place::Top(y) => (
            (screen.width.saturating_sub(window.outer_size().width) / 2) as i32,
            (f64::from(y) * m.scale_factor()).round() as i32,
        ),
        Place::Center => (
            (screen.width.saturating_sub(w) / 2) as i32,
            (screen.height.saturating_sub(h + reserve / 2) / 3) as i32,
        ),
        Place::Corner(x, y) => {
            let outer = window.outer_size();
            let from = |v: f32, screen: u32, size: u32| {
                let v = (f64::from(v) * m.scale_factor()).round() as i32;
                if v.is_negative() { screen as i32 - size as i32 + v } else { v }
            };
            (from(x, screen.width, outer.width), from(y, screen.height, outer.height))
        }
    };
    let (x, y) = (corner.x + x, corner.y + y);
    window.set_outer_position(PhysicalPosition::new(x, y));
}

/// Where a window opens next to another one: a little lower and further right, so that both can be
/// seen, and still on the screen.
pub fn beside(first: &Window, new: &Window) -> Option<(i32, i32)> {
    /// Distance in points, about as much as a title bar.
    const STEP: f64 = 36.0;
    let (screen, corner) = (first.current_monitor()?, first.outer_position().ok()?);
    let step = (STEP * screen.scale_factor()) as i32;
    let (from, all) = (screen.position(), screen.size());
    let size = new.outer_size();
    Some((
        step_along(corner.x, step, from.x..from.x + all.width as i32, size.width),
        step_along(corner.y, step, from.y..from.y + all.height as i32, size.height),
    ))
}

/// A step further along one side of the screen, for a window of this size.
fn step_along(at: i32, step: i32, screen: Range<i32>, size: u32) -> i32 {
    // The start of the window counts more than its end.
    (at + step).min(screen.end - size as i32 - step).max(screen.start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_window_opens_beside_the_first_and_on_the_screen() {
        assert_eq!(step_along(100, 36, 0..1920, 400), 136);
        assert_eq!(step_along(1500, 36, 0..1920, 400), 1484, "not over the edge");
        assert_eq!(step_along(100, 36, 0..1920, 2500), 0, "the start can be seen");
        assert_eq!(step_along(-1900, 36, -1920..0, 400), -1864, "a screen on the left");
    }

    #[test]
    fn edges_and_corners_are_found() {
        let at = |x, y| edge_at(PhysicalPosition::new(x, y), PhysicalSize::new(400, 300), 6.0);
        assert_eq!(at(200.0, 150.0), None);
        assert_eq!(at(10.0, 10.0), None, "the corner does not reach inwards");
        assert_eq!(at(2.0, 150.0), Some(ResizeDirection::West));
        assert_eq!(at(399.0, 150.0), Some(ResizeDirection::East));
        assert_eq!(at(200.0, 1.0), Some(ResizeDirection::North));
        assert_eq!(at(200.0, 299.0), Some(ResizeDirection::South));
        assert_eq!(at(12.0, 1.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(398.0, 290.0), Some(ResizeDirection::SouthEast));
    }

    #[test]
    fn a_minimized_window_shows_nothing_even_when_it_keeps_its_size() {
        let size = PhysicalSize::new(594, 396);
        assert!(can_show_state(false, Some(false), size));
        assert!(!can_show_state(false, Some(true), size), "Linux keeps the size");
        assert!(!can_show_state(true, Some(false), size));
        assert!(!can_show_state(false, Some(false), PhysicalSize::new(0, 396)));
        assert!(can_show_state(false, None, size), "unknown is not minimized");
    }
}
