//! Glass that turns light or dark with what lies behind it.

use crate::context::Context;
use crate::id::Id;
use crate::paint::Glass;
use crate::spring::{Motion, Spring};
use crate::theme::Surface;

/// What the renderer measured behind a piece of glass.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
pub struct Measurement {
    /// Mean brightness, 0 to 1.
    pub mean: f32,
    /// How much the brightness varies.
    pub deviation: f32,
}

#[derive(Clone, Copy)]
struct Appearance {
    measured: Option<Measurement>,
    dark: bool,
    darkness: Option<Spring>,
    shadow: Option<Spring>,
}

impl Context {
    /// Takes a measurement from the renderer. Returns whether it changes how the glass
    /// looks, so that a frame is needed.
    #[doc(hidden)]
    pub fn set_measurement(&mut self, id: Id, new: Measurement) -> bool {
        let Some(mut a) = self.try_get::<Appearance>(id) else { return false };
        let changed = match a.measured {
            None => {
                // The first measurement is adopted without a visible change of mind.
                a.darkness = None;
                true
            }
            Some(old) => {
                (old.mean - new.mean).abs() > 0.012 || (old.deviation - new.deviation).abs() > 0.02
            }
        };
        if changed {
            a.measured = Some(new);
            self.set(id, a);
        }
        changed
    }

    /// Decides whether glass is light or dark and returns the surface for its labels.
    ///
    /// Adaptive glass follows its backdrop, other glass follows the theme. Call it once per
    /// frame before the glass is painted.
    pub fn prepare_glass(&mut self, id: Id, glass: &mut Glass, adaptive: bool) -> Surface {
        let theme_dark = self.theme.dark;
        let mut a = self.try_get(id).unwrap_or(Appearance {
            measured: None,
            dark: theme_dark,
            darkness: None,
            shadow: None,
        });
        // Only glass looks different on another backdrop.
        let see_through = glass.material.finish.is_glass();
        if !see_through {
            a.measured = None;
        }
        if !adaptive || !self.theme.adaptive || !see_through {
            a.dark = theme_dark;
        } else if let Some(m) = a.measured {
            // Two thresholds, so glass over a medium backdrop does not flicker.
            let (to_dark, to_light) = if theme_dark { (0.62, 0.78) } else { (0.30, 0.44) };
            a.dark = if a.dark { m.mean <= to_light } else { m.mean < to_dark };
        }
        let deviation = a.measured.map_or(0.0, |m| m.deviation);
        let targets = [if a.dark { 1.0 } else { 0.0 }, (4.0 * deviation).min(1.0)];
        let dt = self.dt();
        let mut moving = false;
        let mut follow = |s: &mut Option<Spring>, target: f32, response: f32| {
            let s = s.get_or_insert(Spring::new(target));
            moving |= s.step(target, Motion::new(response, 1.0), dt);
            s.value.clamp(0.0, 1.0)
        };
        glass.darkness = follow(&mut a.darkness, targets[0], 0.32);
        glass.shadow_boost = follow(&mut a.shadow, targets[1], 0.4);
        glass.measure = see_through.then_some(id);
        self.set(id, a);
        if moving {
            self.request_repaint();
        }
        let contrast = self.theme.increase_contrast;
        Surface { glass: see_through, darkness: glass.darkness, contrast }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::Viewport;
    use crate::geometry::{rect, vec2};
    use crate::material::Material;
    use crate::paint::Outline;
    use crate::text::TextEngine;

    fn darkness(ctx: &mut Context, frame: u32) -> f32 {
        let mut out = 0.0;
        let view = Viewport { size: vec2(100.0, 100.0), pixels_per_point: 1.0 };
        ctx.run(view, frame as f64 / 60.0, [], |ctx| {
            let shape = Outline::new(rect(0.0, 0.0, 50.0, 20.0), 4.0);
            let mut g = Glass::new(shape, Material::REGULAR);
            out = ctx.prepare_glass(Id::new("glass"), &mut g, true).darkness;
        });
        out
    }

    #[test]
    fn follows_its_backdrop_without_flicker() {
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        let id = Id::new("glass");
        let see =
            |ctx: &mut Context, mean| ctx.set_measurement(id, Measurement { mean, deviation: 0.0 });
        assert!(!see(&mut ctx, 0.1), "unknown glass is ignored");
        assert_eq!(darkness(&mut ctx, 0), 0.0);
        assert!(see(&mut ctx, 0.1));
        assert_eq!(darkness(&mut ctx, 1), 1.0, "the first measurement applies at once");
        assert!(!see(&mut ctx, 0.105), "a tiny change needs no frame");
        assert!(see(&mut ctx, 0.40));
        for i in 2..90 {
            assert_eq!(darkness(&mut ctx, i), 1.0, "between the thresholds nothing changes");
        }
        see(&mut ctx, 0.5);
        let first = darkness(&mut ctx, 90);
        assert!(first > 0.0 && first < 1.0, "later changes are animated");
        for i in 91..200 {
            darkness(&mut ctx, i);
        }
        assert_eq!(darkness(&mut ctx, 200), 0.0);
    }
}
