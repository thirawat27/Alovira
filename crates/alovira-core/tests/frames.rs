//! What a program sees from frame to frame: presses, keys, places, motion and rest.

use alovira_core::access::AccessRequest;
use alovira_core::context::{Repaint, Viewport};
use alovira_core::input::{Event, Key};
use alovira_core::paint::{Mask, Outline};
use alovira_core::{
    Align, Color, Context, Easing, Id, Length, Motion, Rect, Sense, Spring, TextEngine, Track, Ui,
    Vec2, rect, vec2,
};

/// A window of 400 by 300 points without letters, 60 times in a second.
struct Window {
    ctx: Context,
    frames: u32,
}

impl Window {
    fn new() -> Self {
        Self { ctx: Context::new(TextEngine::from_fonts([])), frames: 0 }
    }

    fn show(&mut self, events: &[Event], mut page: impl FnMut(&mut Ui)) -> Repaint {
        self.frames += 1;
        let view = Viewport::new(vec2(400.0, 300.0), 1.0);
        let (time, events) = (f64::from(self.frames) / 60.0, events.iter().cloned());
        self.ctx.run(view, time, events, |ctx| Ui::root(ctx, &mut page)).repaint
    }

    /// Shows a page in so many frames in which nobody does anything.
    fn idle(&mut self, frames: usize, mut page: impl FnMut(&mut Ui)) -> Repaint {
        (0..frames).map(|_| self.show(&[], &mut page)).last().expect("a frame")
    }
}

const fn at(x: f32) -> Event {
    Event::PointerMoved(vec2(x, 20.0))
}

/// Moves that come together with a press or a release count from there or up to there, however few
/// frames a slow computer shows.
#[test]
fn a_drag_goes_from_the_press_to_the_release() {
    use Event::{PointerDown as Down, PointerUp as Up};
    let cases: [(&[&[Event]], f32); 4] = [
        (&[&[at(10.0)], &[at(90.0), Down], &[Up]], 0.0),
        (&[&[at(10.0)], &[Down], &[at(75.0), Up], &[]], 65.0),
        (&[&[at(10.0)], &[at(30.0), Down], &[at(50.0)], &[at(45.0), Up], &[at(90.0)]], 15.0),
        (&[&[at(10.0)], &[Down], &[at(20.0)], &[at(5.0)], &[Up]], -5.0),
    ];
    for (frames, way) in cases {
        let (mut w, mut dragged) = (Window::new(), Vec2::ZERO);
        w.show(&[], |ui| _ = ui.allocate_response(Id::new("a"), vec2(200.0, 200.0), Sense::Drag));
        for events in frames {
            w.show(events, |ui| {
                let r = ui.allocate_response(Id::new("a"), vec2(200.0, 200.0), Sense::Drag);
                dragged += r.delta;
            });
        }
        assert_eq!(dragged, vec2(way, 0.0), "{frames:?}");
    }
}

#[test]
fn each_press_of_tab_goes_on_by_one() {
    let mut focused = Vec::new();
    let mut w = Window::new();
    let (one, three): (&[Event], &[Event]) =
        (&[Event::Key(Key::Tab)], &[const { Event::Key(Key::Tab) }; 3]);
    for events in [&[][..], one, &[], three, &[]] {
        focused.clear();
        w.show(events, |ui| {
            for i in 0..5 {
                let r = ui.allocate_response(Id::new(i), vec2(10.0, 10.0), Sense::Click);
                ui.focusable(&r);
                focused.extend(r.focused.then_some(i));
            }
        });
    }
    assert_eq!(focused, [3], "one press, and then three in the same frame");
}

/// The row only knows how high it is after its content, and moves that to its middle.
#[test]
fn what_moves_to_the_middle_of_a_row_takes_its_content_along() {
    let mut w = Window::new();
    let mut places: Vec<(&str, Rect, Rect)> = Vec::new();
    for _ in 0..3 {
        w.show(&[], |ui| {
            places.clear();
            let mut inner = Rect::ZERO;
            let put = |ui: &mut Ui| ui.allocate(vec2(24.0, 16.0));
            ui.row(|ui| {
                ui.allocate(vec2(12.0, 90.0));
                let around = ui.columns(&[Length::Fixed(50.0)], |ui, _| inner = put(ui));
                places.push(("columns", inner, around));
                let around = ui.grid(2, 4.0, |ui, _| inner = put(ui));
                places.push(("grid", inner, around));
                let p = ui.padded(6.0, put);
                places.push(("padded", p.inner, p.rect));
            });
            for align in [Align::Center, Align::End] {
                ui.align = align;
                let around = ui.columns(&[Length::Fixed(50.0)], |ui, _| inner = put(ui));
                places.push(("columns that stand elsewhere", inner, around));
            }
        });
    }
    for (name, inner, around) in places {
        assert!(around.contains_rect(inner), "{name}: {inner:?} left {around:?}");
        assert!(!inner.is_empty(), "{name}");
    }
}

/// Something may ask how large it would be without being seen. That leaves no traces.
#[test]
fn what_is_hidden_changes_nothing() {
    // A picture does not fly to a page that is only measured.
    let (mut w, mut shown) = (Window::new(), Rect::ZERO);
    let (small, large) = (rect(5.0, 5.0, 40.0, 40.0), rect(100.0, 80.0, 200.0, 200.0));
    let mut page = |ui: &mut Ui| {
        ui.hidden(|ui| _ = ui.ctx.morph("photo", "large", large));
        shown = ui.ctx.morph("photo", "small", small);
        ui.hidden(|ui| _ = ui.ctx.morph("photo", "large", large));
    };
    let end = w.idle(40, &mut page);
    assert_eq!((shown, end), (small, Repaint::Wait));

    // An animation begins when somebody can see it.
    let track = Track::new(2.0).to(4.0, 0.3, Easing::LINEAR);
    let mut w = Window::new();
    w.idle(40, |ui| ui.hidden(|ui| _ = ui.ctx.play(Id::new("t"), &track)));
    let mut value = 0.0;
    w.show(&[], |ui| value = ui.ctx.play(Id::new("t"), &track));
    assert_eq!(value, 2.0);

    // Something that is dropped goes to the place that people see.
    let (mut w, mut caught) = (Window::new(), Vec::new());
    let frames: [&[Event]; 3] = [&[at(9.0), Event::PointerDown], &[at(12.0)], &[Event::PointerUp]];
    for (n, events) in frames.into_iter().enumerate() {
        w.show(events, |ui| {
            if n == 1 {
                ui.ctx.start_drag(Id::new("card"), "ace");
            }
            let area = ui.area();
            caught.extend(ui.hidden(|ui| ui.ctx.take_drop::<&str>(area)).map(|c| (c, "hidden")));
            caught.extend(ui.ctx.take_drop::<&str>(area).map(|c| (c, "shown")));
        });
    }
    assert_eq!(caught, [("ace", "shown")]);
}

#[test]
fn numbers_that_are_none_come_to_rest() {
    let mut w = Window::new();
    w.ctx.swing_light(f32::NAN);
    w.ctx.swing_light(f32::INFINITY);
    assert_eq!(w.idle(600, |_| {}), Repaint::Wait);

    let odd = [0.0, -1.0, 1e-30, 80.0, 1e5, f32::MAX, f32::INFINITY, f32::NAN];
    for damping in odd {
        for seconds in [0.25, f32::NAN, f32::INFINITY] {
            let (mut spring, motion) = (Spring::new(3.0), Motion::new(seconds, damping));
            for _ in 0..2000 {
                spring.step(5.0, motion, 1.0 / 60.0);
                assert!(spring.value.is_finite(), "{motion:?}: {spring:?}");
            }
        }
    }
    // A very slow one still arrives.
    for damping in [80.0, 1e5, f32::INFINITY, f32::NAN] {
        let mut spring = Spring::new(3.0);
        let mut frames = 0..200_000;
        while spring.step(5.0, Motion::new(0.25, damping), 1.0 / 60.0) {
            assert!(frames.next().is_some(), "{damping} never rests: {spring:?}");
        }
        assert_eq!(spring, Spring::new(5.0), "{damping}");
    }
}

/// A part of a region is limited like the region, and leaves its limits as they were.
#[test]
fn parts_of_a_region_share_its_limits() {
    let mut ctx = Context::new(TextEngine::from_fonts([]));
    let room = rect(10.0, 10.0, 200.0, 200.0);
    let hole = |r| Mask::inside(Outline::new(r, 8.0));
    let square = |ui: &mut Ui| {
        let r = Rect::from_min_size(ui.area().min, vec2(20.0, 20.0));
        ui.painter().fill(r, 0.0, Color::RED);
    };
    let page = |ui: &mut Ui| {
        ui.clipped(room, |ui| {
            ui.masked(hole(room), |ui| {
                square(ui);
                ui.at(Id::new("part"), room, |ui| {
                    square(ui);
                    ui.masked(hole(rect(20.0, 20.0, 50.0, 50.0)), square);
                    square(ui);
                });
                square(ui);
            });
        });
        square(ui);
    };
    let view = Viewport::new(vec2(400.0, 300.0), 1.0);
    let out = ctx.run(view, 0.0, [], |ctx| Ui::root(ctx, page));
    let (draws, masks) = (&out.draws.draws, &out.draws.masks);
    let of = |i: usize| &masks[draws[i].masks.0 as usize..draws[i].masks.1 as usize];
    assert_eq!([0, 1, 2, 3, 4, 5].map(|i| of(i).len()), [1, 1, 2, 1, 1, 0]);
    assert!(draws[..5].iter().all(|d| d.clip == room) && draws[5].clip == Rect::EVERYTHING);
    assert_eq!(draws[0].masks, draws[1].masks, "neighbors have them in common");
}

/// A screen reader may ask for a widget that is gone by then.
#[test]
fn a_widget_that_was_not_there_is_not_scrolled_to_later() {
    let mut w = Window::new();
    let page = |there: bool| {
        move |ui: &mut Ui| {
            if there {
                let r = ui.allocate_response(Id::new("a"), vec2(50.0, 20.0), Sense::Click);
                ui.focusable(&r);
            }
        }
    };
    w.idle(2, page(false));
    w.ctx.access_request(Id::new("a"), AccessRequest::Focus);
    w.idle(3, page(false));
    assert_eq!(w.ctx.focus(), None);
    w.show(&[], page(true));
    assert_eq!((w.ctx.focus(), w.ctx.scroll_target()), (None, None));
    w.ctx.access_request(Id::new("a"), AccessRequest::Focus);
    w.show(&[], page(true));
    assert_eq!(w.ctx.focus(), Some(Id::new("a")));
    assert!(w.ctx.scroll_target().is_some());
}
