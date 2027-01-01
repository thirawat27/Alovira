//! The window of the system: how it is made, where it opens, and how it looks.

use std::ops::Range;

use alovira_core::context::{Viewport, WindowState};
use alovira_core::{Color, Cursor, Insets};
use alovira_wgpu::Card;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Icon, ResizeDirection, Window, WindowAttributes, WindowLevel};

use super::kept::is_reachable;
use crate::{ONE_WINDOW, Options, Place, TitleBarColors, display, viewport};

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
    #[cfg(target_family = "wasm")]
    let attributes = {
        use winit::platform::web::WindowAttributesExtWebSys;
        attributes.with_canvas(super::page::canvas(&o.title))
    };
    let mut attributes = attributes;
    if ONE_WINDOW {
        // The page or the phone decides how large it is.
        (attributes.inner_size, attributes.min_inner_size) = (None, None);
    }
    attributes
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
    let told = events.system_theme().map(|t| t == winit::window::Theme::Dark);
    // There winit does not tell.
    #[cfg(all(target_os = "android", feature = "android"))]
    let told = told.or_else(crate::android::is_dark);
    #[cfg(target_os = "ios")]
    let told = told.or_else(crate::ios::is_dark);
    told
}

/// A color without its opacity.
pub fn bytes(c: Color) -> [u8; 3] {
    let [r, g, b, _] = c.to_array().map(|v| (v * 255.0).round() as u8);
    [r, g, b]
}

/// How much of a window is drawn, in pixels.
pub fn size_of(window: &Window) -> PhysicalSize<u32> {
    // There the inner one leaves out what lies below the camera and the bars.
    if cfg!(target_os = "ios") { window.outer_size() } else { window.inner_size() }
}

/// What a window shows. `None` when it has no size.
pub fn viewport_of(window: &Window, zoom: f32) -> Option<Viewport> {
    let (size, scale) = (size_of(window), window.scale_factor() as f32);
    let seen = size.width > 0 && size.height > 0;
    seen.then(|| {
        let view = viewport((size.width, size.height), scale);
        let view = match free_part(window) {
            Some((min, max)) => view.with_insets(insets(size, (min, max), scale)),
            None => view,
        };
        view.zoomed(zoom)
    })
}

/// How the system shows a window.
pub fn state_of(window: &Window) -> WindowState {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        return WindowState::new(false, true, false);
    }
    let full = window.fullscreen().is_some();
    WindowState::new(window.is_maximized() && !full, full, window.is_minimized() == Some(true))
}

/// The corners of the part of the window that the system does not cover, in pixels.
#[cfg(target_os = "android")]
fn free_part(window: &Window) -> Option<((i32, i32), (i32, i32))> {
    use winit::platform::android::WindowExtAndroid;
    let r = window.content_rect();
    // It is empty until the system tells it.
    let free =
        (r.right > r.left && r.bottom > r.top).then_some(((r.left, r.top), (r.right, r.bottom)));
    // Since Android 15 it is the whole window, and only the view for the keyboard knows what covers that.
    #[cfg(feature = "android")]
    let free = free.map(|(min, max)| {
        let ([left, top, right, bottom], size) = (crate::android::covered(), window.inner_size());
        let end = (size.width as i32 - right, size.height as i32 - bottom);
        ((min.0.max(left), min.1.max(top)), (max.0.min(end.0), max.1.min(end.1)))
    });
    free
}

/// The corners of the part of the window that the system does not cover, in pixels.
#[cfg(target_os = "ios")]
fn free_part(window: &Window) -> Option<((i32, i32), (i32, i32))> {
    let (inner, outer) = (window.inner_position().ok()?, window.outer_position().ok()?);
    let (size, min) = (window.inner_size(), (inner.x - outer.x, inner.y - outer.y));
    let mut max = (min.0 + size.width as i32, min.1 + size.height as i32);
    // That part does not end at the keyboard.
    if let Some(top) = crate::ios::keyboard_top(window) {
        max.1 = max.1.min((top * window.scale_factor()).round() as i32);
    }
    Some((min, max))
}

/// Nothing covers a window elsewhere.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn free_part(_: &Window) -> Option<((i32, i32), (i32, i32))> {
    None
}

/// What is covered at the edges of a window of this size in pixels, in points.
fn insets(size: PhysicalSize<u32>, (min, max): ((i32, i32), (i32, i32)), scale: f32) -> Insets {
    let points = |v: i32| v.max(0) as f32 / scale;
    Insets {
        left: points(min.0),
        top: points(min.1),
        right: points(size.width as i32 - max.0),
        bottom: points(size.height as i32 - max.1),
    }
}

/// The card that the screen of a window is connected to.
pub fn card_of(window: &Window) -> Option<Card> {
    let screen = window.current_monitor().or_else(|| window.primary_monitor());
    screen.and_then(|s| display::card_of(&s))
}

/// Shrinks the window to the screen if needed and puts it in the given place, or in the middle,
/// a little above the center. A corner that is given in pixels goes first, if it is on a screen.
pub fn fit(window: &Window, place: Place, corner: Option<(i32, i32)>) {
    if ONE_WINDOW {
        return;
    }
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
    fn what_a_phone_covers_is_told_in_points() {
        let size = PhysicalSize::new(1080, 2280);
        let i = insets(size, ((0, 66), (1080, 1500)), 2.0);
        assert_eq!((i.left, i.top, i.right, i.bottom), (0.0, 33.0, 0.0, 390.0));
        let i = insets(size, ((-5, 0), (1090, 2280)), 2.0);
        assert_eq!(i, Insets::all(0.0), "it may be told before the size is");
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
}
