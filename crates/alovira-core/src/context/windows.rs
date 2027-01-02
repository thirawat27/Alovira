//! More than one window.

use super::{Command, Context, WindowState};

/// A window to open next to the first one, with [`Context::open_window`].
///
/// ```
/// use alovira_core::NewWindow;
///
/// let settings = NewWindow::new("settings").title("Settings").size(420.0, 520.0).fixed_size();
/// assert_eq!(settings.min_size, (420.0, 520.0).into());
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[must_use = "a window only opens with `open_window`"]
pub struct NewWindow {
    /// What the program calls it. See [`Context::window`].
    pub name: String,
    /// Text in its title bar.
    pub title: String,
    /// Size in points. Smaller screens get a smaller window.
    pub size: crate::Vec2,
    /// Smallest size in points.
    pub min_size: crate::Vec2,
    /// Whether the user can change the size.
    pub resizable: bool,
    /// Whether it stays above all others.
    pub on_top: bool,
    /// Whether it goes without the title bar and the border of the system.
    pub frameless: bool,
}

impl NewWindow {
    /// A window with this name, which is also its title.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            title: name.clone(),
            name,
            size: crate::vec2(640.0, 480.0),
            min_size: crate::vec2(240.0, 160.0),
            resizable: true,
            on_top: false,
            frameless: false,
        }
    }

    /// Text in its title bar.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Size in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = crate::vec2(width, height);
        self.min_size = self.min_size.min(self.size);
        self
    }

    /// Smallest size in points.
    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_size = crate::vec2(width, height);
        self
    }

    /// Keeps the user from changing the size.
    pub fn fixed_size(mut self) -> Self {
        (self.resizable, self.min_size) = (false, self.size);
        self
    }

    /// Keeps it above all other windows.
    pub fn always_on_top(mut self) -> Self {
        self.on_top = true;
        self
    }

    /// Leaves out the title bar and the border of the system.
    pub fn frameless(mut self) -> Self {
        self.frameless = true;
        self
    }
}

impl Context {
    /// Name of the window that is being described. The first one has an empty name.
    ///
    /// Every window has a context of its own, and the program describes one after the other:
    ///
    /// ```
    /// use alovira_core::{NewWindow, Ui};
    ///
    /// fn program(ui: &mut Ui) {
    ///     match ui.ctx.window() {
    ///         "settings" => { /* what is in the settings */ }
    ///         // Once, because every call brings the window to the front.
    ///         _ if ui.ctx.frame() == 1 => ui.ctx.open_window(NewWindow::new("settings")),
    ///         _ => { /* what is in the first window */ }
    ///     }
    /// }
    /// ```
    pub fn window(&self) -> &str {
        &self.window
    }

    /// Tells which window this is. Only what opens windows needs it, and tests.
    pub fn set_window(&mut self, name: impl Into<String>) {
        self.window = name.into();
    }

    /// How the system shows the window now. After a [`Command`] that changes it, this follows with a later frame.
    pub fn window_state(&self) -> WindowState {
        self.window_state
    }

    /// Tells how the window is shown. Only what opens windows needs it, and tests.
    pub fn set_window_state(&mut self, state: WindowState) {
        self.window_state = state;
    }

    /// How many times as large as usual everything in the window is.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Shows everything in the window larger or smaller from the next frame on, from a quarter to four times as
    /// large. Sizes in points stay the same for the program, and less of them fit into the window.
    pub fn set_zoom(&mut self, zoom: f32) {
        let zoom = if zoom.is_finite() { zoom.clamp(0.25, 4.0) } else { 1.0 };
        if zoom == self.zoom {
            return;
        }
        // The pointer stays where it is on the screen.
        let change = self.zoom / zoom;
        self.input.press_origin = self.input.press_origin * change;
        if let Some(p) = &mut self.input.pointer {
            *p = *p * change;
        }
        self.zoom = zoom;
        self.request_repaint();
    }

    /// Lets the user zoom with the command key and plus, minus or zero, as in a browser. Call it in each frame
    /// of a program that wants this. Returns whether the zoom changed, for a program that keeps it.
    ///
    /// ```
    /// use alovira_core::Ui;
    ///
    /// fn page(ui: &mut Ui) {
    ///     if ui.ctx.zoom_with_keys() {
    ///         println!("{} is the new zoom", ui.ctx.zoom());
    ///     }
    /// }
    /// ```
    pub fn zoom_with_keys(&mut self) -> bool {
        const STEPS: [f32; 13] =
            [0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
        let before = self.zoom;
        // The plus is above the equals sign on many keyboards.
        if self.input.take_shortcut('+') || self.input.take_shortcut('=') {
            self.set_zoom(STEPS.into_iter().find(|s| *s > before + 0.001).unwrap_or(before));
        }
        if self.input.take_shortcut('-') {
            self.set_zoom(STEPS.into_iter().rfind(|s| *s < before - 0.001).unwrap_or(before));
        }
        if self.input.take_shortcut('0') {
            self.set_zoom(1.0);
        }
        self.zoom != before
    }

    /// Opens another window after this frame. One that is open under this name already comes to
    /// the front instead. It closes with the first window, or on its own when the user or the
    /// program closes it. All windows share one theme.
    pub fn open_window(&mut self, window: NewWindow) {
        self.commands.push(Command::OpenWindow(window));
    }

    /// Closes the window with this name after this frame. [`Command::Close`] closes the one that
    /// is being described.
    pub fn close_window(&mut self, name: impl Into<String>) {
        self.commands.push(Command::CloseWindow(name.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::input::{Event, Key, Modifiers};
    use crate::{TextStyle, vec2};

    const VIEW: Viewport = Viewport::new(vec2(200.0, 100.0), 1.0);

    #[test]
    fn the_pointer_follows_the_zoom_also_in_a_mirror() {
        for right_to_left in [false, true] {
            let mut ctx = Context::default();
            ctx.theme.right_to_left = right_to_left;
            ctx.run(VIEW, 0.0, [Event::PointerMoved(vec2(100.0, 60.0))], |ctx| ctx.set_zoom(2.0));
            assert_eq!(ctx.input.pointer, Some(vec2(50.0, 30.0)), "{right_to_left}");
        }
    }

    #[test]
    fn windows_open_and_close_after_the_frame() {
        let mut ctx = Context::default();
        assert_eq!(ctx.window(), "");
        ctx.set_window("settings");
        let new = NewWindow::new("help").size(100.0, 80.0);
        assert_eq!(new.min_size, vec2(100.0, 80.0), "never larger than the window");
        let asked = new.clone();
        let out = ctx.run(VIEW, 0.0, [], move |ctx| {
            assert_eq!(ctx.window(), "settings");
            if ctx.frame() == 1 {
                ctx.open_window(asked.clone());
                ctx.close_window("old");
            }
        });
        let expected = [Command::OpenWindow(new), Command::CloseWindow("old".into())];
        assert_eq!(out.commands, expected);
    }

    #[test]
    fn the_keys_zoom_and_the_pointer_stays_where_it_is() {
        let mut ctx = Context::default();
        let keys = |key| {
            let held = Modifiers { command: true, ..Modifiers::default() };
            [Event::Modifiers(held), Event::Key(Key::Char(key))]
        };
        ctx.run(VIEW, 0.0, [Event::PointerMoved(vec2(100.0, 50.0))], |_| {});
        for (key, zoom) in [('+', 1.1), ('=', 1.25), ('-', 1.1), ('0', 1.0), ('-', 0.9)] {
            let mut changed = false;
            let out = ctx.run(VIEW, 0.1, keys(key), |ctx| changed |= ctx.zoom_with_keys());
            assert!(changed && out.repaint == crate::context::Repaint::Now, "{key}");
            assert_eq!(ctx.zoom(), zoom, "{key}");
        }
        let p = ctx.input.pointer.unwrap_or_default();
        assert!(p.distance(vec2(100.0, 50.0) / 0.9) < 0.01, "{p:?}");
        for (wrong, right) in [(f32::NAN, 1.0), (0.0, 0.25), (100.0, 4.0)] {
            ctx.set_zoom(wrong);
            assert_eq!(ctx.zoom(), right);
        }
        let large = VIEW.zoomed(2.0);
        assert_eq!((large.size, large.pixels_per_point), (vec2(100.0, 50.0), 2.0));
        assert_eq!(VIEW.zoomed(0.0), VIEW);
    }

    #[test]
    fn images_of_two_windows_never_have_the_same_name() {
        let (mut a, mut b) = (Context::default(), Context::default());
        let ids = [a.new_image(), b.new_image(), a.new_image(), b.new_image()];
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[..i].contains(id));
        }
    }

    #[test]
    fn text_looks_the_same_in_every_window() {
        let mut first = Context::default();
        let mut second = Context { text: first.text.same_fonts(), ..Context::default() };
        for text in ["Hello", "ที่นี่ น้ำใจ", "漢字 \u{1F600}"] {
            let style = TextStyle::new(17.0);
            let sizes = [&mut first, &mut second].map(|c| c.text.layout(text, &style, None).size);
            assert_eq!(sizes[0], sizes[1], "{text}");
        }
    }
}
