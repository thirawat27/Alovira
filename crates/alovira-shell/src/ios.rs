//! What winit does not ask an iPhone or an iPad for.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, available};
use objc2_foundation::{NSArray, NSString, NSURL, ns_string};
use objc2_ui_kit::{
    UIApplication, UIPasteboard, UIScene, UIScreen, UITraitCollection, UITraitEnvironment,
    UIUserInterfaceStyle, UIView, UIWindowScene,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// Whether the system shows programs dark, if it tells.
pub fn is_dark() -> Option<bool> {
    let mtm = MainThreadMarker::new()?;
    if !available!(ios = 13.0) {
        return None;
    }
    // The window may not be there yet.
    #[expect(deprecated)]
    let now = UIScreen::mainScreen(mtm).traitCollection();
    let is = |style| {
        let wanted = UITraitCollection::traitCollectionWithUserInterfaceStyle(style);
        // What replaces it needs `unsafe`.
        #[expect(deprecated)]
        now.containsTraitsInCollection(Some(&wanted))
    };
    if is(UIUserInterfaceStyle::Dark) {
        Some(true)
    } else {
        is(UIUserInterfaceStyle::Light).then_some(false)
    }
}

/// Where the keyboard begins, in points below the upper edge of the window. Without a keyboard that is
/// the end of the free part.
pub fn keyboard_top(window: &Window) -> Option<f64> {
    if !available!(ios = 15.0) {
        return None;
    }
    let frame = view_of(window)?.keyboardLayoutGuide().layoutFrame();
    // It is empty until the system has placed it.
    (frame.size.width > 0.0).then_some(frame.origin.y)
}

/// Opens an address in the browser.
pub fn open(url: &str) {
    let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else { return };
    if let Some(scene) = scenes().first() {
        // The system tells the user when it fails.
        scene.openURL_options_completionHandler(&url, None, None);
    }
}

/// Puts a text into the clipboard of the system.
pub fn copy(text: &str) {
    let text = objc2::runtime::ProtocolObject::from_retained(NSString::from_str(text));
    UIPasteboard::generalPasteboard().setObjects(&NSArray::from_retained_slice(&[text]));
}

/// The text in the clipboard of the system, which may ask the user first.
pub fn copied() -> Option<String> {
    let board = UIPasteboard::generalPasteboard();
    [ns_string!("public.utf8-plain-text"), ns_string!("public.text")].into_iter().find_map(|kind| {
        let value = board.valueForPasteboardType(kind)?;
        value.downcast::<NSString>().ok().map(|text| text.to_string())
    })
}

fn scenes() -> Vec<Retained<UIScene>> {
    let Some(mtm) = MainThreadMarker::new().filter(|_| available!(ios = 13.0)) else {
        return Vec::new();
    };
    UIApplication::sharedApplication(mtm).connectedScenes().to_vec()
}

/// The view that winit draws into.
fn view_of(window: &Window) -> Option<Retained<UIView>> {
    let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else { return None };
    let windows = scenes()
        .into_iter()
        .filter_map(|s| s.downcast::<UIWindowScene>().ok())
        .flat_map(|s| s.windows().to_vec());
    // The system has windows of its own there.
    windows
        .filter_map(|w| w.rootViewController()?.view())
        .find(|v| Retained::as_ptr(v).cast() == handle.ui_view.as_ptr().cast_const())
}
