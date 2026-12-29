//! What winit does not offer: which graphics card a screen is connected to, where the pointer is
//! while it is over other windows, color in a window that no graphics card draws into yet, and
//! memory that is not used.

use alovira_wgpu::Card;
use winit::monitor::MonitorHandle;
use winit::window::Window;

/// The card that shows this screen. `None` where the system does not tell.
#[cfg(windows)]
pub fn card_of(screen: &MonitorHandle) -> Option<Card> {
    use winit::platform::windows::MonitorHandleExtWindows;
    let name = screen.native_id();
    winsafe::EnumDisplayDevices(None, None)
        .map_while(Result::ok)
        .find(|d| d.DeviceName() == name)
        .and_then(|d| parse(&d.DeviceID()))
}

/// The card that shows this screen. `None` where the system does not tell.
#[cfg(not(windows))]
pub fn card_of(_: &MonitorHandle) -> Option<Card> {
    None
}

/// Place of the pointer in pixels, on all screens together. `None` where the system does not tell.
#[cfg(windows)]
pub fn pointer() -> Option<(i32, i32)> {
    winsafe::GetCursorPos().ok().map(|p| (p.x, p.y))
}

/// Place of the pointer in pixels, on all screens together. `None` where the system does not tell.
#[cfg(not(windows))]
pub fn pointer() -> Option<(i32, i32)> {
    None
}

/// Whether a window belongs to X11.
pub fn is_x11(window: &Window) -> bool {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle().map(|h| h.as_raw());
    matches!(handle, Ok(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)))
}

/// Fills a window with a color, without a graphics card.
#[cfg(windows)]
pub fn fill(window: &Window, [r, g, b]: [u8; 3]) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(RawWindowHandle::Win32(own)) = window.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let fill = |h: winsafe::HWND| {
        if h.ptr() as isize != own.hwnd.get() {
            return true;
        }
        let paint = || -> winsafe::SysResult<()> {
            let brush = winsafe::HBRUSH::CreateSolidBrush(winsafe::COLORREF::from_rgb(r, g, b))?;
            h.GetDC()?.FillRect(h.GetClientRect()?, &brush)
        };
        // Without the color the window is black until its first frame.
        _ = paint();
        false
    };
    // It calls it an error when the search ends early.
    _ = winsafe::EnumThreadWindows(winsafe::GetCurrentThreadId(), fill);
}

/// Fills a window with a color, without a graphics card.
#[cfg(not(windows))]
pub fn fill(_: &Window, _: [u8; 3]) {}

/// Hands the memory of the program to the system, which brings back what is used again.
#[cfg(windows)]
pub fn give_memory_back() {
    // Without success everything stays as it was.
    _ = winsafe::HPROCESS::GetCurrentProcess().EmptyWorkingSet();
}

/// Hands the memory of the program to the system. Others look for unused memory on their own.
#[cfg(not(windows))]
pub fn give_memory_back() {}

/// Reads an address such as `PCI\VEN_10DE&DEV_28A1&SUBSYS_3D7A103C&REV_A1`.
#[cfg_attr(not(windows), allow(dead_code))]
fn parse(address: &str) -> Option<Card> {
    let number = |name: &str| {
        let start = address.find(name)? + name.len();
        u32::from_str_radix(address.get(start..start + 4)?, 16).ok()
    };
    Some(Card { vendor: number("VEN_")?, device: number("DEV_")? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_cards_are_read() {
        let card = Card { vendor: 0x10DE, device: 0x28A1 };
        assert_eq!(parse(r"PCI\VEN_10DE&DEV_28A1&SUBSYS_3D7A103C&REV_A1"), Some(card));
        for odd in ["", r"ROOT\BasicDisplay", "VEN_10", "VEN_10DE&DEV_", "VEN_ก&DEV_ข"] {
            assert_eq!(parse(odd), None, "{odd}");
        }
    }
}
