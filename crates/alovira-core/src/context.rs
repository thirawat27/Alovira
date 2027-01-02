//! Everything that lives longer than one frame: state of widgets, focus, layers and input.

#[cfg(feature = "clipboard-images")]
mod clipboard;
mod commands;
mod drag;
#[cfg(feature = "dialogs")]
mod files;
mod focus;
mod frame;
mod images;
mod layers;
mod motion;
mod pointer;
mod reading;
mod response;
mod state;
mod touch;
mod windows;

use std::any::TypeId;
use std::cell::Cell;
use std::collections::{HashSet, VecDeque};
use std::time::Duration;

use crate::access::{AccessNode, AccessRequest};
use crate::color::Color;
use crate::geometry::{Rect, rect, vec2};
use crate::id::{Id, IdMap};
use crate::input::{Event, Input};
use crate::paint::DrawList;
use crate::spring::{Motion, Spring};
use crate::text::TextEngine;
use crate::theme::Theme;

#[cfg(feature = "clipboard-images")]
pub use self::clipboard::ClipboardImage;
use self::drag::Dragged;
#[cfg(feature = "dialogs")]
pub use self::files::{FileChoice, FileDialog};
pub use self::frame::{
    Command, FrameOutput, Look, Performance, Repaint, Viewport, Waker, WindowState,
};
pub use self::layers::Order;
use self::layers::{Layer, Turned};
use self::motion::Morph;
use self::pointer::{Hit, Wheel};
pub use self::reading::{Movable, Texts};
pub use self::response::{Cursor, Response, Sense};
use self::state::Stored;
pub use self::windows::NewWindow;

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
    /// The area under the pointer that zooms.
    zoomed: Option<Id>,
    wheel_x: Option<Id>,
    wheel_y: Option<Id>,
    finger: touch::Finger,

    focus: Option<Id>,
    focus_visible: bool,
    /// The widget that takes the Tab key for itself while it has the focus.
    tab_for: Option<Id>,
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
    window_state: WindowState,
    zoom: f32,
    #[cfg(feature = "dialogs")]
    chosen: Vec<(String, Vec<std::path::PathBuf>)>,
    #[cfg(feature = "tray")]
    tray_clicks: Vec<String>,
    menu_clicks: Vec<String>,

    access_on: bool,
    inspecting: bool,
    access_nodes: Vec<AccessNode>,
    movable: Vec<Movable>,
    texts: Option<Texts>,
    access_requests: Vec<(Id, AccessRequest)>,
}

impl Default for Context {
    fn default() -> Self {
        Self::new(TextEngine::new())
    }
}

impl Context {
    /// Most times the layout of one frame runs while sizes are still settling.
    const MAX_PASSES: u32 = 3;

    /// Turns `clear` light or dark with the theme, unless it was set. Every frame does this.
    /// Windows do it as well, to have the right color before their first frame.
    pub fn follow_theme(&mut self) {
        if self.clear == self.usual_clear {
            self.clear = self.theme.page_color();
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
            clear: Theme::PAGE[0],
            usual_clear: Theme::PAGE[0],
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
            zoomed: None,
            wheel_x: None,
            wheel_y: None,
            finger: touch::Finger::default(),
            focus: None,
            focus_visible: false,
            focus_order: Vec::new(),
            holds_focus: Vec::new(),
            holder: None,
            closes: [Vec::new(), Vec::new()],
            tab_for: None,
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
            window_state: WindowState::default(),
            zoom: 1.0,
            #[cfg(feature = "dialogs")]
            chosen: Vec::new(),
            #[cfg(feature = "tray")]
            tray_clicks: Vec::new(),
            menu_clicks: Vec::new(),
            access_on: false,
            inspecting: false,
            access_nodes: Vec::new(),
            movable: Vec::new(),
            texts: None,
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
        self.run_pass(&mut ui);
        while self.relayout && self.pass + 1 < Self::MAX_PASSES {
            self.begin_pass();
            self.run_pass(&mut ui);
        }
        self.end()
    }

    fn run_pass(&mut self, ui: &mut impl FnMut(&mut Self)) {
        if self.theme.right_to_left { self.run_mirrored(ui) } else { ui(self) }
    }

    fn begin(&mut self, viewport: Viewport, time: f64, events: impl IntoIterator<Item = Event>) {
        self.frame += 1;
        // After a pause the first frame of an animation must not jump ahead.
        let dt = if self.frame == 1 { 0.0 } else { (time - self.time).max(0.0) };
        self.dt = if dt > 0.1 { 1.0 / 60.0 } else { dt as f32 };
        self.time = time;
        let free = self.viewport.insets.bottom;
        self.viewport = viewport.usable();
        if self.viewport.insets.bottom > free && self.text_caret.is_some() {
            // The keyboard of a phone comes up, maybe over what the user writes into.
            self.reveal = self.focus;
        }
        let fonts = [self.theme.font.as_deref(), self.theme.mono_font.as_deref()];
        self.text.follow(fonts, &self.theme.fallback_fonts);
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
        self.tab_for = None;
        self.closes[1].clear();
        self.access_nodes.clear();
        self.movable.clear();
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
            self.count_items();
        }
        let draws = self.take_draws();
        if !self.input.down {
            self.let_go();
        }
        self.dropped = false;
        if self.relayout {
            self.request_repaint();
        }
        self.access_requests.clear();
        #[cfg(feature = "tray")]
        self.tray_clicks.clear();
        self.menu_clicks.clear();
        self.forget_missing();
        self.forget();
        self.follow_theme();

        FrameOutput {
            draws,
            look: self.look(),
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

    /// Ends what goes on while a button or a finger is down.
    fn let_go(&mut self) {
        // What is hovered changes once the button is free again, and nothing is hovered once the
        // finger is gone.
        if self.active.take().is_some() | self.drag.take().is_some() | self.has_finger() {
            self.request_repaint();
        }
    }

    fn look(&self) -> Look {
        Look {
            clear: self.clear,
            light_angle: self.light.value,
            glass_tint: self.theme.glass_tint,
            reduce_transparency: self.theme.reduce_transparency,
            increase_contrast: self.theme.increase_contrast,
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

    /// Forgets what belongs to widgets that were not shown in this frame.
    fn forget_missing(&mut self) {
        // A widget that disappeared cannot keep the pointer.
        if let Some(a) = self.active
            && !self.layers.values().any(|l| l.hits.iter().any(|h| h.id == a))
        {
            self.active = None;
        }
        let frame = self.frame;
        self.morphs.retain(|_, m| m.frame == frame);
        // What nobody asks for any more is gone, and must not be open when it comes back.
        self.popups.retain(|_, asked| frame - asked.get() < 2);
    }

    /// Forgets from time to time what was not used for long.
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

    // ---- The window ----

    /// The whole window, in points.
    pub fn screen(&self) -> Rect {
        let whole = rect(0.0, 0.0, self.viewport.size.x, self.viewport.size.y);
        // What is turned reaches it from another side.
        self.turned.map_or(whole, |t| t.to.undo_area(whole))
    }

    /// The part of the window that the system does not cover, in points. On phones it leaves out the bars,
    /// the camera and the keyboard. Elsewhere it is the whole window. The program begins there, and
    /// dialogs, menus and messages stay in it.
    pub fn safe_area(&self) -> Rect {
        let v = self.viewport;
        let part = rect(0.0, 0.0, v.size.x, v.size.y).inset(v.insets);
        self.turned.map_or(part, |t| t.to.undo_area(part))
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
