//! What winit does not tell: which graphics card a screen is connected to, and where the pointer
//! is while it is over other windows.

use alovira_wgpu::Card;
use winit::monitor::MonitorHandle;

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
