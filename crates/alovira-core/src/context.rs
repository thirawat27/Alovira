//! Everything that lives longer than one frame: state of widgets, focus, layers and input.

#[cfg(feature = "dialogs")]
mod files;
mod touch;
mod windows;

use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::access::{AccessNode, AccessRequest};
use crate::color::Color;
use crate::geometry::{Rect, Vec2, rect, vec2};
use crate::id::{Id, IdMap};
use crate::input::{Event, Input, Key};
use crate::paint::{DrawList, ImageId, Limits};
use crate::spring::{Motion, Spring, SpringRect, SpringVec2};
use crate::text::TextEngine;
use crate::theme::Theme;
use crate::track::{Blend, Track};
use crate::transform::Placement;

#[cfg(feature = "dialogs")]
pub use self::files::{FileChoice, FileDialog};
pub use self::windows::NewWindow;

/// Which layers lie above others. Later ones cover earlier ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
pub enum Order {
    Background,
    #[default]
    Content,
    Bar,
    Window,
    Dialog,
    Popup,
    Toast,
    Tooltip,
}

/// Where a [`Track`] is.
#[derive(Clone, Copy)]
struct Playing {
    seconds: f64,
    /// Time and number of the frame that showed it last.
    time: f64,
    frame: u64,
    /// No frame was asked for right after that one.
    asleep: bool,
    running: bool,
}

/// What a widget reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Nothing, but it still covers what lies below.
    Hover,
    /// A click, when the button is let go over it.
    Click,
    /// The moment the button goes down.
    Press,
    /// Dragging, and a click when the button is let go over it.
    Drag,
}

/// Shape of the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Cursor {
    #[default]
    Arrow,
    Hand,
    Grab,
    Text,
    ResizeHorizontal,
    ResizeVertical,
    /// From the top left to the bottom right.
    ResizeDiagonal,
    /// From the top right to the bottom left.
    ResizeAntiDiagonal,
    Crosshair,
    Forbidden,
}

/// What happened to a widget in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response {
    /// The widget.
    pub id: Id,
    /// Where it was placed.
    pub rect: Rect,
    /// The pointer is over it.
    pub hovered: bool,
    /// The button is down and went down on it.
    pub held: bool,
    /// The button went down on it in this frame.
    pub pressed: bool,
    /// A press that began on it ended in this frame.
    pub released: bool,
    /// It was clicked, also from the keyboard or by a screen reader.
    pub clicked: bool,
    /// The press of this frame is the second of a double click.
    pub double_clicked: bool,
    /// The secondary button was clicked on it.
    pub secondary_clicked: bool,
    /// It has the keyboard focus.
    pub focused: bool,
    /// Its value changed in this frame.
    pub changed: bool,
    /// Movement of the pointer while held.
    pub delta: Vec2,
    /// Pointer position.
    pub pointer: Option<Vec2>,
}

impl Response {
    /// A response to nothing.
    pub fn idle(id: Id, rect: Rect) -> Self {
        Self {
            id,
            rect,
            hovered: false,
            held: false,
            pressed: false,
            released: false,
            clicked: false,
            double_clicked: false,
            secondary_clicked: false,
            focused: false,
            changed: false,
            delta: Vec2::ZERO,
            pointer: None,
        }
    }

    /// Whether it was clicked.
    pub const fn clicked(&self) -> bool {
        self.clicked
    }

    /// Whether its value changed.
    pub const fn changed(&self) -> bool {
        self.changed
    }

    /// Whether the pointer is over it.
    pub const fn hovered(&self) -> bool {
        self.hovered
    }
}

/// Something the window has to do after the frame.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Command {
    /// Put text on the clipboard.
    Copy(String),
    /// Ask for the text on the clipboard. It arrives as [`Event::Paste`].
    Paste,
    /// Open an address in the browser.
    OpenUrl(String),
    /// Close the window.
    Close,
    /// Hide the window and keep running.
    HideWindow,
    /// Show the window again.
    ShowWindow,
    /// Let the window follow the pointer until the button is let go. For windows without a
    /// title bar of the system.
    DragWindow,
    /// Put the window into the task bar.
    Minimize,
    /// Let the window fill the screen, or go back to the size it had before.
    ToggleMaximized,
    /// Keep the window above all others, or let it go below them again.
    KeepOnTop(bool),
    /// Let clicks go through to whatever lies below the window. Nothing in it can be clicked
    /// until that is taken back, for example with a shortcut or after some time.
    ClickThrough(bool),
    /// Change the window title.
    SetTitle(String),
    /// Open another window, or bring it to the front. See [`Context::open_window`].
    OpenWindow(NewWindow),
    /// Close the window with this name.
    CloseWindow(String),
    /// Let the user pick files, and answer with [`Context::give_files`].
    #[cfg(feature = "dialogs")]
    ChooseFiles(FileDialog),
    /// Show a message of the system. See [`Context::notify`].
    #[cfg(feature = "notifications")]
    Notify {
        /// The first line.
        title: String,
        /// The rest of it.
        body: String,
    },
    /// Send an image to the renderer: 8 bit RGBA, not premultiplied. It replaces the one that
    /// had this name before.
    UploadImage {
        /// Its name from now on.
        id: ImageId,
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
        /// Pixels, row by row.
        rgba: Vec<u8>,
    },
    /// Free an image.
    RemoveImage(ImageId),
}

/// When the next frame is needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repaint {
    /// Not before something happens.
    Wait,
    /// After some time.
    After(Duration),
    /// As soon as possible.
    Now,
}

/// Window the frame is made for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Size in points.
    pub size: Vec2,
    /// Physical pixels per point.
    pub pixels_per_point: f32,
}

/// Settings of a frame that apply to the whole window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Color behind everything.
    pub clear: Color,
    /// Direction the light on glass comes from, in radians. 0 is the top.
    pub light_angle: f32,
    /// See [`Theme::glass_tint`].
    pub glass_tint: f32,
    /// See [`Theme::reduce_transparency`].
    pub reduce_transparency: bool,
    /// See [`Theme::increase_contrast`].
    pub increase_contrast: bool,
}

/// Wakes the window from another thread, so it draws a frame.
#[derive(Clone)]
pub struct Waker(Arc<dyn Fn() + Send + Sync>);

impl Waker {
    /// A waker that calls a function.
    pub fn new(f: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(f))
    }

    /// Asks for a frame.
    pub fn wake(&self) {
        (self.0)();
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

/// What the last frames took. Filled in by the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Performance {
    /// Milliseconds of the interface code.
    pub ui_ms: f32,
    /// Milliseconds to hand the frame to the graphics card.
    pub encode_ms: f32,
    /// Milliseconds the graphics card needed, when it can tell.
    pub gpu_ms: Option<f32>,
    /// Milliseconds between frames while something moves, otherwise 0.
    pub interval_ms: f32,
    /// Times the window was drawn over, one more than the deepest stack of glass.
    pub passes: u32,
    /// Shapes, letters and images.
    pub shapes: u32,
    /// Pieces of glass.
    pub glass: u32,
    /// Pixels that were drawn again.
    pub redrawn: u64,
    /// Steps of quality that were left out to keep up, 0 to 2.
    pub thrift: u32,
}

/// Result of a frame.
#[derive(Debug)]
pub struct FrameOutput {
    /// What to draw, from back to front.
    pub draws: DrawList,
    /// Settings for the whole window.
    pub look: Look,
    /// What the window has to do.
    pub commands: Vec<Command>,
    /// When the next frame is needed.
    pub repaint: Repaint,
    /// Shape of the pointer.
    pub cursor: Cursor,
    /// Caret of the focused text field, for the window of the input method.
    pub text_caret: Option<Rect>,
    /// Description for screen readers, when it was asked for.
    pub access: Option<Vec<AccessNode>>,
    /// Widget with the keyboard focus.
    pub focus: Option<Id>,
}

/// The part of the window that is described is turned or scaled.
#[derive(Clone, Copy)]
struct Turned {
    /// From what is described to the window.
    to: Placement,
    /// The part of the window that shows it.
    clip: Rect,
}

impl Turned {
    fn shows(turned: Option<Self>, rect: Rect, p: Vec2) -> bool {
        match turned {
            None => rect.contains(p),
            Some(t) => t.clip.contains(p) && rect.contains(t.to.undo(p)),
        }
    }
}

/// What [`Context::turn`] changed.
pub(crate) struct Before {
    turned: Option<Turned>,
    pointer: Option<Vec2>,
    delta: Vec2,
    press_origin: Vec2,
    reveal: Option<Rect>,
}

struct Hit {
    id: Id,
    rect: Rect,
    turned: Option<Turned>,
}

impl Hit {
    fn is_at(&self, p: Vec2) -> bool {
        Turned::shows(self.turned, self.rect, p)
    }
}

struct Wheel {
    id: Id,
    rect: Rect,
    turned: Option<Turned>,
    x: bool,
    y: bool,
}

impl Wheel {
    fn is_at(&self, p: Vec2) -> bool {
        Turned::shows(self.turned, self.rect, p)
    }
}

#[derive(Default)]
struct Layer {
    list: DrawList,
    hits: Vec<Hit>,
    wheels: Vec<Wheel>,
}

struct Stored {
    value: Box<dyn Any>,
    frame: u64,
    time: f64,
}

struct Dragged {
    payload: Box<dyn Any>,
    source: Id,
}

#[derive(Clone, Copy)]
struct Morph {
    view: Id,
    spring: SpringRect,
    target: Rect,
    moving: bool,
    frame: u64,
}

/// Everything the framework remembers between frames.
pub struct Context {
    /// Colors, sizes and materials. Change it at any time.
    pub theme: Theme,
    /// Fonts and text layout.
    pub text: TextEngine,
    /// What the user did.
    pub input: Input,
    /// Color behind everything. It turns light or dark with the theme until you set one.
    pub clear: Color,
    /// The color of the theme that `clear` got last. It differs from `clear` once that was set.
    usual_clear: Color,
    /// Turns the light on all glass, in radians, for example with the tilt of a device.
    pub tilt: f32,
    /// What the last frames took.
    pub performance: Performance,
    /// Wakes the window from another thread. `None` when there is no window.
    pub waker: Option<Waker>,
    /// Whether the system shows its programs dark. Windows keep it up to date on Windows and macOS.
    /// `None` where the system does not tell, and without a window.
    pub system_dark: Option<bool>,
    light: Spring,
    swing: f32,
    viewport: Viewport,
    time: f64,
    dt: f32,
    frame: u64,
    pass: u32,

    state: IdMap<(Id, TypeId), Stored>,
    retention: (u64, f64),
    pending: VecDeque<Event>,

    layers: HashMap<(Order, Id), Layer>,
    layer_order: Vec<(Order, Id)>,
    /// Rank of each layer within its order, and the last frame that used it.
    raised: HashMap<(Order, Id), (u64, u64)>,
    raise_counter: u64,
    current: (Order, Id),
    turned: Option<Turned>,

    hot: Option<Id>,
    /// Layer of the widget under the pointer.
    hot_in: Option<(Order, Id)>,
    active: Option<Id>,
    /// Layer of the pressed widget, and what it does with the press.
    active_in: ((Order, Id), Sense),
    wheel_x: Option<Id>,
    wheel_y: Option<Id>,
    finger: touch::Finger,

    focus: Option<Id>,
    focus_visible: bool,
    /// What the Tab key goes through, each with its layer.
    focus_order: Vec<(Id, (Order, Id))>,
    /// Layers of this frame that keep the keyboard for themselves and what is above them.
    holds_focus: Vec<(Order, Id)>,
    /// What had the focus when such a layer took it, the latest last.
    lost_focus: Vec<Id>,
    /// Got the focus in this frame, maybe before it was placed.
    kept_focus: Id,
    reveal: Option<Id>,
    reveal_rect: Option<Rect>,

    popups: HashSet<Id>,
    drag: Option<Dragged>,
    dropped: bool,
    morphs: HashMap<Id, Morph>,

    commands: Vec<Command>,
    repaint: Repaint,
    relayout: bool,
    hidden: u32,
    cursor: Cursor,
    text_caret: Option<Rect>,

    window: String,
    #[cfg(feature = "dialogs")]
    chosen: Vec<(String, Vec<std::path::PathBuf>)>,
    #[cfg(feature = "tray")]
    tray_clicks: Vec<String>,
    menu_clicks: Vec<String>,

    access_on: bool,
    inspecting: bool,
    access_nodes: Vec<AccessNode>,
    access_requests: Vec<(Id, AccessRequest)>,
}

/// Whether there are as many bytes as an image of this size needs.
fn fits(width: u32, height: u32, rgba: &[u8]) -> bool {
    let bytes = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4));
    bytes.is_some_and(|n| n > 0 && n == rgba.len())
}

impl Default for Context {
    fn default() -> Self {
        Self::new(TextEngine::new())
    }
}

impl Context {
    /// Most times the layout of one frame runs while sizes are still settling.
    const MAX_PASSES: u32 = 3;
    /// What lies behind everything in a light and in a dark window. Both leave glass room to be
    /// brighter and darker than they are.
    const LIGHT: Color = Color::gray(0.85);
    const DARK: Color = Color::gray(0.11);

    /// The layer of the page.
    fn root() -> (Order, Id) {
        (Order::Content, Id::new("root"))
    }

    /// Turns `clear` light or dark with the theme, unless it was set. Every frame does this.
    /// Windows do it as well, to have the right color before their first frame.
    pub fn follow_theme(&mut self) {
        if self.clear == self.usual_clear {
            self.clear = if self.theme.dark { Self::DARK } else { Self::LIGHT };
            self.usual_clear = self.clear;
        }
    }

    /// Creates a context that uses these fonts.
    pub fn new(text: TextEngine) -> Self {
        let root = Self::root();
        Self {
            theme: Theme::default(),
            text,
            input: Input::new(),
            clear: Self::LIGHT,
            usual_clear: Self::LIGHT,
            tilt: 0.0,
            performance: Performance::default(),
            waker: None,
            system_dark: None,
            light: Spring::new(0.0),
            swing: 0.0,
            viewport: Viewport { size: vec2(800.0, 600.0), pixels_per_point: 1.0 },
            time: 0.0,
            dt: 0.0,
            frame: 0,
            pass: 0,
            state: IdMap::default(),
            retention: (1200, 300.0),
            pending: VecDeque::new(),
            layers: HashMap::new(),
            layer_order: Vec::new(),
            raised: HashMap::new(),
            raise_counter: 0,
            current: root,
            turned: None,
            hot: None,
            hot_in: None,
            active: None,
            active_in: (root, Sense::Hover),
            wheel_x: None,
            wheel_y: None,
            finger: touch::Finger::default(),
            focus: None,
            focus_visible: false,
            focus_order: Vec::new(),
            holds_focus: Vec::new(),
            lost_focus: Vec::new(),
            kept_focus: Id::new("none"),
            reveal: None,
            reveal_rect: None,
            popups: HashSet::new(),
            drag: None,
            dropped: false,
            morphs: HashMap::new(),
            commands: Vec::new(),
            repaint: Repaint::Wait,
            relayout: false,
            hidden: 0,
            cursor: Cursor::Arrow,
            text_caret: None,
            window: String::new(),
            #[cfg(feature = "dialogs")]
            chosen: Vec::new(),
            #[cfg(feature = "tray")]
            tray_clicks: Vec::new(),
            menu_clicks: Vec::new(),
            access_on: false,
            inspecting: false,
            access_nodes: Vec::new(),
            access_requests: Vec::new(),
        }
    }

    // ---- The frame ----

    /// Runs one frame. `time` is in seconds and only has to grow.
    ///
    /// `ui` describes the whole window. It runs again, without input and without time
    /// passing, when a size had to be guessed.
    pub fn run(
        &mut self,
        viewport: Viewport,
        time: f64,
        events: impl IntoIterator<Item = Event>,
        mut ui: impl FnMut(&mut Self),
    ) -> FrameOutput {
        self.begin(viewport, time, events);
        ui(self);
        while self.relayout && self.pass + 1 < Self::MAX_PASSES {
            self.begin_pass();
            ui(self);
        }
        self.end()
    }

    fn begin(&mut self, viewport: Viewport, time: f64, events: impl IntoIterator<Item = Event>) {
        self.frame += 1;
        // After a pause the first frame of an animation must not jump ahead.
        let dt = if self.frame == 1 { 0.0 } else { (time - self.time).max(0.0) };
        self.dt = if dt > 0.1 { 1.0 / 60.0 } else { dt as f32 };
        self.time = time;
        self.viewport = viewport;
        self.text.follow([self.theme.font.as_deref(), self.theme.mono_font.as_deref()]);
        self.text.begin_frame(time, viewport.pixels_per_point);

        self.pending.extend(events);
        self.input.lift_finger();
        self.input.begin_frame();
        while self.pending.front().is_some_and(|e| !self.input.must_defer(e)) {
            if let Some(e) = self.pending.pop_front() {
                self.input.apply(&e, time);
            }
        }
        if self.input.modifiers.shift && self.input.scroll.x == 0.0 {
            self.input.scroll = vec2(self.input.scroll.y, 0.0);
        }

        self.kept_focus = Id::new("none");
        self.reveal_rect = None;
        self.repaint = if self.pending.is_empty() { Repaint::Wait } else { Repaint::Now };
        self.land_finger();
        self.find_targets();
        self.follow_finger();
        self.route_focus();
        self.turn_light();
        self.pass = 0;
        self.start_pass();
    }

    /// The light leans a little while something scrolls.
    fn turn_light(&mut self) {
        self.swing *= (-9.0 * self.dt).exp();
        if self.swing.abs() < 0.002 {
            self.swing = 0.0;
        }
        let target = if self.theme.reduce_motion { 0.0 } else { self.tilt + 0.22 * self.swing };
        if self.light.step(target, Motion::new(0.55, 1.0), self.dt) || self.swing != 0.0 {
            self.request_repaint();
        }
    }

    /// Makes the light on glass lean, as scrolling does. `amount` goes from -1 to 1.
    pub fn swing_light(&mut self, amount: f32) {
        self.swing = (self.swing + amount).clamp(-1.0, 1.0);
        self.request_repaint();
    }

    fn begin_pass(&mut self) {
        self.pass += 1;
        self.dt = 0.0;
        self.input.begin_frame();
        self.access_requests.clear();
        self.start_pass();
    }

    fn start_pass(&mut self) {
        self.relayout = false;
        self.layers.values_mut().for_each(|l| {
            l.list.clear();
            l.hits.clear();
            l.wheels.clear();
        });
        self.layer_order.clear();
        self.focus_order.clear();
        self.holds_focus.clear();
        self.access_nodes.clear();
        self.cursor = Cursor::Arrow;
        self.text_caret = None;
        self.current = Self::root();
    }

    fn end(&mut self) -> FrameOutput {
        self.sort_layers();
        self.settle_focus();
        if !self.access_nodes.is_empty() {
            let focusable: HashSet<Id> = self.focus_order.iter().map(|f| f.0).collect();
            for n in &mut self.access_nodes {
                n.focusable = focusable.contains(&n.id);
            }
        }
        let mut draws = DrawList::default();
        for key in &self.layer_order {
            if let Some(l) = self.layers.get_mut(key) {
                draws.append(&mut l.list);
            }
        }
        if !self.input.down && self.active.is_some() {
            self.active = None;
            // What is hovered changes once the button is free again.
            self.request_repaint();
        }
        if self.has_finger() && !self.input.down {
            // Nothing is hovered once the finger is gone.
            self.request_repaint();
        }
        if self.drag.is_some() && !self.input.down {
            self.drag = None;
            self.request_repaint();
        }
        self.dropped = false;
        if self.relayout {
            self.request_repaint();
        }
        self.access_requests.clear();
        #[cfg(feature = "tray")]
        self.tray_clicks.clear();
        self.menu_clicks.clear();
        // A widget that disappeared cannot keep the pointer or the focus.
        if let Some(a) = self.active
            && !self.layers.values().any(|l| l.hits.iter().any(|h| h.id == a))
        {
            self.active = None;
        }
        let frame = self.frame;
        self.morphs.retain(|_, m| m.frame == frame);
        self.forget();
        self.follow_theme();

        FrameOutput {
            draws,
            look: Look {
                clear: self.clear,
                light_angle: self.light.value,
                glass_tint: self.theme.glass_tint,
                reduce_transparency: self.theme.reduce_transparency,
                increase_contrast: self.theme.increase_contrast,
            },
            commands: std::mem::take(&mut self.commands),
            repaint: self.repaint,
            cursor: self.cursor,
            text_caret: self.text_caret,
            access: self.access_on.then(|| std::mem::take(&mut self.access_nodes)),
            focus: self.focus,
        }
    }

    /// Takes the focus from widgets that are gone or lie below a layer that holds it, and gives it
    /// back once they can have it again.
    fn settle_focus(&mut self) {
        let raised = &self.raised;
        let holder = self.holds_focus.iter().map(|l| Self::rank(raised, *l)).max();
        let is_below = |l: &(Order, Id)| holder.is_some_and(|h| Self::rank(raised, *l) < h);
        if let Some(f) = self.focus {
            let place = self.focus_order.iter().find(|p| p.0 == f);
            if place.is_some_and(|p| is_below(&p.1)) {
                self.lost_focus.retain(|i| *i != f);
                self.lost_focus.push(f);
                self.focus = None;
            } else if place.is_none() && f != self.kept_focus {
                self.focus = None;
            }
        }
        self.focus_order.retain(|p| !is_below(&p.1));
        if self.focus.is_none() {
            let can_have = |i: &Id| self.focus_order.iter().any(|p| p.0 == *i);
            if let Some(at) = self.lost_focus.iter().rposition(can_have) {
                self.focus = Some(self.lost_focus[at]);
                self.lost_focus.truncate(at);
                self.request_repaint();
            }
        }
        if holder.is_none() {
            self.lost_focus.clear();
        }
    }

    fn forget(&mut self) {
        if !self.frame.is_multiple_of(128) {
            return;
        }
        let (frame, now, (frames, seconds)) = (self.frame, self.time, self.retention);
        self.state.retain(|_, s| frame - s.frame <= frames || now - s.time <= seconds);
        let shown: HashSet<_> = self.layer_order.iter().copied().collect();
        self.layers.retain(|k, _| shown.contains(k));
        self.raised.retain(|_, r| frame - r.1 < 2);
    }

    /// Where a layer lies among the others.
    fn rank(raised: &HashMap<(Order, Id), (u64, u64)>, layer: (Order, Id)) -> (Order, u64) {
        (layer.0, raised.get(&layer).map_or(0, |r| r.0))
    }

    fn sort_layers(&mut self) {
        let raised = &self.raised;
        self.layer_order.sort_by_key(|k| Self::rank(raised, *k));
    }

    /// Finds what lies under the pointer, from what the last frame placed.
    fn find_targets(&mut self) {
        (self.hot, self.hot_in, self.wheel_x, self.wheel_y) = (None, None, None, None);
        let Some(p) = self.input.pointer else { return };
        (self.wheel_x, self.wheel_y) = (self.wheel_at(p, 0), self.wheel_at(p, 1));
        for key in self.layer_order.iter().rev() {
            let Some(layer) = self.layers.get(key) else { continue };
            if let Some(hit) = layer.hits.iter().rev().find(|h| h.is_at(p)) {
                (self.hot, self.hot_in) = (Some(hit.id), Some(*key));
                // The page itself stays below everything that floats over it.
                let clicked = self.input.pressed || self.input.secondary_clicked;
                if clicked && *key != Self::root() {
                    self.raise_counter += 1;
                    self.raised.insert(*key, (self.raise_counter, self.frame));
                }
                break;
            }
        }
    }

    fn route_focus(&mut self) {
        if self.input.pressed {
            self.focus_visible = false;
        }
        // A finger may still scroll, which leaves the focus where it is.
        let elsewhere = if self.input.touch {
            self.input.released && !self.input.canceled && !self.finger.scrolls()
        } else {
            self.input.pressed
        };
        if elsewhere && self.focus != self.hot {
            self.focus = None;
        }
        if self.input.composition.is_empty() && self.input.take_key(Key::Tab) {
            let (n, back) = (self.focus_order.len(), self.input.modifiers.shift);
            let at = self.focus.and_then(|f| self.focus_order.iter().position(|i| i.0 == f));
            let next = match at {
                _ if n == 0 => None,
                Some(i) if back => Some((i + n - 1) % n),
                Some(i) => Some((i + 1) % n),
                None if back => Some(n - 1),
                None => Some(0),
            };
            if let Some(i) = next {
                self.focus_from_keyboard(self.focus_order[i].0);
            }
        }
        let asked = self.access_requests.iter().rev().find_map(|(id, r)| {
            matches!(r, AccessRequest::Focus | AccessRequest::Increment | AccessRequest::Decrement)
                .then_some(*id)
        });
        if let Some(id) = asked {
            self.focus_from_keyboard(id);
        }
    }

    fn focus_from_keyboard(&mut self, id: Id) {
        self.focus = Some(id);
        self.focus_visible = true;
        self.reveal = Some(id);
        self.request_repaint();
    }

    // ---- The window ----

    /// The whole window, in points.
    pub fn screen(&self) -> Rect {
        let whole = rect(0.0, 0.0, self.viewport.size.x, self.viewport.size.y);
        // What is turned reaches it from another side.
        self.turned.map_or(whole, |t| t.to.undo_area(whole))
    }

    /// Physical pixels per point.
    pub fn pixels_per_point(&self) -> f32 {
        self.viewport.pixels_per_point
    }

    /// Seconds since the window opened.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Seconds since the last frame. Zero while a frame repeats its layout.
    pub fn dt(&self) -> f32 {
        self.dt
    }

    /// Number of the frame.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Asks the window to do something after this frame.
    pub fn command(&mut self, c: Command) {
        self.commands.push(c);
    }

    /// Sets the pointer shape for this frame.
    pub fn set_cursor(&mut self, c: Cursor) {
        self.cursor = c;
    }

    /// Reports where the caret of the focused text field is.
    pub fn set_text_caret(&mut self, caret: Rect) {
        self.text_caret = Some(self.in_window(caret));
    }

    /// Puts text on the clipboard.
    pub fn copy_text(&mut self, text: impl Into<String>) {
        self.commands.push(Command::Copy(text.into()));
    }

    /// Opens a web address in the browser.
    pub fn open_url(&mut self, url: impl Into<String>) {
        self.commands.push(Command::OpenUrl(url.into()));
    }

    /// Shows a message of the system, which the user sees while other programs are in front. Where
    /// the user turned those off, nothing happens.
    #[cfg(feature = "notifications")]
    pub fn notify(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.commands.push(Command::Notify { title: title.into(), body: body.into() });
    }

    /// Whether the user just chose this item of the menus at the top of the screen of macOS.
    pub fn menu_item_clicked(&self, name: &str) -> bool {
        self.pass == 0 && self.menu_clicks.iter().any(|n| n == name)
    }

    /// Chooses an item of the menus at the top of the screen, for the next frame. Windows do this,
    /// and tests that play the user.
    pub fn click_menu_item(&mut self, name: impl Into<String>) {
        self.menu_clicks.push(name.into());
        self.request_repaint();
    }

    /// Whether the user just chose this item of the menu in the tray.
    #[cfg(feature = "tray")]
    pub fn tray_item_clicked(&self, name: &str) -> bool {
        self.pass == 0 && self.tray_clicks.iter().any(|n| n == name)
    }

    /// Chooses an item of the menu in the tray, for the next frame. Windows do this, and tests
    /// that play the user.
    #[cfg(feature = "tray")]
    pub fn click_tray_item(&mut self, name: impl Into<String>) {
        self.tray_clicks.push(name.into());
        self.request_repaint();
    }

    /// Uploads an image: 8 bit RGBA, row by row, not premultiplied. Upload it once and keep
    /// the id. `None` when the number of bytes does not fit the size.
    pub fn add_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> Option<ImageId> {
        if !fits(width, height, &rgba) {
            return None;
        }
        let id = self.new_image();
        self.commands.push(Command::UploadImage { id, width, height, rgba });
        Some(id)
    }

    /// Gives an image new pixels, such as the next picture of a film. The size may change. It is
    /// cheapest when it stays, and when all pixels are opaque. Returns `false`, and changes
    /// nothing, when the number of bytes does not fit the size.
    pub fn update_image(&mut self, id: ImageId, width: u32, height: u32, rgba: Vec<u8>) -> bool {
        if !fits(width, height, &rgba) {
            return false;
        }
        // Only the last pixels of a frame are ever seen.
        self.commands.retain(|c| !matches!(c, Command::UploadImage { id: i, .. } if *i == id));
        self.commands.push(Command::UploadImage { id, width, height, rgba });
        self.request_repaint();
        true
    }

    /// Makes a name for a picture that is already on the graphics card, and that the renderer
    /// gets from the program around it. Nothing is drawn for it until then.
    pub fn new_image(&mut self) -> ImageId {
        // Windows share their images, so no two of them may use the same name.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        ImageId(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// Frees an image.
    pub fn remove_image(&mut self, id: ImageId) {
        self.commands.push(Command::RemoveImage(id));
    }

    // ---- Frames ----

    /// Asks for another frame right after this one.
    pub fn request_repaint(&mut self) {
        if self.hidden == 0 {
            self.repaint = Repaint::Now;
        }
    }

    /// Asks for a frame after some time. The earliest request counts.
    pub fn request_repaint_after(&mut self, wait: Duration) {
        if self.hidden > 0 {
            return;
        }
        self.repaint = match self.repaint {
            Repaint::Wait => Repaint::After(wait),
            Repaint::After(old) => Repaint::After(old.min(wait)),
            Repaint::Now => Repaint::Now,
        };
    }

    /// Runs the layout again before this frame is shown, because a size had to be guessed or
    /// because something that was drawn already has changed.
    pub fn request_relayout(&mut self) {
        self.relayout = true;
    }

    /// Whether the code runs without being shown.
    pub fn is_hidden(&self) -> bool {
        self.hidden > 0
    }

    pub(crate) fn set_hidden(&mut self, on: bool) {
        if on { self.hidden += 1 } else { self.hidden -= 1 }
    }

    // ---- State ----

    /// Reads the state stored under an id, or its default.
    pub fn get<T: Clone + Default + 'static>(&mut self, id: Id) -> T {
        self.try_get(id).unwrap_or_default()
    }

    /// Reads the state stored under an id.
    pub fn try_get<T: Clone + 'static>(&mut self, id: Id) -> Option<T> {
        let s = self.state.get_mut(&(id, TypeId::of::<T>()))?;
        (s.frame, s.time) = (self.frame, self.time);
        s.value.downcast_ref::<T>().cloned()
    }

    /// Takes the state stored under an id. Use it with [`Context::set`] for state that is
    /// expensive to copy.
    pub fn take<T: 'static>(&mut self, id: Id) -> Option<T> {
        let s = self.state.remove(&(id, TypeId::of::<T>()))?;
        s.value.downcast::<T>().ok().map(|v| *v)
    }

    /// Stores state under an id. Each type has its own place.
    pub fn set<T: 'static>(&mut self, id: Id, value: T) {
        let (frame, time) = (self.frame, self.time);
        if let Some(s) = self.state.get_mut(&(id, TypeId::of::<T>()))
            && let Some(old) = s.value.downcast_mut::<T>()
        {
            *old = value;
            (s.frame, s.time) = (frame, time);
            return;
        }
        let stored = Stored { value: Box::new(value), frame, time };
        self.state.insert((id, TypeId::of::<T>()), stored);
    }

    /// Keeps unused state for this many frames and seconds, whichever is longer.
    pub fn set_retention(&mut self, frames: u64, seconds: f64) {
        self.retention = (frames, seconds);
    }

    // ---- Motion ----

    /// The motion to use instead of this one, see [`Theme::motion`].
    pub fn motion(&self, m: Motion) -> Motion {
        self.theme.motion(m)
    }

    /// A number that follows `target`. It starts at the target the first time.
    pub fn animate(&mut self, id: Id, target: f32, motion: Motion) -> f32 {
        self.animate_within(id, target, motion, Spring::PRECISION)
    }

    /// Like [`Context::animate`], resting once the motion left is within `precision`.
    pub fn animate_within(&mut self, id: Id, target: f32, motion: Motion, precision: f32) -> f32 {
        let mut s = self.try_get::<Spring>(id).unwrap_or(Spring::new(target));
        if s.step_within(target, self.motion(motion), self.dt, precision) {
            self.request_repaint();
        }
        self.set(id, s);
        s.value
    }

    /// A point that follows `target`.
    pub fn animate_vec2(&mut self, id: Id, target: Vec2, motion: Motion) -> Vec2 {
        let mut s = self.try_get::<SpringVec2>(id).unwrap_or(SpringVec2::new(target));
        if s.step(target, self.motion(motion), self.dt) {
            self.request_repaint();
        }
        self.set(id, s);
        s.value()
    }

    /// A rectangle that follows `target`.
    pub fn animate_rect(&mut self, id: Id, target: Rect, motion: Motion) -> Rect {
        let center = self.animate_vec2(id.with("center"), target.center(), motion);
        let size = self.animate_vec2(id.with("size"), target.size(), motion);
        Rect::from_center_size(center, size.max(Vec2::ZERO))
    }

    /// A color that follows `target`.
    pub fn animate_color(&mut self, id: Id, target: Color, motion: Motion) -> Color {
        // Opacity weighs the colors, so something transparent adds no tint on the way.
        let k = target.a;
        let goal = [target.r * k, target.g * k, target.b * k, k];
        let mut parts = self.try_get(id).unwrap_or(goal.map(Spring::new));
        let (motion, dt) = (self.motion(motion), self.dt);
        let mut moving = false;
        for (part, goal) in parts.iter_mut().zip(goal) {
            moving |= part.step(goal, motion, dt);
        }
        self.set(id, parts);
        if !moving {
            return target;
        }
        self.request_repaint();
        let [r, g, b, a] = parts.map(|s| s.value);
        let part = |v: f32| if a > 0.0 { (v / a).clamp(0.0, 1.0) } else { 0.0 };
        Color::rgba(part(r), part(g), part(b), a.clamp(0.0, 1.0))
    }

    /// Plays a track and returns its value for this frame. It starts when it is shown for the first
    /// time, and again when it comes back after a frame without it.
    ///
    /// With [`Theme::reduce_motion`] it is over at once. Use [`Track::at`] with
    /// [`Context::time`] for what has to move even then.
    pub fn play<T: Blend>(&mut self, id: Id, track: &Track<T>) -> T {
        let before = self.try_get::<Playing>(id).filter(|p| p.frame + 1 >= self.frame);
        let mut p = before.unwrap_or(Playing {
            seconds: 0.0,
            time: self.time,
            frame: self.frame,
            asleep: false,
            running: true,
        });
        if p.frame != self.frame {
            let passed = if p.asleep { self.time - p.time } else { f64::from(self.dt) };
            p.seconds += passed.max(0.0) * f64::from(self.theme.speed());
        }
        if self.theme.reduce_motion {
            p.seconds = track.total().unwrap_or(p.seconds);
        }
        let (mut value, still) = track.look(p.seconds);
        p.running = still != f64::INFINITY && !self.theme.reduce_motion;
        if self.theme.reduce_motion {
            value = track.end();
        }
        // Nothing has to be drawn while it waits.
        p.asleep = p.running && still > 0.1;
        if p.asleep {
            let wait = still / f64::from(self.theme.speed());
            // Something that long is not worth waking up for precisely.
            self.request_repaint_after(Duration::from_secs_f64(wait.min(3600.0)));
        } else if p.running {
            self.request_repaint();
        }
        (p.frame, p.time) = (self.frame, self.time);
        self.set(id, p);
        value
    }

    /// Lets a track start again.
    pub fn replay(&mut self, id: Id) {
        self.take::<Playing>(id);
        self.request_repaint();
    }

    /// Whether a track has not come to its end.
    pub fn is_playing(&mut self, id: Id) -> bool {
        self.try_get::<Playing>(id).is_some_and(|p| p.running && p.frame + 1 >= self.frame)
    }

    /// Moves something from the view that showed it to the view that shows it now, such as a
    /// cover that grows from a grid into a page. Returns where to draw it.
    pub fn morph(
        &mut self,
        key: impl std::hash::Hash,
        view: impl std::hash::Hash,
        r: Rect,
    ) -> Rect {
        let (key, view) = (Id::new(key), Id::new(view));
        let (dt, frame) = (self.dt, self.frame);
        let center = self.motion(Motion::new(0.38, 0.86));
        let size = self.motion(Motion::new(0.38, 0.94));
        let m = self.morphs.entry(key).or_insert(Morph {
            view,
            spring: SpringRect::new(r),
            target: r,
            moving: false,
            frame,
        });
        m.frame = frame;
        if m.view != view {
            m.view = view;
            m.moving = true;
        } else {
            // The target may move on the way, for example while the page scrolls.
            let d = r.center() - m.target.center();
            m.spring.center.x.value += d.x;
            m.spring.center.y.value += d.y;
        }
        m.target = r;
        if !m.moving {
            m.spring = SpringRect::new(r);
            return r;
        }
        m.moving = m.spring.step(r, center, size, dt) || dt == 0.0;
        let now = m.spring.value();
        self.request_repaint();
        now
    }

    /// Whether something is on its way between two views.
    pub fn is_morphing(&self, key: impl std::hash::Hash) -> bool {
        self.morphs.get(&Id::new(key)).is_some_and(|m| m.moving)
    }

    // ---- Layers ----

    /// Runs code that draws into another layer.
    pub fn with_layer<R>(&mut self, order: Order, id: Id, f: impl FnOnce(&mut Self) -> R) -> R {
        let key = (order, id);
        if !self.layer_order.contains(&key) {
            self.layer_order.push(key);
            // A layer that is new or comes back goes to the top of its order.
            let rank = self.raised.entry(key).or_insert((0, 0));
            if rank.1 + 1 < self.frame || rank.0 == 0 {
                self.raise_counter += 1;
                rank.0 = self.raise_counter;
            }
            rank.1 = self.frame;
        }
        self.layers.entry(key).or_default();
        let before = std::mem::replace(&mut self.current, key);
        // A menu turns with the button it opens from. What limits the button does not limit it.
        let turned = self.turned;
        self.turned = turned.map(|t| Turned { clip: Rect::EVERYTHING, ..t });
        let from = self.layer().list.draws.len();
        let result = f(self);
        if let Some(t) = turned.filter(|_| key != before) {
            self.layer().list.place(from, &t.to, Rect::EVERYTHING, &Limits::default());
        }
        self.turned = turned;
        self.current = before;
        result
    }

    /// Everything until [`Context::turn_back`] is described before it is turned and scaled: the
    /// pointer is where it would be then. `clip` is the part that shows it.
    pub(crate) fn turn(&mut self, to: &Placement, clip: Rect) -> Before {
        let i = &mut self.input;
        let before = Before {
            turned: self.turned,
            pointer: i.pointer,
            delta: i.pointer_delta,
            press_origin: i.press_origin,
            reveal: self.reveal_rect.take(),
        };
        i.pointer = i.pointer.map(|p| to.undo(p));
        i.pointer_delta = to.back_along(i.pointer_delta);
        i.press_origin = to.undo(i.press_origin);
        self.turned = Some(match before.turned {
            None => Turned { to: *to, clip },
            Some(t) => Turned { to: to.then(&t.to), clip: t.clip.intersect(t.to.area(clip)) },
        });
        before
    }

    pub(crate) fn turn_back(&mut self, to: &Placement, before: Before) {
        self.turned = before.turned;
        let i = &mut self.input;
        (i.pointer, i.pointer_delta) = (before.pointer, before.delta);
        i.press_origin = before.press_origin;
        self.reveal_rect = self.reveal_rect.map(|r| to.area(r)).or(before.reveal);
    }

    /// Where something that is described now is in the window.
    fn in_window(&self, r: Rect) -> Rect {
        self.turned.map_or(r, |t| t.to.area(r))
    }

    /// Order of the current layer.
    pub fn order(&self) -> Order {
        self.current.0
    }

    /// Drawings of the current layer.
    pub fn draw_list(&mut self) -> &mut DrawList {
        &mut self.layer().list
    }

    fn layer(&mut self) -> &mut Layer {
        if !self.layer_order.contains(&self.current) {
            self.layer_order.push(self.current);
        }
        self.layers.entry(self.current).or_default()
    }

    // ---- Interaction ----

    /// Registers a widget and tells what happened to it. `clip` is the part of the window
    /// that shows it.
    pub fn interact(
        &mut self,
        id: Id,
        rect: Rect,
        clip: Rect,
        sense: Sense,
        enabled: bool,
    ) -> Response {
        let mut r = Response::idle(id, rect);
        if self.hidden > 0 {
            return r;
        }
        let (visible, turned) = (rect.intersect(clip), self.turned);
        self.layer().hits.push(Hit { id, rect: visible, turned });
        r.pointer = self.input.pointer;
        if !enabled {
            return r;
        }
        let over = self.hot == Some(id) && self.input.pointer.is_some_and(|p| visible.contains(p));
        r.hovered = over && self.active.is_none_or(|a| a == id);
        r.secondary_clicked = over && self.input.secondary_clicked;
        r.focused = self.focus == Some(id);
        if sense == Sense::Hover {
            return r;
        }
        if over && self.input.pressed {
            self.active = Some(id);
            self.active_in = (self.current, sense);
            r.pressed = true;
            r.double_clicked = self.input.double_clicked;
        }
        if self.active == Some(id) {
            r.held = self.input.down;
            r.released = self.input.released;
            r.delta = if r.held { self.input.pointer_delta } else { Vec2::ZERO };
        }
        r.clicked = match sense {
            // A finger that lands may be about to scroll.
            Sense::Press if !self.input.touch => r.pressed,
            _ => r.released && over && !self.input.canceled,
        };
        if sense != Sense::Drag && r.focused && self.focus_visible {
            r.clicked |= self.input.take_key(Key::Enter) || self.input.take_key(Key::Space);
        }
        r.clicked |= self.take_access(id, |q| matches!(q, AccessRequest::Click)).is_some();
        if r.clicked || r.released {
            self.request_repaint();
        }
        r
    }

    /// Lets a widget take over a press that began on another one inside of it, such as when a row
    /// is pulled by a button in it. The other one is not clicked then. Widgets that are dragged
    /// themselves keep the press.
    pub fn take_press(&mut self, id: Id, area: Rect) {
        let (layer, sense) = self.active_in;
        let free = self.active.is_some() && layer == self.current && sense != Sense::Drag;
        if self.input.down && free && area.contains(self.input.press_origin) {
            self.active = Some(id);
        }
    }

    /// Registers an area that scrolls and returns the wheel movement it receives.
    pub fn wheel(&mut self, id: Id, rect: Rect, x: bool, y: bool) -> Vec2 {
        if self.hidden > 0 {
            return Vec2::ZERO;
        }
        let turned = self.turned;
        self.layer().wheels.push(Wheel { id, rect, turned, x, y });
        // What is larger moves as far in the window as anything else.
        let d = self.input.scroll / turned.map_or(1.0, |t| t.to.scale);
        vec2(
            if x && self.wheel_x == Some(id) { d.x } else { 0.0 },
            if y && self.wheel_y == Some(id) { d.y } else { 0.0 },
        )
    }

    /// Adds a widget to the order of the Tab key.
    pub fn focusable(&mut self, id: Id, rect: Rect) {
        if self.hidden > 0 {
            return;
        }
        self.focus_order.push((id, self.current));
        if self.reveal == Some(id) {
            self.reveal = None;
            self.reveal_rect = Some(rect);
        }
    }

    /// Keeps the keyboard in the current layer and those above it for this frame. Widgets below it
    /// lose the focus and are left out by the Tab key. The one that had the focus gets it back when
    /// no layer asks for this any more. For what has to be dealt with first, such as a dialog.
    pub fn hold_focus(&mut self) {
        if self.hidden == 0 {
            self.holds_focus.push(self.current);
        }
    }

    /// Place of a widget that got the focus in this frame and should scroll into view. It
    /// is known once the widget was placed.
    pub fn reveal(&self) -> Option<Rect> {
        self.reveal_rect
    }

    /// Widget with the keyboard focus.
    pub fn focus(&self) -> Option<Id> {
        self.focus
    }

    /// Gives the keyboard focus to a widget, or to none.
    pub fn set_focus(&mut self, id: Option<Id>) {
        self.kept_focus = id.unwrap_or(self.kept_focus);
        if self.focus != id {
            self.focus = id;
            self.request_repaint();
        }
    }

    /// Whether the widget should show that it has the focus, because it got it from the
    /// keyboard or a screen reader.
    pub fn shows_focus(&self, id: Id) -> bool {
        self.focus_visible && self.focus == Some(id)
    }

    /// Whether the pointer belongs to the interface: it is over a widget, or drags one. A program
    /// around the interface should ignore the pointer then.
    pub fn wants_pointer(&self) -> bool {
        self.hot.is_some() || self.active.is_some()
    }

    /// Whether keys belong to the interface, because a widget has the focus.
    pub fn wants_keyboard(&self) -> bool {
        self.focus.is_some()
    }

    /// Whether the last frame placed a widget at this point.
    pub fn is_widget_at(&self, p: Vec2) -> bool {
        let layers = self.layer_order.iter().filter_map(|k| self.layers.get(k));
        layers.flat_map(|l| &l.hits).any(|h| h.is_at(p))
    }

    /// Whether the pointer is over a widget of a layer above the current one, such as a menu that
    /// was opened from here.
    pub fn is_covered(&self) -> bool {
        let rank = |layer| Self::rank(&self.raised, layer);
        self.hot_in.is_some_and(|hot| rank(hot) > rank(self.current))
    }

    /// Whether the pointer is over nothing that reacts.
    pub fn pointer_is_free(&self) -> bool {
        self.hot.is_none()
    }

    // ---- Popups ----

    /// Whether a popup is open.
    pub fn is_open(&self, id: Id) -> bool {
        self.popups.contains(&id)
    }

    /// Opens or closes a popup.
    pub fn set_open(&mut self, id: Id, open: bool) {
        let changed = if open { self.popups.insert(id) } else { self.popups.remove(&id) };
        if changed {
            self.request_repaint();
        }
        if changed && open && self.input.touch && self.input.secondary_clicked {
            // The finger rested to open this, and does not click when it is lifted.
            self.active = None;
        }
    }

    // ---- Drag and drop ----

    /// Starts dragging a value.
    pub fn start_drag<T: 'static>(&mut self, source: Id, payload: T) {
        self.drag = Some(Dragged { payload: Box::new(payload), source });
        self.request_repaint();
    }

    /// Stops dragging without a drop.
    pub fn cancel_drag(&mut self) {
        self.drag = None;
        self.active = None;
        self.request_repaint();
    }

    /// The widget a running drag started from.
    pub fn drag_source(&self) -> Option<Id> {
        self.drag.as_ref().map(|d| d.source)
    }

    /// The dragged value, when it has this type.
    pub fn dragged<T: 'static>(&self) -> Option<&T> {
        self.drag.as_ref()?.payload.downcast_ref()
    }

    /// Whether a value of this type is dragged over an area.
    pub fn is_dragged_over<T: 'static>(&self, area: Rect) -> bool {
        self.dragged::<T>().is_some() && self.input.pointer.is_some_and(|p| area.contains(p))
    }

    /// Takes a value of this type that was let go over an area in this frame.
    pub fn take_drop<T: 'static>(&mut self, area: Rect) -> Option<T> {
        if !self.input.released
            || self.input.canceled
            || self.dropped
            || !self.is_dragged_over::<T>(area)
        {
            return None;
        }
        self.dropped = true;
        let payload = self.drag.take()?.payload;
        payload.downcast::<T>().ok().map(|b| *b)
    }

    // ---- Accessibility ----

    /// Whether somebody listens to the description.
    pub fn accessibility(&self) -> bool {
        self.access_on
    }

    /// Turns the description for screen readers on or off.
    pub fn set_accessibility(&mut self, on: bool) {
        self.access_on = on;
    }

    /// Whether the inspector is shown.
    pub fn inspecting(&self) -> bool {
        self.inspecting
    }

    /// Shows or hides the inspector, which tells developers what the pointer is on, how large it
    /// is, and how long the last frame took.
    pub fn set_inspecting(&mut self, on: bool) {
        if on != self.inspecting {
            self.inspecting = on;
            self.request_repaint();
        }
    }

    /// Adds a description, when somebody listens.
    pub fn describe(&mut self, node: impl FnOnce() -> AccessNode) {
        if (self.access_on || self.inspecting) && self.hidden == 0 {
            let mut n = node();
            n.layer = self.current;
            n.rect = self.in_window(n.rect);
            self.access_nodes.push(n);
        }
    }

    /// Number of descriptions so far in this frame.
    pub fn described(&self) -> usize {
        self.access_nodes.len()
    }

    /// Names everything that was described since then and has no name yet.
    pub fn name_described(&mut self, since: usize, name: &str) {
        let later = self.access_nodes.iter_mut().skip(since);
        later.filter(|n| n.name.is_empty()).for_each(|n| n.name = name.into());
    }

    /// Descriptions of this frame so far.
    pub fn access_nodes(&self) -> &[AccessNode] {
        &self.access_nodes
    }

    /// Hands a request of a screen reader to the next frame.
    pub fn access_request(&mut self, id: Id, request: AccessRequest) {
        self.access_requests.push((id, request));
    }

    /// Takes the first request for a widget that matches.
    pub fn take_access(
        &mut self,
        id: Id,
        wanted: impl Fn(&AccessRequest) -> bool,
    ) -> Option<AccessRequest> {
        let at = self.access_requests.iter().position(|(i, r)| *i == id && wanted(r))?;
        Some(self.access_requests.remove(at).1)
    }
}
