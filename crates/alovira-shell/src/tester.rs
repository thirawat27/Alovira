//! Uses a program as a person would, for its tests.

use std::fmt::Write as _;

use alovira_core::access::{AccessNode, AccessRequest, Role};
use alovira_core::context::{Command, FrameOutput, Repaint, Viewport};
use alovira_core::input::{Event, Key, Modifiers};
use alovira_core::{Context, Rect, Vec2, vec2};
use alovira_widgets::Shortcut;

use crate::Program;

/// Uses a program as a person would, for its tests. It finds widgets by the names that screen readers say, and needs
/// neither a window nor a graphics card. Time is simulated, so nothing has to wait.
///
/// ```
/// use alovira_shell::{Program, Tester};
/// use alovira_core::Ui;
/// use alovira_widgets::Widgets;
///
/// #[derive(Default)]
/// struct Guests {
///     name: String,
///     all: Vec<String>,
/// }
///
/// impl Program for Guests {
///     fn ui(&mut self, ui: &mut Ui) {
///         ui.text_field("Name", &mut self.name);
///         if ui.button("Add").clicked {
///             self.all.push(std::mem::take(&mut self.name));
///         }
///         self.all.iter().for_each(|g| _ = ui.label(g.as_str()));
///     }
/// }
///
/// let mut test = Tester::new(Guests::default());
/// test.write("Name", "Ada");
/// test.click("Add");
/// assert!(test.sees("Ada"));
/// assert_eq!(test.program.all, ["Ada"]);
/// ```
///
/// Nothing with a name that is asked for, or more than one, ends the test with a list of what there is.
/// [`Headless`](crate::Headless) makes pictures of a program, and can go on with `program` after this.
pub struct Tester<P> {
    /// State of the interface.
    pub ctx: Context,
    /// The program, to look at or to change between two steps.
    pub program: P,
    /// What the program asked of its window. Copying and pasting work without one.
    pub commands: Vec<Command>,
    viewport: Viewport,
    time: f64,
    out: FrameOutput,
    clipboard: Option<Event>,
}

impl<P: Program> Tester<P> {
    const FRAME: f64 = 1.0 / 60.0;

    /// Opens the program in a window of 800 x 600 points.
    pub fn new(program: P) -> Self {
        Self::with_size(program, 800.0, 600.0)
    }

    /// Opens the program in a window of this size in points, such as that of a phone.
    pub fn with_size(mut program: P, width: f32, height: f32) -> Self {
        let mut ctx = Context::default();
        ctx.set_accessibility(true);
        program.setup(&mut ctx);
        let viewport = Viewport::new(vec2(width, height), 1.0);
        let commands = Vec::new();
        let out = ctx.run(viewport, 0.0, [], |_| {});
        let mut new = Self { ctx, program, commands, viewport, time: 0.0, out, clipboard: None };
        new.settle();
        new
    }

    /// Changes the size of the window, as the user does.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.viewport = Viewport::new(vec2(width, height), 1.0);
        self.settle();
    }

    // ---- What there is ----

    /// The widget with this name, for its state and its place. What can be used goes before a text that names it.
    /// `None` if there is none, or more than one.
    pub fn find(&self, name: &str) -> Option<&AccessNode> {
        match self.named(name)[..] {
            [one] => Some(one),
            _ => None,
        }
    }

    /// Everything that there is, also what lies out of sight.
    pub fn nodes(&self) -> &[AccessNode] {
        self.out.access.as_deref().unwrap_or_default()
    }

    /// Whether a widget has this name, this text in it, or this hint.
    pub fn sees(&self, text: &str) -> bool {
        let says = |n: &AccessNode| [&n.value, &n.hint].iter().any(|t| t.as_deref() == Some(text));
        self.nodes().iter().any(|n| n.name == text || says(n))
    }

    /// The widget with the keyboard focus.
    pub fn focused(&self) -> Option<&AccessNode> {
        self.nodes().iter().find(|n| Some(n.id) == self.out.focus)
    }

    fn named(&self, name: &str) -> Vec<&AccessNode> {
        let mut all: Vec<_> = self.nodes().iter().filter(|n| n.name == name).collect();
        if all.iter().any(|n| n.focusable) {
            all.retain(|n| n.focusable);
        }
        all
    }

    /// Everything that there is, in words, for a test that goes wrong.
    pub fn describe(&self) -> String {
        let mut text = String::new();
        for n in self.nodes() {
            _ = write!(text, "{:?} {:?}", n.role, n.name);
            if let Some(v) = &n.value {
                _ = write!(text, " = {v:?}");
            }
            if n.disabled {
                text.push_str(" (disabled)");
            }
            text.push('\n');
        }
        text
    }

    /// The widget that is meant, or the end of the test.
    #[track_caller]
    fn get(&self, name: &str) -> &AccessNode {
        let all = self.named(name);
        let wrong = match all[..] {
            [one] if one.disabled => "it cannot be used now",
            [one] => return one,
            [] => "nothing has this name",
            _ => "more than one has this name",
        };
        panic!("{name:?}: {wrong}. There is:\n{}", self.describe());
    }

    /// Where to press a widget, which comes into sight if it lies further down a page.
    #[track_caller]
    fn reach(&mut self, name: &str) -> Vec2 {
        let n = self.get(name);
        let (id, layer, can_focus) = (n.id, n.layer, n.focusable);
        self.frame([Event::PointerMoved(n.rect.center())]);
        if can_focus && self.ctx.hit().is_none_or(|h| h.0 != id) {
            self.ctx.access_request(id, AccessRequest::Focus);
            self.settle();
        }
        let at = self.get(name).rect.center();
        let window = Rect::from_min_size(Vec2::ZERO, self.viewport.size / self.ctx.zoom());
        assert!(window.contains(at), "{name:?} lies outside of the window, at {at:?}");
        self.frame([Event::PointerMoved(at)]);
        let covered = self.ctx.hit().is_some_and(|h| h.1 != layer);
        assert!(!covered, "{name:?} is covered. There is:\n{}", self.describe());
        at
    }

    // ---- What a person does ----

    /// Clicks on the widget with this name.
    #[track_caller]
    pub fn click(&mut self, name: &str) {
        let at = self.reach(name);
        self.click_at(at);
    }

    /// Clicks at a place in points.
    pub fn click_at(&mut self, at: Vec2) {
        self.frame([Event::PointerMoved(at)]);
        self.frame([Event::PointerDown]);
        self.frame([Event::PointerUp]);
        self.settle();
    }

    /// Clicks on the widget with the secondary button.
    #[track_caller]
    pub fn secondary_click(&mut self, name: &str) {
        let at = self.reach(name);
        self.frame([Event::PointerMoved(at)]);
        self.frame([Event::SecondaryClick]);
        self.settle();
    }

    /// Rests with the pointer on the widget until a hint would appear.
    #[track_caller]
    pub fn hover(&mut self, name: &str) {
        let at = self.reach(name);
        self.frame([Event::PointerMoved(at)]);
        self.wait(1.5);
    }

    /// Drags one widget to the place of another.
    #[track_caller]
    pub fn drag(&mut self, from: &str, to: &str) {
        let (from, to) = (self.reach(from), self.get(to).rect.center());
        self.frame([Event::PointerMoved(from)]);
        self.frame([Event::PointerDown]);
        for i in 1..=12 {
            self.frame([Event::PointerMoved(from.lerp(to, i as f32 / 12.0))]);
        }
        // What makes room for it needs a moment.
        self.wait(0.3);
        self.frame([Event::PointerUp]);
        self.settle();
    }

    /// Writes into the field with this name, in the place of what was there.
    #[track_caller]
    pub fn write(&mut self, name: &str, text: &str) {
        let lines = self.get(name).role == Role::MultilineTextInput;
        self.click(name);
        self.press(Shortcut::command(Key::Char('a')));
        if text.is_empty() {
            return self.key(Key::Backspace);
        }
        if lines {
            for (i, line) in text.split('\n').enumerate() {
                if i > 0 {
                    self.frame([Event::Key(Key::Enter)]);
                }
                self.frame([Event::Text(line.into())]);
            }
        } else {
            self.frame([Event::Text(text.into())]);
        }
        self.settle();
    }

    /// Presses a key.
    pub fn key(&mut self, key: Key) {
        self.press(Shortcut::new(Modifiers::default(), key));
    }

    /// Presses keys together.
    pub fn press(&mut self, keys: Shortcut) {
        self.frame([Event::Modifiers(keys.modifiers)]);
        if keys == Shortcut::command(Key::Char('v')) {
            // The window does this in the place of the key.
            self.paste();
        } else {
            self.frame([Event::Key(keys.key)]);
        }
        self.frame([Event::KeyUp(keys.key), Event::Modifiers(Modifiers::default())]);
        self.settle();
    }

    /// Scrolls over the widget with this name, by points to the right and down.
    #[track_caller]
    pub fn scroll(&mut self, over: &str, by: Vec2) {
        let at = self.get(over).rect.center();
        self.frame([Event::PointerMoved(at)]);
        self.frame([Event::Scroll(by * -1.0)]);
        self.settle();
    }

    // ---- Time ----

    /// Runs one frame with these events.
    pub fn frame(&mut self, events: impl IntoIterator<Item = Event>) {
        self.time += Self::FRAME;
        let (program, viewport) = (&mut self.program, self.viewport.zoomed(self.ctx.zoom()));
        self.out = self.ctx.run(viewport, self.time, events, |ctx| {
            alovira_widgets::run(ctx, |ui| program.ui(ui));
        });
        let mut pasted = false;
        for command in std::mem::take(&mut self.out.commands) {
            match command {
                Command::Copy(text) => {
                    self.clipboard = (!text.is_empty()).then_some(Event::Paste(text));
                }
                #[cfg(feature = "clipboard-images")]
                Command::CopyImage(image) => self.clipboard = Some(Event::PasteImage(image)),
                Command::Paste => pasted = true,
                other => self.commands.push(other),
            }
        }
        if pasted {
            self.paste();
        }
    }

    fn paste(&mut self) {
        if let Some(copied) = self.clipboard.clone() {
            self.frame([copied]);
        }
    }

    /// Lets this many seconds pass.
    pub fn wait(&mut self, seconds: f64) {
        let end = self.time + seconds;
        while self.time < end {
            self.frame([]);
        }
    }

    /// Runs until nothing moves any more, which every step does at its end. What never rests, such as a spinner, goes
    /// on after some seconds. Returns whether everything came to rest.
    pub fn settle(&mut self) -> bool {
        let (end, mut calm) = (self.time + 5.0, 0);
        while calm < 3 {
            if self.time >= end {
                return false;
            }
            self.frame([]);
            calm = if self.out.repaint == Repaint::Now { 0 } else { calm + 1 };
        }
        true
    }

    /// Waits until this is there, for what comes from another thread, such as a [`Task`](alovira_core::Task). Unlike
    /// everything else this takes real time. The test ends if it does not come within ten seconds.
    #[track_caller]
    pub fn wait_for(&mut self, text: &str) {
        let start = crate::time::Instant::now();
        while !self.sees(text) {
            let waited = start.elapsed().as_secs();
            assert!(waited < 10, "{text:?} did not come. There is:\n{}", self.describe());
            #[cfg(not(target_family = "wasm"))]
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frame([]);
        }
        self.settle();
    }
}
