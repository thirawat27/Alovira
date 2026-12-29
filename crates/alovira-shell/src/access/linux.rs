//! Tells the screen readers of Linux about a window, over D-Bus.
//!
//! It takes the place of the adapter in `accesskit_winit`, which needs an older version of `zbus`
//! than everything else here.

use accesskit::{
    ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Rect, TreeUpdate,
};
use accesskit_winit::{Event, WindowEvent as AccessEvent};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

/// Has the same methods as [`accesskit_winit::Adapter`].
pub struct Adapter(nexaccess_unix::Adapter);

/// Hands on what a screen reader asks for to the thread of the windows.
#[derive(Clone)]
struct Teller<T: 'static> {
    window_id: WindowId,
    proxy: EventLoopProxy<T>,
}

impl<T: From<Event> + Send> Teller<T> {
    fn tell(&self, window_event: AccessEvent) {
        // It can only fail when the program is ending anyway.
        _ = self.proxy.send_event(Event { window_id: self.window_id, window_event }.into());
    }
}

impl<T: From<Event> + Send> ActivationHandler for Teller<T> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.tell(AccessEvent::InitialTreeRequested);
        None
    }
}

impl<T: From<Event> + Send> ActionHandler for Teller<T> {
    fn do_action(&mut self, request: ActionRequest) {
        self.tell(AccessEvent::ActionRequested(request));
    }
}

impl<T: From<Event> + Send> DeactivationHandler for Teller<T> {
    fn deactivate_accessibility(&mut self) {
        self.tell(AccessEvent::AccessibilityDeactivated);
    }
}

impl Adapter {
    pub fn with_event_loop_proxy<T: From<Event> + Send>(
        _: &ActiveEventLoop,
        window: &Window,
        proxy: EventLoopProxy<T>,
    ) -> Self {
        let teller = || Teller { window_id: window.id(), proxy: proxy.clone() };
        Self(nexaccess_unix::Adapter::new(teller(), teller(), teller()))
    }

    pub fn update_if_active(&mut self, tree: impl FnOnce() -> TreeUpdate) {
        self.0.update_if_active(tree);
    }

    pub fn process_event(&mut self, window: &Window, e: &WindowEvent) {
        match e {
            WindowEvent::Focused(on) => self.0.update_window_focus_state(*on),
            WindowEvent::Moved(corner) => self.set_bounds(window, *corner, window.inner_size()),
            WindowEvent::Resized(size) => {
                self.set_bounds(window, window.outer_position().unwrap_or_default(), *size);
            }
            _ => {}
        }
    }

    /// Wayland does not tell where a window is. It counts as in the corner of the screen then.
    fn set_bounds(
        &mut self,
        window: &Window,
        outer: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
    ) {
        let inner = window.inner_position().unwrap_or_default();
        self.0.set_root_window_bounds(area(outer, window.outer_size()), area(inner, size));
    }
}

fn area(corner: PhysicalPosition<i32>, size: PhysicalSize<u32>) -> Rect {
    let (corner, size) = (corner.cast::<f64>(), size.cast::<f64>());
    Rect::new(corner.x, corner.y, corner.x + size.width, corner.y + size.height)
}
