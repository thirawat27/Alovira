//! Runs the program for a frame and draws it.

use alovira_core::Rect;
use alovira_core::context::{FrameOutput, Repaint, Viewport};
#[cfg(target_os = "android")]
use alovira_core::input::Key;
use winit::window::Window;

use super::super::picture::Missed;
use super::super::window::{edge_cursor, size_of, state_of, viewport_of};
use super::{Common, Shown};
use crate::events::cursor_icon;
use crate::performance::{Cause, name_of, record, trace};
use crate::time::{Duration, Instant};
use crate::{Program, access};

/// A frame that was described and not drawn yet.
pub(super) struct Frame {
    pub viewport: Viewport,
    pub out: FrameOutput,
    pub begin: Instant,
    ui_time: Duration,
    cause: Cause,
}

impl Shown {
    /// Runs the program for the next frame. `None` when the window has no size.
    pub(super) fn describe(
        &mut self,
        c: &mut Common<impl Program>,
        window: &Window,
        begin: Instant,
    ) -> Option<Frame> {
        let viewport = viewport_of(window, self.ctx.zoom());
        #[cfg(any(feature = "tray", feature = "mcp", target_os = "android", target_os = "ios"))]
        let viewport = {
            // One that is in the task bar has no size, and still gets clicks in the tray.
            self.viewport = viewport.or(self.viewport);
            self.viewport
        };
        let viewport = viewport?;
        #[cfg(any(target_family = "wasm", all(target_os = "android", feature = "android")))]
        self.take_typed();
        #[cfg(target_family = "wasm")]
        self.take_wishes();
        self.pace.describe();
        let time = (begin - self.start).as_secs_f64();
        let input = std::mem::take(&mut self.events);
        let cause = input.first().map(|(e, t)| (name_of(e), *t));
        c.news |= !input.is_empty() || std::mem::take(&mut self.touched);
        if self.theme != c.theme.1 {
            self.ctx.theme.clone_from(&c.theme.0);
        }
        self.ctx.set_window_state(state_of(window));
        let program = &mut c.program;
        // macOS has a place of its own for them.
        let menus = self.options.menu_bar.as_ref().filter(|_| !cfg!(target_os = "macos"));
        let out = self.ctx.run(viewport, time, input.into_iter().map(|e| e.0), |ctx| {
            alovira_widgets::run(ctx, |ui| match menus {
                Some(menus) => menus.show(ui, |ui| program.ui(ui)),
                None => program.ui(ui),
            });
        });
        #[cfg(target_os = "android")]
        if std::mem::take(&mut self.back) && self.ctx.input.take_key(Key::Escape) {
            // Nothing in the program was there to go back from.
            self.close(c);
            // The program may ask something before it lets the window go.
            self.pace.need();
        }
        if self.ctx.theme != c.theme.0 {
            c.theme = (self.ctx.theme.clone(), c.theme.1 + 1);
            c.news = true;
        }
        self.theme = c.theme.1;
        Some(Frame { viewport, out, begin, ui_time: begin.elapsed(), cause })
    }

    /// The frame to draw now: the one that waits for the graphics card, or a new one.
    fn next_frame(&mut self, c: &mut Common<impl Program>, window: &Window) -> Option<Frame> {
        let now = Instant::now();
        let Some(mut first) = self.first.take() else { return self.describe(c, window, now) };
        // The time until the window appears does not count for what moves in it.
        self.start += now - first.begin;
        if Some(first.viewport) == viewport_of(window, self.ctx.zoom()) {
            return Some(Frame { begin: now, ..first });
        }
        // The window changed in the meantime. What the program asked for still counts.
        let mut new = self.describe(c, window, now)?;
        first.out.commands.append(&mut new.out.commands);
        new.out.commands = first.out.commands;
        Some(new)
    }

    /// Draws if the window still waits for its turn.
    pub fn draw_if_waiting(&mut self, c: &mut Common<impl Program>) {
        if self.pace.waits() {
            self.draw(c);
        }
    }

    pub(super) fn draw(&mut self, c: &mut Common<impl Program>) {
        self.pace.take_turn();
        self.notice_loss();
        let Some(open) = &mut self.open else { return };
        let size = size_of(&open.window);
        if size.width == 0 || size.height == 0 {
            return;
        }
        let Some(picture) = &mut self.picture else { return };
        // Five times, which is what `.github/window.py` waits for.
        #[cfg(alovira_lose_card)]
        if self.ctx.window().is_empty()
            && self.ctx.frame() <= 100
            && self.ctx.frame().is_multiple_of(20)
        {
            picture.lose_card();
        }
        picture.fit(size);
        picture.renderer.take_measurements(|id, m| _ = self.ctx.set_measurement(id, m));
        let window = open.window.clone();
        #[cfg(feature = "mcp")]
        self.act();
        let Some(frame) = self.next_frame(c, &window) else { return };
        self.render(c, &frame);
        #[cfg(feature = "mcp")]
        self.follow_visit(c, &frame, true);

        let Some(open) = &mut self.open else { return };
        let Frame { out, begin, .. } = frame;
        let cursor = open.edge.map_or(out.cursor, edge_cursor);
        if open.cursor != cursor {
            open.cursor = cursor;
            open.window.set_cursor(cursor_icon(cursor));
        }
        open.sync_title_bar(self.ctx.theme.dark, self.options.title_bar);
        open.last_frame = (out.repaint == Repaint::Now).then_some(begin);
        self.pace.follow(out.repaint, begin);
        for command in out.commands {
            self.command(c, command);
        }
    }

    /// Draws a frame and shows it, unless it looks like the last one.
    fn render(&mut self, c: &mut Common<impl Program>, frame: &Frame) {
        let (Some(open), Some(picture)) = (&mut self.open, &mut self.picture) else { return };
        let Frame { viewport, out, begin, ui_time, cause } = frame;
        let interval = open.last_frame.map(|t| *begin - t).unwrap_or_default();
        let encoding = Instant::now();
        if let Some(nodes) = &out.access {
            let tree = || access::tree(&self.options.title, *viewport, nodes, out.focus);
            #[cfg(target_family = "wasm")]
            open.tell_page(&tree(), nodes, out.focus, self.ctx.zoom());
            #[cfg(all(target_os = "android", feature = "android-screen-reader"))]
            if let Some(s) = &mut open.spoken {
                s.tell(tree);
            }
            open.access.update_if_active(tree);
            open.told.clone_from(nodes);
        }
        let zoom = self.ctx.zoom();
        open.sync_caret(out.text_caret.map(|r| Rect::from_min_max(r.min * zoom, r.max * zoom)));
        out.commands.iter().for_each(|c| picture.renderer.apply(c));

        // The window keeps its picture, so one that looks the same is not sent again.
        if !picture.renderer.prepare(*viewport, out, &mut self.ctx.text) && !picture.expose {
            self.pace.rest(*begin, open.frame_time());
            return;
        }
        let texture = match picture.texture() {
            Ok(t) => t,
            Err(Missed::Stale) => {
                self.pace.need();
                return;
            }
            Err(Missed::Unseen) => {
                self.pace.need_if(!open.occluded && open.window.is_minimized() != Some(true));
                self.pace.rest(*begin, open.frame_time());
                return;
            }
        };
        let stats = picture.show(texture, &open.window);
        let p = &mut self.ctx.performance;
        record(p, *ui_time, encoding.elapsed(), interval.as_secs_f64(), stats);
        if let Some(file) = &mut c.trace {
            trace(file, (*begin - self.start).as_secs_f64(), *p, *cause);
        }
    }

    /// Runs the program for a frame that nobody has to see, because the system does not ask
    /// hidden windows to draw.
    #[cfg(any(feature = "tray", feature = "mcp", target_os = "macos"))]
    pub(in super::super) fn run_unseen(&mut self, c: &mut Common<impl Program>) {
        let Some(window) = self.open.as_ref().map(|o| o.window.clone()) else { return };
        #[cfg(feature = "mcp")]
        self.act();
        let Some(frame) = self.next_frame(c, &window) else { return };
        #[cfg(feature = "mcp")]
        self.follow_visit(c, &frame, false);
        for command in frame.out.commands {
            if let Some(p) = &mut self.picture {
                p.renderer.apply(&command);
            }
            self.command(c, command);
        }
        self.pace.need();
    }

    /// Shows the next frame even if it looks like the last one.
    pub(super) fn expose(&mut self) {
        if let Some(p) = &mut self.picture {
            p.expose = true;
        }
    }
}
