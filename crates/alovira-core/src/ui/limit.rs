//! Parts whose widgets are turned off, faded, cut off or made of something else.

use super::Ui;
use crate::finish::Finish;
use crate::geometry::Rect;
use crate::paint::Mask;
use crate::theme::Surface;

impl Ui<'_> {
    /// Whether widgets react to input.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Dims widgets and takes away their input while the condition is false.
    pub fn enabled<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
        let opacity = self.limits.opacity;
        if !on && self.enabled {
            self.limits.opacity *= 0.4;
        }
        let result = self.reachable(on, f);
        self.limits.opacity = opacity;
        result
    }

    /// Takes away the input of widgets while the condition is false, and does not dim them. For
    /// things that are on their way out.
    pub fn reachable<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.enabled;
        self.enabled &= on;
        let result = f(self);
        self.enabled = before;
        result
    }

    /// Runs code without showing it. Text is shaped and sizes are measured, so a page is
    /// ready when it appears.
    pub fn hidden<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = std::mem::replace(&mut self.limits.hidden, true);
        self.ctx.set_hidden(true);
        let place = (self.cursor, self.used, self.first);
        let result = f(self);
        (self.cursor, self.used, self.first) = place;
        self.ctx.set_hidden(false);
        self.limits.hidden = before;
        result
    }

    /// Draws widgets with less opacity.
    pub fn faded<R>(&mut self, opacity: f32, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.limits.opacity;
        self.limits.opacity *= opacity.clamp(0.0, 1.0);
        let result = f(self);
        self.limits.opacity = before;
        result
    }

    /// Draws widgets only inside of a rectangle.
    pub fn clipped<R>(&mut self, clip: Rect, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = self.limits.clip;
        self.limits.clip = before.intersect(clip);
        let result = f(self);
        self.limits.clip = before;
        result
    }

    /// Draws widgets only where a mask lets them through.
    pub fn masked<R>(&mut self, mask: Mask, f: impl FnOnce(&mut Ui) -> R) -> R {
        self.limits.masks.push(mask);
        let result = f(self);
        self.limits.masks.pop();
        result
    }

    /// Runs code for widgets that lie on another surface.
    pub fn on_surface<R>(&mut self, surface: Surface, f: impl FnOnce(&mut Ui) -> R) -> R {
        let before = std::mem::replace(&mut self.surface, surface);
        let result = f(self);
        self.surface = before;
        result
    }

    /// Runs code for widgets that are made of something else than the rest of the window. What
    /// opens above them, such as a menu, is made of it as well.
    pub fn made_of<R>(&mut self, finish: Finish, f: impl FnOnce(&mut Ui) -> R) -> R {
        let t = &mut self.ctx.theme;
        let before = [t.regular.finish, t.clear.finish, t.thick.finish];
        (t.regular.finish, t.clear.finish, t.thick.finish) = (finish, finish, finish);
        let result = f(self);
        let t = &mut self.ctx.theme;
        [t.regular.finish, t.clear.finish, t.thick.finish] = before;
        result
    }
}
