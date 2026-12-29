//! Everything that lives longer than one frame: state of widgets, focus, layers and input.

mod drag;
#[cfg(feature = "dialogs")]
mod files;
mod focus;
mod motion;
mod reading;
mod touch;
mod windows;

use std::any::{Any, TypeId};
use std::cell::Cell;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::access::{AccessNode, AccessRequest};
use crate::color::Color;
use crate::geometry::{Rect, Vec2, rect, vec2};
use crate::id::{Id, IdMap};
use crate::input::{Event, Input, Key};
use crate::paint::{DrawList, ImageId, Limits};
use crate::spring::{Motion, Spring};
use crate::text::TextEngine;
use crate::theme::Theme;
use crate::transform::Placement;

use self::drag::Dragged;
#[cfg(feature = "dialogs")]
pub use self::files::{FileChoice, FileDialog};
use self::motion::Morph;
pub use self::windows::NewWindow;

/// Which layers lie above others. Later ones cover earlier ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(missing_docs)]
#[non_exhaustive]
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

/// What a widget reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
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
#[non_exhaustive]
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
#[non_exhaustive]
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
    /// The press of this frame is the third of a triple click.
    pub triple_clicked: bool,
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
            triple_clicked: false,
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
#[non_exhaustive]
pub struct Viewport {
    /// Size in points.
    pub size: Vec2,
    /// Physical pixels per point.
    pub pixels_per_point: f32,
}

impl Viewport {
    /// A window with a size in points.
    pub const fn new(size: Vec2, pixels_per_point: f32) -> Self {
        Self { size, pixels_per_point }
    }

    /// One that can be laid out, also when the window has no size or scale yet.
    fn usable(self) -> Self {
        let side = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
        let scale = self.pixels_per_point;
        Self {
            size: vec2(side(self.size.x), side(self.size.y)),
            pixels_per_point: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
        }
    }
}

/// Settings of a frame that apply to the whole window.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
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
#[non_exhaustive]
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
#[non_exhaustive]
pub struct FrameOutput {
    /// What to draw, from back to front.
    #[doc(hidden)]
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

    layers: IdMap<(Order, Id), Layer>,
    layer_order: Vec<(Order, Id)>,
    /// Rank of each layer within its order, and the last frame that used it.
    raised: IdMap<(Order, Id), (u64, u64)>,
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
    /// The topmost of them in the last frame.
    holder: Option<(Order, Id)>,
    /// Layers that something can be closed in with Escape, of the last frame and of this one.
    closes: [Vec<(Order, Id)>; 2],
    /// What had the focus when such a layer took it, the latest last.
    lost_focus: Vec<Id>,
    /// Got the focus in this frame, maybe before it was placed.
    kept_focus: Id,
    reveal: Option<Id>,
    reveal_rect: Option<Rect>,

    /// Open popups, and the last frame in which somebody asked for each.
    popups: IdMap<Id, Cell<u64>>,
    drag: Option<Dragged>,
    dropped: bool,
    morphs: IdMap<Id, Morph>,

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
            viewport: Viewport::new(vec2(800.0, 600.0), 1.0),
            time: 0.0,
            dt: 0.0,
            frame: 0,
            pass: 0,
            state: IdMap::default(),
            retention: (1200, 300.0),
            pending: VecDeque::new(),
            layers: IdMap::default(),
            layer_order: Vec::new(),
            raised: IdMap::default(),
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
            holder: None,
            closes: [Vec::new(), Vec::new()],
            lost_focus: Vec::new(),
            kept_focus: Id::new("none"),
            reveal: None,
            reveal_rect: None,
            popups: IdMap::default(),
            drag: None,
            dropped: false,
            morphs: IdMap::default(),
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
        self.viewport = viewport.usable();
        self.text.follow([self.theme.font.as_deref(), self.theme.mono_font.as_deref()]);
        self.text.begin_frame(time, self.viewport.pixels_per_point);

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
        self.closes.swap(0, 1);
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
        if !amount.is_finite() {
            return;
        }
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
        self.closes[1].clear();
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
        let draws = self.take_draws();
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
        // What nobody asks for any more is gone, and must not be open when it comes back.
        self.popups.retain(|_, asked| frame - asked.get() < 2);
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
            access: self.access_on.then(|| {
                // The next frame needs about as much room.
                let next = Vec::with_capacity(self.access_nodes.len());
                std::mem::replace(&mut self.access_nodes, next)
            }),
            focus: self.focus,
        }
    }

    /// All drawings from back to front.
    fn take_draws(&mut self) -> DrawList {
        let mut all = DrawList::default();
        let lists = || self.layer_order.iter().filter_map(|k| self.layers.get(k)).map(|l| &l.list);
        let (draws, masks) =
            lists().fold((0, 0), |n, l| (n.0 + l.draws.len(), n.1 + l.masks.len()));
        for key in &self.layer_order {
            let Some(Layer { list, .. }) = self.layers.get_mut(key) else { continue };
            if all.draws.is_empty() {
                // The page itself comes first and has nearly everything. Its list is handed on
                // instead of copied. The next one gets room for the other layers as well, which are
                // added to it then.
                let next =
                    DrawList { draws: Vec::with_capacity(draws), masks: Vec::with_capacity(masks) };
                all = std::mem::replace(list, next);
            } else {
                all.append(list);
            }
        }
        all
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
    fn rank(raised: &IdMap<(Order, Id), (u64, u64)>, layer: (Order, Id)) -> (Order, u64) {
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

    /// Whether the user just chose this item of the menus of the program.
    pub fn menu_item_clicked(&self, name: &str) -> bool {
        self.pass == 0 && self.menu_clicks.iter().any(|n| n == name)
    }

    /// Chooses an item of the menus of the program, for the next frame. Windows do this,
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
    #[doc(hidden)]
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
            r.triple_clicked = self.input.triple_clicked;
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

    /// Whether the pointer belongs to the interface: it is over a widget, or drags one. A program
    /// around the interface should ignore the pointer then.
    pub fn wants_pointer(&self) -> bool {
        self.hot.is_some() || self.active.is_some()
    }

    /// Whether the last frame placed a widget at this point.
    pub fn is_widget_at(&self, p: Vec2) -> bool {
        let layers = self.layer_order.iter().filter_map(|k| self.layers.get(k));
        layers.flat_map(|l| &l.hits).any(|h| h.is_at(p))
    }

    /// Whether the pointer is over a widget of a layer above the current one, such as a menu that
    /// was opened from here.
    pub fn is_covered(&self) -> bool {
        self.hot_in.is_some_and(|l| self.is_above(l))
    }

    /// Whether a layer lies above the current one.
    fn is_above(&self, layer: (Order, Id)) -> bool {
        Self::rank(&self.raised, layer) > Self::rank(&self.raised, self.current)
    }

    /// Whether the pointer is over nothing that reacts.
    pub fn pointer_is_free(&self) -> bool {
        self.hot.is_none()
    }

    // ---- Popups ----

    /// Whether a popup is open.
    pub fn is_open(&self, id: Id) -> bool {
        self.popups.get(&id).inspect(|asked| asked.set(self.frame)).is_some()
    }

    /// Opens or closes a popup.
    pub fn set_open(&mut self, id: Id, open: bool) {
        let before = if open {
            self.popups.insert(id, Cell::new(self.frame))
        } else {
            self.popups.remove(&id)
        };
        let changed = before.is_some() != open;
        if changed {
            self.request_repaint();
        }
        if changed && open && self.input.touch && self.input.secondary_clicked {
            // The finger rested to open this, and does not click when it is lifted.
            self.active = None;
        }
    }
}
