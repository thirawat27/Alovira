//! A window without a screen, for the tests that use widgets like a person would.

use alovira_core::context::{FrameOutput, Viewport};
use alovira_core::input::Event;
use alovira_core::{Context, Ui, Vec2, vec2};
use alovira_widgets::run;

pub const VIEWPORT: Viewport = Viewport { size: vec2(800.0, 600.0), pixels_per_point: 1.0 };

/// A window with a page that shows and changes `state`.
pub struct Sim<S> {
    pub ctx: Context,
    time: f64,
    pub state: S,
    pub page: fn(&mut Ui, &mut S),
    pub view: Viewport,
    pub out: FrameOutput,
    /// Frames that follow after a click or a drag.
    rest: usize,
}

// Not every test uses all of it.
#[allow(dead_code)]
impl<S> Sim<S> {
    pub fn start(mut ctx: Context, rest: usize, state: S, page: fn(&mut Ui, &mut S)) -> Self {
        let out = ctx.run(VIEWPORT, 0.0, [], |_| {});
        let mut sim = Self { ctx, time: 0.0, state, page, view: VIEWPORT, out, rest };
        sim.idle(2);
        sim
    }

    pub fn frame(&mut self, events: impl IntoIterator<Item = Event>) {
        self.time += 1.0 / 60.0;
        let (state, page) = (&mut self.state, self.page);
        self.out = self.ctx.run(self.view, self.time, events, |ctx| run(ctx, |ui| page(ui, state)));
    }

    pub fn idle(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame([]);
        }
    }

    pub fn click(&mut self, at: Vec2) {
        self.frame([Event::PointerMoved(at)]);
        self.frame([Event::PointerDown]);
        self.frame([Event::PointerUp]);
        self.idle(self.rest);
    }

    /// Like [`Sim::drag`], without letting go.
    pub fn pull(&mut self, from: Vec2, to: Vec2) {
        self.frame([Event::PointerMoved(from)]);
        self.frame([Event::PointerDown]);
        for i in 1..=20 {
            self.frame([Event::PointerMoved(from.lerp(to, i as f32 / 20.0))]);
        }
    }

    pub fn drag(&mut self, from: Vec2, to: Vec2) {
        self.pull(from, to);
        self.idle(30);
        self.frame([Event::PointerUp]);
        self.idle(self.rest);
    }
}
