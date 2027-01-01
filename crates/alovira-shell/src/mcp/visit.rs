//! What an agent wants of a window, carried out over some frames.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::sync::mpsc::SyncSender;

use alovira_core::access::{AccessNode, Role};
use alovira_core::context::{FrameOutput, Order, Repaint, Viewport};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Id, Vec2, vec2};

use super::json::quote;
use crate::Picture;
use crate::time::Instant;

/// Something in a window.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Target {
    Name(String),
    Id(Id),
    /// A place in points.
    At(Vec2),
}

/// What an agent wants.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Wish {
    Look,
    /// A picture with this many pixels for each point.
    Shoot(f32),
    Click {
        on: Target,
        twice: bool,
        secondary: bool,
    },
    Hover(Target),
    Drag {
        from: Target,
        to: Target,
    },
    /// Goes to the right and down.
    Scroll {
        over: Option<Target>,
        by: Vec2,
    },
    Write {
        into: Option<Target>,
        text: String,
    },
    Press {
        held: Modifiers,
        key: Key,
        times: u32,
    },
}

/// What comes back. An error is told to the agent as it is.
pub(crate) type Answer = Result<Sight, String>;

/// What an agent sees.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Sight {
    Text(String),
    Picture(Picture),
}

/// A wish on its way to a window.
#[derive(Debug)]
pub(crate) struct Ask {
    /// Name of the window. The main one has none.
    pub window: String,
    pub wish: Wish,
    pub answer: SyncSender<Answer>,
    /// When the agent stops to wait for the answer.
    pub until: Instant,
}

/// How far a wish is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// The window comes to rest, so that nothing is hit that still moves.
    Arriving,
    Acting,
    /// What was done has its effect.
    Resting,
}

/// A wish that a window works on.
#[derive(Debug)]
pub(crate) struct Visit {
    ask: Ask,
    stage: Stage,
    /// What happens in each of the next frames.
    steps: VecDeque<Vec<Event>>,
    /// When the stage began.
    since: Option<f64>,
    /// How many frames in a row nothing moved.
    calm: u32,
}

/// What to do once a wish is fulfilled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Finish {
    Describe,
    /// Draw it with this many pixels for each point.
    Shoot(f32),
}

impl Visit {
    /// What never rests is looked at as it is after some seconds.
    const LONGEST: f64 = 3.0;

    pub fn new(ask: Ask) -> Self {
        Self { ask, stage: Stage::Arriving, steps: VecDeque::new(), since: None, calm: 0 }
    }

    /// Whether the agent gave up before anything was done. It may have asked again, so doing it now
    /// would do it twice.
    pub fn is_too_late(&self, now: Instant) -> bool {
        self.stage == Stage::Arriving && now >= self.ask.until
    }

    /// What happens in the next frame.
    pub fn next(&mut self) -> Vec<Event> {
        self.steps.pop_front().unwrap_or_default()
    }

    /// Looks at a frame that was drawn at this time in seconds. Returns how the visit ends, when it
    /// does.
    pub fn follow(
        &mut self,
        out: &FrameOutput,
        viewport: Viewport,
        now: f64,
    ) -> Option<Result<Finish, String>> {
        if self.stage == Stage::Acting {
            if self.steps.is_empty() {
                (self.stage, self.since, self.calm) = (Stage::Resting, Some(now), 0);
            }
            return None;
        }
        self.calm = if out.repaint == Repaint::Now { 0 } else { self.calm + 1 };
        let passed = now - *self.since.get_or_insert(now);
        // A tip waits until the pointer rests.
        let tip = self.stage == Stage::Resting && matches!(self.ask.wish, Wish::Hover(_));
        let least = if tip { 1.2 } else { 0.0 };
        let still = self.calm >= 3 && passed >= least;
        let nodes = out.access.as_deref().filter(|_| still || passed >= Self::LONGEST)?;
        match self.ask.wish {
            Wish::Look => return Some(Ok(Finish::Describe)),
            Wish::Shoot(scale) => return Some(Ok(Finish::Shoot(scale))),
            _ if self.stage == Stage::Resting => return Some(Ok(Finish::Describe)),
            _ => {}
        }
        match steps(&self.ask.wish, nodes, viewport.size) {
            Ok(steps) => (self.stage, self.steps) = (Stage::Acting, steps),
            Err(e) => return Some(Err(e)),
        }
        None
    }

    /// Tells the agent how it went.
    pub fn answer(self, answer: Answer) {
        // Nobody listens when the agent waited too long.
        _ = self.ask.answer.send(answer);
    }
}

/// The events of each frame that fulfil a wish.
fn steps(wish: &Wish, nodes: &[AccessNode], size: Vec2) -> Result<VecDeque<Vec<Event>>, String> {
    let find = |t: &Target| find(t, nodes, size);
    let move_to = |p| vec![Event::PointerMoved(p)];
    let press = || [vec![Event::PointerDown], vec![Event::PointerUp]];
    let mut all = VecDeque::new();
    match wish {
        Wish::Look | Wish::Shoot(_) => {}
        Wish::Click { on, twice, secondary } => {
            all.push_back(move_to(find(on)?));
            for _ in 0..=u32::from(*twice) {
                if *secondary {
                    all.push_back(vec![Event::SecondaryClick]);
                } else {
                    all.extend(press());
                }
            }
        }
        Wish::Hover(on) => all.push_back(move_to(find(on)?)),
        Wish::Drag { from, to } => {
            let (from, to) = (find(from)?, find(to)?);
            all.extend([move_to(from), vec![Event::PointerDown]]);
            let part = |i: i32| from + (to - from) * (i as f32 / 12.0);
            all.extend((1..=12).map(part).map(move_to));
            // What makes room for it needs a moment.
            all.extend(std::iter::repeat_n(move_to(to), 12));
            all.push_back(vec![Event::PointerUp]);
        }
        Wish::Scroll { over, by } => {
            let place = over.as_ref().map_or(Ok(size * 0.5), find)?;
            all.extend([move_to(place), vec![Event::Scroll(*by * -1.0)]]);
        }
        Wish::Write { into, text } => {
            if let Some(field) = into {
                all.push_back(move_to(find(field)?));
                all.extend(press());
            }
            for (i, line) in text.split('\n').enumerate() {
                if i > 0 {
                    all.push_back(vec![Event::Key(Key::Enter)]);
                }
                let line = line.trim_end_matches('\r');
                if !line.is_empty() {
                    all.push_back(vec![Event::Text(line.into())]);
                }
            }
        }
        Wish::Press { held, key, times } => {
            let types = !(held.ctrl || held.alt || held.command);
            let text = match key {
                Key::Char(c) if held.shift => Some(c.to_uppercase().collect()),
                Key::Char(c) => Some(c.to_string()),
                Key::Space => Some(" ".into()),
                _ => None,
            };
            let text = text.filter(|_| types).map(Event::Text);
            all.push_back(vec![Event::Modifiers(*held)]);
            let one = || std::iter::once(Event::Key(*key)).chain(text.clone()).collect();
            all.extend((0..*times).map(|_| one()));
            all.push_back(vec![Event::Modifiers(Modifiers::default())]);
        }
    }
    Ok(all)
}

/// The middle of something in a window of this size, if it can be clicked there.
fn find(target: &Target, nodes: &[AccessNode], size: Vec2) -> Result<Vec2, String> {
    let inside = |p: Vec2| p.x >= 0.0 && p.y >= 0.0 && p.x < size.x && p.y < size.y;
    let window = || format!("the window, which is {} x {} points", size.x.round(), size.y.round());
    let node = match target {
        Target::At(p) if inside(*p) => return Ok(*p),
        Target::At(p) => return Err(format!("{}, {} is outside of {}.", p.x, p.y, window())),
        Target::Id(id) => {
            let node = nodes.iter().find(|n| n.id == *id);
            node.ok_or("Nothing has this id any more. Call look to see what there is.")?
        }
        Target::Name(name) => named(name, nodes)?,
    };
    if node.disabled {
        return Err(format!("It cannot be used now: {}", line(node, None)));
    }
    if !inside(node.rect.center()) {
        let what = line(node, None);
        return Err(format!("It is outside of {}. Scroll it into sight first: {what}", window()));
    }
    Ok(node.rect.center())
}

/// The only thing with this name. What can be used goes before a text that names it.
fn named<'a>(name: &str, nodes: &'a [AccessNode]) -> Result<&'a AccessNode, String> {
    let name = name.trim();
    let same = |n: &&AccessNode| n.name.trim() == name;
    let like = |n: &&AccessNode| n.name.trim().to_lowercase() == name.to_lowercase();
    let mut found: Vec<_> = nodes.iter().filter(same).collect();
    if found.is_empty() {
        found = nodes.iter().filter(like).collect();
    }
    if found.iter().any(|n| n.focusable) {
        found.retain(|n| n.focusable);
    }
    match found[..] {
        [one] => Ok(one),
        [] => Err(format!("Nothing is named {}. Call look to see what there is.", quote(name))),
        _ => {
            let mut all = format!("{} are named {}. Use the id:", found.len(), quote(name));
            found.iter().for_each(|n| _ = write!(all, "\n{}", line(n, None)));
            Err(all)
        }
    }
}

/// One line about something in the window.
fn line(n: &AccessNode, focus: Option<Id>) -> String {
    let mut out = format!("- {:?} {}", n.role, quote(&n.name));
    if let Some(v) = &n.value {
        _ = write!(out, " = {}", quote(v));
    }
    if let Some(v) = n.number {
        _ = write!(out, " = {} of {} to {}", v.now, v.min, v.max);
    }
    let states = [
        (focus == Some(n.id), "focused"),
        (n.disabled, "disabled"),
        (n.toggled == Some(true), "on"),
        (n.toggled == Some(false), "off"),
        (n.selected == Some(true), "selected"),
        (n.expanded == Some(true), "open"),
        (n.expanded == Some(false), "closed"),
    ];
    let states: Vec<_> = states.into_iter().filter(|s| s.0).map(|s| s.1).collect();
    if !states.is_empty() {
        _ = write!(out, " ({})", states.join(", "));
    }
    let (c, s) = (n.rect.center(), n.rect.size());
    let [x, y, w, h] = [c.x, c.y, s.x, s.y].map(|v| v.round());
    _ = write!(out, " at {x}, {y}, {w} x {h}, id {:x}", n.id.value());
    out
}

/// Everything in a window, in words.
pub(crate) fn describe(
    title: &str,
    dark: bool,
    others: &[String],
    out: &FrameOutput,
    size: Vec2,
) -> String {
    let look = if dark { "dark" } else { "light" };
    let (title, w, h) = (quote(title), size.x.round(), size.y.round());
    let mut all = format!("Window {title}, {w} x {h} points, {look}\n");
    if !others.is_empty() {
        let main = |n: &String| if n.is_empty() { " (the main one)" } else { "" };
        let names: Vec<_> = others.iter().map(|n| quote(n) + main(n)).collect();
        _ = writeln!(all, "Other windows: {}", names.join(", "));
    }
    let nodes = out.access.as_deref().unwrap_or_default();
    let mut layers: Vec<Order> = nodes.iter().map(|n| n.layer.0).collect();
    layers.sort_unstable();
    layers.dedup();
    // What lies on top comes first, because it is in the way of the rest.
    for layer in layers.iter().rev() {
        if layers.len() > 1 {
            _ = writeln!(all, "\n{layer:?}:");
        }
        // The row of a cell tells its text already.
        let there = |n: &&AccessNode| n.layer.0 == *layer && n.role != Role::Cell;
        nodes.iter().filter(there).for_each(|n| _ = writeln!(all, "{}", line(n, out.focus)));
    }
    if nodes.is_empty() {
        all.push_str("Nothing in it tells what it is. A screenshot shows more.\n");
    }
    all
}

/// The number of a key such as `f5`.
fn function(name: &str) -> Option<u8> {
    name.strip_prefix('f')?.parse().ok().filter(|n| (1..=35).contains(n))
}

/// Reads a key such as `Ctrl+Shift+Z`.
pub(crate) fn key(text: &str) -> Option<(Modifiers, Key)> {
    let mut held = Modifiers::default();
    // The key may be a plus itself.
    let (before, last) = match text.strip_suffix("++") {
        Some(before) => (Some(before), "+"),
        None => text.rsplit_once('+').map_or((None, text), |(b, l)| match (b, l) {
            ("", "") => (None, "+"),
            _ => (Some(b), l),
        }),
    };
    for name in before.into_iter().flat_map(|b| b.split('+')) {
        match name.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => {
                held.ctrl = true;
                held.command |= !cfg!(target_os = "macos");
            }
            "cmd" | "command" | "meta" | "super" => {
                held.command = true;
                held.ctrl |= !cfg!(target_os = "macos");
            }
            "shift" => held.shift = true,
            "alt" | "option" => held.alt = true,
            _ => return None,
        }
    }
    let last = if last == " " { last } else { last.trim() };
    let key = match last.to_ascii_lowercase().as_str() {
        "enter" | "return" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" | " " => Key::Space,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "left" | "arrowleft" => Key::Left,
        "right" | "arrowright" => Key::Right,
        "up" | "arrowup" => Key::Up,
        "down" | "arrowdown" => Key::Down,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "insert" => Key::Insert,
        "menu" => Key::Menu,
        name if function(name).is_some() => Key::F(function(name)?),
        _ => {
            let mut signs = last.chars();
            let sign = signs.next().filter(|c| !c.is_control() && signs.next().is_none())?;
            Key::Char(sign.to_ascii_lowercase())
        }
    };
    Some((held, key))
}

/// A place from two numbers.
pub(crate) fn place(x: f32, y: f32) -> Target {
    Target::At(vec2(x, y))
}

#[cfg(test)]
mod tests {
    use alovira_core::context::Context;
    use alovira_core::{TextEngine, rect};

    use super::*;

    #[test]
    fn keys_are_read_as_people_write_them() {
        let ctrl =
            Modifiers { ctrl: true, command: !cfg!(target_os = "macos"), ..Modifiers::default() };
        assert_eq!(key("Enter"), Some((Modifiers::default(), Key::Enter)));
        assert_eq!(key("ctrl+S"), Some((ctrl, Key::Char('s'))));
        assert_eq!(
            key("Ctrl + Shift + PageUp"),
            Some((Modifiers { shift: true, ..ctrl }, Key::PageUp))
        );
        assert_eq!(key("Ctrl++"), Some((ctrl, Key::Char('+'))));
        assert_eq!(key("+"), Some((Modifiers::default(), Key::Char('+'))));
        assert_eq!(key(" "), Some((Modifiers::default(), Key::Space)));
        assert_eq!(key("ผ"), Some((Modifiers::default(), Key::Char('ผ'))));
        for bad in ["", "Ctrl+", "Hyper+a", "F13x", "ab", "\n"] {
            assert_eq!(key(bad), None, "{bad:?}");
        }
    }

    fn node(id: u64, role: Role, name: &str, x: f32) -> AccessNode {
        let mut n = AccessNode::new(Id::from_value(id), role, rect(x, 0.0, 20.0, 20.0), name);
        n.focusable = role != Role::Label;
        n
    }

    #[test]
    fn a_name_finds_what_can_be_used() {
        let nodes = [
            node(1, Role::Label, "Name", 0.0),
            node(2, Role::TextInput, "Name", 40.0),
            node(3, Role::Button, "Delete", 60.0),
            node(4, Role::Button, "Delete", 80.0),
            node(5, Role::Button, "Far", 900.0),
            node(6, Role::Button, "Off", 0.0).disabled(true),
        ];
        let find = |t| find(&t, &nodes, vec2(200.0, 100.0));
        let name = |n: &str| Target::Name(n.into());
        assert_eq!(find(name("Name")), Ok(vec2(50.0, 10.0)));
        assert_eq!(find(name("name ")), Ok(vec2(50.0, 10.0)));
        assert_eq!(find(Target::Id(Id::from_value(4))), Ok(vec2(90.0, 10.0)));
        assert_eq!(find(place(199.0, 5.0)), Ok(vec2(199.0, 5.0)));
        let two = find(name("Delete")).expect_err("there are two");
        assert!(two.contains("id 3") && two.contains("id 4"), "{two}");
        for wrong in [
            name("Gone"),
            name("Far"),
            name("Off"),
            Target::Id(Id::from_value(9)),
            place(200.0, 5.0),
        ] {
            assert!(find(wrong.clone()).is_err(), "{wrong:?}");
        }
        assert!(find(place(f32::NAN, 5.0)).is_err());
    }

    fn ask(wish: Wish, until: Instant) -> Ask {
        let (answer, _) = std::sync::mpsc::sync_channel(1);
        Ask { window: String::new(), wish, answer, until }
    }

    #[test]
    fn what_an_agent_gave_up_is_not_done_later() {
        let now = Instant::now();
        let mut visit = Visit::new(ask(Wish::Look, now));
        assert!(visit.is_too_late(now));
        visit.stage = Stage::Acting;
        assert!(!visit.is_too_late(now), "what was begun comes to its end");
        let later = now + std::time::Duration::from_secs(1);
        assert!(!Visit::new(ask(Wish::Look, later)).is_too_late(now));
    }

    /// Runs a visit to a window with one button for this long. Returns what happened to the window,
    /// and when it was over.
    fn visit(wish: Wish, moves: impl Fn(f64) -> bool) -> (Vec<Event>, f64, Result<Finish, String>) {
        let mut visit = Visit::new(ask(wish, Instant::now()));
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        ctx.set_accessibility(true);
        let view = Viewport::new(vec2(200.0, 100.0), 1.0);
        let mut done = Vec::new();
        for i in 0..1000 {
            let now = f64::from(i) / 60.0;
            let events = visit.next();
            done.extend(events.iter().cloned());
            let mut out = ctx.run(view, now, events, |ctx| {
                ctx.describe(|| node(1, Role::Button, "Save", 40.0));
            });
            out.repaint = if moves(now) { Repaint::Now } else { Repaint::Wait };
            if let Some(finish) = visit.follow(&out, view, now) {
                return (done, now, finish);
            }
        }
        panic!("it never ends")
    }

    #[test]
    fn a_visit_waits_until_nothing_moves() {
        let save = || Target::Name("Save".into());
        let click = Wish::Click { on: save(), twice: false, secondary: false };
        let clicked = [Event::PointerMoved(vec2(50.0, 10.0)), Event::PointerDown, Event::PointerUp];
        let (events, end, finish) = visit(click.clone(), |_| false);
        assert_eq!((&events[..], finish), (&clicked[..], Ok(Finish::Describe)));
        assert!(end < 0.3, "nothing moved: {end}");
        let (_, end, _) = visit(click.clone(), |now| now < 1.0);
        assert!(end > 1.0, "it still came in: {end}");
        let (events, end, finish) = visit(click, |_| true);
        assert_eq!((&events[..], finish), (&clicked[..], Ok(Finish::Describe)));
        assert!(end < 7.0, "what never rests is used as well: {end}");
        let (_, end, _) = visit(Wish::Hover(save()), |_| false);
        assert!(end > 1.0, "a tip takes its time: {end}");
        let (events, _, finish) = visit(Wish::Hover(Target::Name("Gone".into())), |_| false);
        assert!(events.is_empty() && finish.is_err());
        assert_eq!(visit(Wish::Shoot(2.0), |_| false).2, Ok(Finish::Shoot(2.0)));
    }

    #[test]
    fn text_is_typed_line_by_line_and_keys_type_too() {
        let all = |w: Wish| -> Vec<Event> {
            let steps = steps(&w, &[], vec2(10.0, 10.0));
            steps.expect("it needs no place").into_iter().flatten().collect()
        };
        let text = |t: &str| Event::Text(t.into());
        let enter = || Event::Key(Key::Enter);
        let write = Wish::Write { into: None, text: "a\r\n\nb".into() };
        assert_eq!(all(write), [text("a"), enter(), enter(), text("b")]);
        let press = |written: &str| {
            let (held, key) = key(written).expect("it is a key");
            let mut all = all(Wish::Press { held, key, times: 1 });
            assert_eq!(all.remove(0), Event::Modifiers(held));
            assert_eq!(all.pop(), Some(Event::Modifiers(Modifiers::default())));
            all
        };
        assert_eq!(press("Shift+a"), [Event::Key(Key::Char('a')), text("A")]);
        assert_eq!(press("Space"), [Event::Key(Key::Space), text(" ")]);
        assert_eq!(press("Ctrl+a"), [Event::Key(Key::Char('a'))]);
        assert_eq!(press("Alt+Left"), [Event::Key(Key::Left)]);
    }

    #[test]
    fn what_lies_on_top_is_told_first() {
        let mut dialog = node(2, Role::Button, "Yes", 20.0).toggled(true);
        dialog.layer.0 = Order::Dialog;
        let mut ctx = Context::new(TextEngine::from_fonts([]));
        ctx.set_accessibility(true);
        let view = Viewport::new(vec2(200.0, 100.0), 1.0);
        let mut out = ctx.run(view, 0.0, [], |_| {});
        out.access = Some(vec![node(1, Role::Button, "Save", 0.0), dialog]);
        let told = describe("A", true, &[String::new(), "b".into()], &out, view.size);
        assert_eq!(
            told,
            "Window \"A\", 200 x 100 points, dark\nOther windows: \"\" (the main one), \"b\"\n\
             \nDialog:\n- Button \"Yes\" (on) at 30, 10, 20 x 20, id 2\n\
             \nContent:\n- Button \"Save\" at 10, 10, 20 x 20, id 1\n"
        );
    }
}
