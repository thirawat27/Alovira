# Engine behaviour specification

Status: clean-room behavioural specification of "the reference system" (an open-source, MIT/Apache-2.0, immediate-mode, GPU-rendered UI framework whose controls are refracting glass). It is written by a reader for an author who never sees the source. It describes behaviour, contracts and numbers. It contains no source code.

Conventions used throughout:

- "pt" is a logical point. "px" is a physical pixel. `ppp` is physical pixels per point (the display scale factor).
- Coordinates have the origin at the top left of the window, x to the right, y downwards.
- `lerp(a, b, t) = a + (b - a) * t`. `clamp(x, lo, hi)` limits x. `smoothstep(e0, e1, x)` is the cubic S-curve `t*t*(3 - 2t)` with `t = clamp((x - e0) / (e1 - e0), 0, 1)`; when `e0 > e1` it falls instead of rising.
- `luma(c) = 0.299 r + 0.587 g + 0.114 b`.
- `sat(c, k) = max(lerp(grey(luma(c)), c, k), 0)`: saturation change; k = 1 leaves c unchanged, k > 1 extrapolates away from grey.
- Colours are stored and blended in the sRGB encoding (no linearisation anywhere), see section 6.
- Environment variables are written `<PREFIX>_NAME`; the prefix is the upper-case project name of the reference system and is to be replaced by the new project's own.
- Scope: engine only. Widgets (buttons, sliders, scroll areas, menus, toasts, drag sources, ...) are specified in a separate document. Where the engine only provides plumbing for a widget, that is said.

## 1. App lifecycle and window host

### 1.1 The application contract

An application is a value implementing five callbacks; only the second is mandatory.

| Callback | When | Default |
| --- | --- | --- |
| `setup(ctx)` | Once, after the window and GPU exist and before the first frame. For uploading images, changing the theme. | nothing |
| `update(ctx, info)` | For every frame, and again (without input) when a frame is re-run for layout. Reads input, changes app state, describes the whole interface. `info` holds the timings known **before** this frame. | required |
| `file_dropped(ctx, path)` | When the OS drops a file on the window; called immediately from the event handler (outside a frame), once per file. A redraw follows. | nothing |
| `close_requested(ctx) -> bool` | When the user asks to close the window. Returning true ends the run; false keeps running (for example after asking to hide the window). | true |
| `window_created(window)` | Once, with the native window object, after it is created and before it is shown and before `setup`. For platform calls the framework does not make itself. The windowing library is re-exported for this. | nothing |

`run(options, app)` opens one window, runs until it closes, and returns `Ok` or an error string.

### 1.2 Options

| Option | Default | Meaning |
| --- | --- | --- |
| `title` | the project's name | Window title; also the label of the accessibility root. |
| `size` | (1180, 780) pt | Initial inner size. Reduced if the monitor is smaller (1.4). |
| `min_size` | (480, 360) pt | Minimum inner size. |
| `vsync` | true | Present mode with or without waiting for display refresh. |
| `low_power` | true | Prefer the integrated GPU on machines with two. |
| `visible` | true | Show the window once the first frame is ready. False starts hidden. |
| `icon` | none | RGBA 8-bit image (width, height, pixels) for the window and task bar (Windows and X11). An invalid icon logs a warning and is ignored. |
| `title_bar_follows_theme` | true | The native title bar is dark when `theme.dark` is. |
| `title_bar_colors` | none | Two colours, [light theme, dark theme], for the title-bar background. Windows 11 only. |

### 1.3 Start-up sequence

1. Record the start time; create the event loop (with a channel for events from other threads), a fresh context, and open the trace file if `<PREFIX>_TRACE` is set.
2. When the event loop first reports it is ready: create the window **invisible**, with title, size, minimum size and icon.
3. Install the waker in the context (1.9).
4. Create the accessibility adapter. It must exist before the window is first shown.
5. Fit and centre the window on its monitor (1.4).
6. Create the GPU surface, choose the adapter and device (10.2), choose the surface format, configure the surface with the window's pixel size (each side at least 1), the present mode and a frame latency of 1; create the renderer; log the adapter name and back end.
7. Call `window_created`, then `setup`.
8. Draw one frame.
9. Make the window visible if `visible` is set. This order avoids a flash of an empty window.
10. Flag a redraw and run any host commands issued so far.

Later "ready" notifications do nothing if the window already exists.

Error cases, all returned from `run` as text: the event loop cannot be built; the window cannot be created; the surface cannot be created; no graphics adapter ("no graphics adapter: ..."); no device ("no graphics device: ..."); the surface is not supported by the adapter. On an error during creation the loop exits and the error is returned; no callback after that.

### 1.4 Fitting the window

Using the window's current monitor (else the primary one; if neither is known nothing happens): `reserve = 96 px * monitor scale` (room for a task bar or dock and the title bar). The width is limited to `monitor width - reserve / 4`, the height to `monitor height - reserve`. If that changed the size, the new inner size is requested. The window is then positioned at `x = monitor x + (monitor width - w) / 2` and `y = monitor y + (monitor height - (h + reserve / 2)) / 3` (all in physical pixels, never negative offsets) — centred horizontally, in the upper third vertically.

### 1.5 One frame

1. Skip entirely if the window's pixel size has a zero side. Reconfigure the surface if the size changed.
2. Timing: if the previous frame asked for a repaint, the interval since it is measured and smoothed (`0.9 old + 0.1 new`; the first sample is adopted). Otherwise the interval of this frame is reported as 0.
3. Clear the pending timed wake-up.
4. Collect finished backdrop measurements and GPU timings from the renderer and feed the measurements to the context.
5. `ppp` = the window's scale factor; size in points = pixel size / ppp; time = seconds since start; take all queued input events.
6. **Run the UI**: begin frame (with the events), `update`, end frame. Then, while the context reports that a re-layout is wanted, and at most 3 more times: begin frame with **no events** and the same time, `update`, end frame. If a re-layout is still wanted after that, request a repaint instead. Only the last run's draw list is rendered.
7. If accessibility is on, hand the tree of the frame to the platform adapter (only built if the adapter is active).
8. Input-method sync: when the caret rectangle reported by the frame differs from the previous one — if there is one now: enable the input method if there was none before, and set its candidate area to the rectangle (each side at least 1 pt); if there is none now: disable the input method.
9. Smooth the UI time. Upload new images, free removed ones, upload new glyphs.
10. Acquire the surface texture. "Suboptimal": use it and force a reconfigure on the next frame. "Outdated" or "lost": reconfigure, flag a redraw, abandon this frame. Anything else (timeout, occluded): abandon this frame and flag a redraw unless the window is minimised.
11. Render, notify the window system that presentation is imminent, present.
12. Update timings and peaks; write the trace line.
13. If the cursor shape requested by the frame differs from the current one, set it. Mapping: default → arrow; pointer → hand; text → I-beam; grab → arrow (no distinct shape); horizontal resize → east-west arrows; not allowed → "not allowed".
14. Remember whether the frame asked for a repaint; if so flag a redraw. Convert the frame's timed repaint request (if any) to an absolute wake-up instant.
15. Sync the title bar (1.10).

A re-run is requested by `Context::request_relayout()`, which layout containers call when they had to guess a size they did not know yet (section 3.6), which the context calls when the glyph atlas grew mid-frame (11.5), and which widgets call when input changed state that had already been drawn earlier in the same frame.

In a re-run: the frame counter advances, `dt` is 0, one-frame input (presses, releases, keys, typed text, scroll, accessibility requests) is gone, held state (pointer position, button down, modifiers, composition text) persists, and the hit-test list of the first run becomes "the previous frame" (so hover is computed from the run that just happened).

### 1.6 When frames are drawn

The window is event driven. A redraw flag is kept.

- The flag is set by: any handled window event (list in section 4.1); a wake from another thread; any accessibility event; a frame that asked for a repaint; a timed wake-up coming due; a lost or outdated surface; showing the window; and after start-up.
- When the event queue is drained: host commands are run; a due timed wake-up sets the flag; if the flag is set a redraw is requested from the window system and the loop waits for events.
- When the window system delivers the redraw request, the flag is cleared and a frame is drawn.
- With the flag clear: if backdrop measurements are still in flight, they are polled; if a result would change the picture a redraw is requested; and the loop sleeps at most 8 ms (or until the timed wake-up if sooner) before polling again. Otherwise the loop sleeps until the timed wake-up, or indefinitely if there is none.

An idle window therefore uses no CPU or GPU. An animating window draws as fast as presentation allows (vsync-limited by default).

### 1.7 Repaint requests

- `request_repaint()`: another frame as soon as possible. Must be called every frame while something animates outside the built-in springs. Cleared at the start of each frame.
- `request_repaint_after(delay)`: a frame once `delay` has passed (measured from the frame's time). Several requests in one frame: the earliest wins. Cleared at the start of each frame, so a periodic thing asks again each time it is drawn. The window sleeps in between.
- `wants_repaint()`, `repaint_deadline()` (seconds since start): read-back for hosts.
- Besides explicit requests, a repaint is requested automatically by: any spring helper still moving; the light angle moving; adaptive glass cross-fading; a morph in transit; an active drag; a drop or a cancelled drag; opening/closing a popup; an accessibility request or toggling accessibility; a click, key-click or the release of a held widget (so the app's reaction is drawn without waiting for more input); a container whose remembered size changed by more than 0.5 pt; a press whose release arrived in the same frame (the release is delivered one frame later); the glyph atlas having overflowed (it is rebuilt next frame); and more than 3 re-layout runs.

### 1.8 Hidden drawing

`Context::hidden(f)` and `Ui::hidden(f)` run UI code without showing it, to prepare a page before it is shown. Inside:

- layout, text shaping, springs and widget state work as usual (state is stored and its "last used" stamp refreshed);
- nothing is painted (shapes, text, icons, glass and blur are discarded; glyphs are not rasterised);
- nothing reacts: interaction queries return an idle response with no pointer, scroll-wheel registration returns zero, drag-over is false;
- nothing joins the tab order or the accessibility tree;
- an existing layer is not marked as used and not raised;
- requests for repaint, timed repaint and re-layout made inside are discarded: the three flags are saved on entry and restored on exit; a re-layout request is ignored outright while hidden.

Hidden sections nest (a counter). `is_hidden()` reports the state. The counter is reset at the start of every frame. The `Ui` variant still lets the hidden widgets take space in the surrounding layout.

### 1.9 Waker

`Context::waker()` returns a cheap, cloneable, thread-safe handle (or nothing when there is no window, as in headless). Calling `wake()` from any thread posts an event that sets the redraw flag. It carries no data.

### 1.10 Host commands, window show/hide, title bar

The context has a public queue of host commands, drained after every window event, whenever the event queue empties, and after start-up:

| Command | Effect |
| --- | --- |
| copy text | Put the text on the system clipboard (the clipboard connection is created on first use; failures are ignored). `Context::copy_text` queues it. |
| open URL | Only if the string starts with `http://` or `https://`: hand it to the platform's opener (Windows: the shell explorer; macOS: `open`; elsewhere: `xdg-open`). Failure logs a warning. Anything else is silently ignored. |
| close | End the event loop; `run` returns. |
| hide | Make the window invisible. The app keeps running. `Context::hide_window` queues it. |
| show | Make the window visible, un-minimise it, focus it, flag a redraw. `Context::show_window` queues it. |

Title bar: after each frame, if `title_bar_follows_theme` is on and `theme.dark` differs from what was last applied (or nothing was applied yet), the window's theme is set to dark or light. On Windows, if `title_bar_colors` is given, the title-bar background is set to the first colour (light) or second (dark), converted to 8 bits per channel, and the title text to black (light) or white (dark). The colours are only applied as part of this sync, so they have no effect when `title_bar_follows_theme` is off.

### 1.11 Frame timing information

`FrameInfo`, passed to `update` and readable from headless:

- `ui_ms`: time in UI code and draw-list building; `encode_ms`: time submitting the frame (including present); both smoothed (`0.9 old + 0.1 new`, first sample adopted).
- `interval_ms`: smoothed time between frames while animating.
- `gpu`: the renderer's frame statistics (10.12), including smoothed and last GPU time, passes, captured and redrawn pixels, quality step.
- `last`: the last frame unsmoothed (UI, encode, GPU if known, interval — 0 after an idle gap).
- `peak`: the component-wise maximum of `last` over the frames of the last 2 seconds (GPU time: the maximum of the known values).

### 1.12 Trace output

If `<PREFIX>_TRACE` names a file that can be created, one text line is appended and flushed per presented frame:

```
t=46.676 frame ui 0.21 encode 0.70 gpu 1.45 interval 16.6 ms, 3 passes, 486 kpx redrawn, 486 kpx captured, press to present 4.3 ms
```

Fields: time since start in seconds (3 decimals); UI ms (2 decimals); encode ms (2); last GPU ms (2) or `-` when unknown; interval ms (1); pass count; redrawn pixels / 1000; captured pixels / 1000 (integer division). The final clause appears only when an input event arrived since the previous frame: the kind of the **first** such event — `press`, `release`, `key`, `scroll`, `move`, or `input` for anything else — and the time from that event to presentation in ms (1 decimal). If the file cannot be created a warning is logged and tracing is off.

### 1.13 Environment variables

| Variable | Effect |
| --- | --- |
| `<PREFIX>_TRACE` | File name for the per-frame trace (1.12). Read once at start-up. |
| `<PREFIX>_FULL_REDRAW` | Set to anything but `0`: every frame is drawn in full (10.6). Read when the renderer is created. |
| `<PREFIX>_NO_HALF` | Set to anything but `0`: no half-resolution interiors (10.9). Read when the renderer is created. |

The graphics library's own environment variables for choosing a back end are honoured too.

## 2. Frame context

The context is the state of one window. Public fields: `input`, `theme`, `text` (the text engine), `time` (seconds since start, f64), `dt` (seconds, clamped to 0..1/24), `frame` (counter), `screen` (the window rectangle in points, origin (0, 0)), `pixels_per_point`, `clear_color` (default grey 0.85), `quality` (default Auto), `cursor` (reset to default each frame), `host_commands`, `ime_area` (reset to none each frame). A fresh context has the default theme and no layers.

`begin_frame(size_pt, ppp, time, events)` and `end_frame()` bracket a frame; hosts call them. They can be driven directly, without a GPU, for logic tests.

### 2.1 Ids

An id is a 64-bit hash, a comparable, orderable, hashable value type with a public inner number.

- `Id::new(source)`: hash of any hashable value.
- `id.with(source)`: a child id — hash of the parent's number followed by the source.
- The hash only has to be deterministic within one process run.
- Inside a layout region: the region has an id and a counter. Each call to "next id" increments the counter and returns `region_id.with(counter)`. `make_id(source)` returns `region_id.with(source)`. Sub-regions created by layout containers take the next automatic id as their own; `in_rect`-style containers take `region_id.with(user key)`; grid columns take `auto_id.with(column index)`.
- Identity is therefore **positional** by default: inserting or removing a widget shifts the ids (and the stored state, focus, open popups, running springs) of everything after it in the same region. Stable ids are obtained by wrapping the changing part in a container keyed by a stable value.
- Ids of layers must be unique in the window. Two top-level containers with the same id share a layer and their state.

### 2.2 Per-id typed state

A map from (id, type) to a boxed value with "last used" frame and time.

- `get::<T>(id)`: a clone of the stored value or `T::default()`; refreshes the stamp if present.
- `try_get::<T>(id)`: a clone or nothing; refreshes the stamp.
- `take::<T>(id)`: removes and returns the value (default if absent) — cheaper for large state; put it back with `set`.
- `set(id, value)`: stores, overwriting in place when a value of that type is already stored (no allocation per frame), and stamps it.
- Different types under the same id are independent slots.

Retention: every 600th frame, entries are dropped for which **both** hold: not used for 1200 frames or more, and not used for the retention time or more (default 300 s, changeable with `set_retention`). A window that draws continuously therefore still keeps the state of a page left a moment ago. The same sweep drops adaptive-glass state under the same rule, and morph records unused for 1200 frames.

### 2.3 Layers and z-order

A layer is a separate draw list with an id, an order class, a z number and a "last used" frame. `layer(id, order)` returns its index, creating it on first use.

Order classes, bottom to top: Background, Content, Bar, Window, Modal, Popup, Toast, Tooltip.

Rules:

- A new layer gets the next z (a window-wide counter), so it is on top within its class. Its slot is taken from a layer not used for more than 240 frames if there is one.
- A layer that was not used in the previous frame and is used again is raised to the top of its class ("re-appearing layers go to the front").
- The order class is updated on every call.
- On a primary-button press, the layer of the topmost thing under the pointer is raised to the top (click-to-front). Since order class sorts first, this only reorders within a class.
- At the end of the frame the layers used this frame are sorted by (order class, z, slot index) and concatenated in that order.
- Inside a hidden section an existing layer is returned without being marked used or raised.

`painter(layer, clip)` gives a painter for a layer. `background()` gives a painter on a built-in Background-class layer whose clip is the window grown by 64 pt on each side.

### 2.4 Hit testing and input routing

Every interactive rectangle registered during a frame is recorded with its id, its rectangle **cut to the clip**, its layer, its sense, and (for scroll areas) which axes it scrolls. Rectangles with no positive area after clipping are not recorded.

Hit testing happens at the **start** of the next frame, against the list of the previous frame and the layer order as it stands:

- Among recorded non-scroll rectangles containing the pointer, the winner is the one with the greatest (order class, z, registration index) — the topmost layer, and within a layer the one registered last. It becomes "hovered". Hover-only rectangles participate, which is how a panel blocks what is below it.
- For each axis separately, among recorded scroll rectangles that contain the pointer and scroll on that axis, the greatest by the same key is the candidate. It becomes the scroll target of that axis only if its layer is at or above the layer of the hovered rectangle (comparing order class and z), or nothing is hovered. So a scroll area underneath an opaque layer does not scroll, and the innermost (last registered) area on an axis wins — a horizontal row inside a vertical page takes sideways movement and leaves vertical movement to the page.
- If the pointer is outside the window there is no hover and no scroll target.

A widget first drawn this frame can therefore be hovered from the next frame on.

On a frame in which the primary button went down:

- if something is hovered and its sense is not hover-only, it becomes the **active** widget (pointer capture);
- the hovered thing's layer is raised;
- keyboard-focus-by-key is turned off, and if the hovered id is not the focused id, focus is cleared.

Then, still at frame start: Escape during a drag-and-drop cancels it (clears the drag and the capture, consumes the key); Tab is consumed and moves focus (2.7).

### 2.5 Pointer capture

At most one widget is active. It is set on press as above, by `grab(id)` (take over the current press), or by starting a drag. It is cleared at the end of any frame in which the button was released or is not down. While a widget is active no other widget reports hover. `is_active(id)` and `any_active()` query it.

### 2.6 Senses and the response

Senses: `Hover` (only hovering, but still blocks widgets below), `Click` (click reported on release over the widget), `Press` (click reported the moment the button goes down — for controls that select, like sidebar rows), `Drag` (clicks and drags).

`interact(id, rect, clip, layer, sense)` registers the rectangle for the next frame's hit test and returns a response computed from the current state:

| Field | Rule |
| --- | --- |
| `id`, `rect` | as given (the rectangle unclipped) |
| `hovered` | this id is the hovered one, and no **other** widget is active |
| `held` | this id is active and the button is down |
| `pressed` | this id is active and the button went down this frame |
| `released` | this id is active and the button went up this frame |
| `clicked` | pointer click or key click (below) |
| `double_clicked` | `pressed`, and the press is the second of a double click (4.3) |
| `secondary_clicked` | `hovered`, and the secondary button went down this frame |
| `focused` | this id has keyboard focus |
| `changed` | always false from the context; widgets set it when the value they edit changed |
| `delta` | pointer movement this frame while this id is active (including the release frame), else zero |
| `pointer` | pointer position, or none outside the window |

Pointer click: for `Click` and `Drag` — the id is active, the button went up this frame, and the widget is still hovered (releasing elsewhere cancels the click). For `Press` — the id is active and the button went down this frame. Never for `Hover`.

Key click: the id has focus **from the keyboard**, the sense is `Click` or `Press`, and Enter or Space was pressed this frame and not yet consumed (the key is not consumed by this). Or: an accessibility "click" request targets this id and the sense is not `Hover`.

Convenience accessors `clicked()`, `changed()`, `hovered()` return the fields.

A click, a key click, or the release of the active widget requests a repaint.

Inside a hidden section the response is idle (all false, no pointer) and nothing is registered.

Disabled regions (section 3.5) register the rectangle as hover-only and force `hovered` to false: a disabled widget reacts to nothing but still blocks what is below it.

Helpers: `pressed_outside(rect)` — the button went down this frame with the pointer outside the rectangle (used to dismiss popups); `pointer_or(fallback)`.

### 2.7 Keyboard focus and tab order

- At most one id has focus. `set_focus(Some(id) / None)` sets it; `shows_focus(id)` is true only when the id has focus **and** focus came from the keyboard or a screen reader (this is when a focus ring is drawn).
- A widget that can be tabbed to calls `focusable(id)` every frame it is visible. The calls of a frame, in order, are the tab order. Hidden sections do not register.
- Tab moves forward, Shift+Tab backward, through the list registered in the **previous** frame, wrapping. With no focus (or a focus not in the list) Tab goes to the first entry and Shift+Tab to the last. An empty list does nothing. Tab is always consumed.
- Moving focus by Tab marks focus as "by key" and asks for the widget to be revealed: a (id, 3 frames) request that scroll containers honour by scrolling the widget into view. The request is dropped as soon as the widget registers its rectangle (through an interaction query) in a frame, or after the 3 frames.
- A primary-button press anywhere turns "by key" off and clears focus unless the press is on the focused widget. Widgets that take focus on click call `set_focus` themselves.
- At the end of each frame, focus is cleared if the focused id neither called `focusable` nor was set with `set_focus` during that frame (a focused widget that disappears loses focus).
- Space and Enter click the keyboard-focused widget (2.6). Arrow keys and others are interpreted by widgets.

### 2.8 Popups

The context stores an open/closed flag per popup id: `popup_open(id)` (false if never set), `set_popup(id, open)`, `toggle_popup(id)`. Setting requests a repaint. Entries are never removed. Everything else about popups (placement, dismissal on outside press or Escape, animation) is widget behaviour built on this flag and on `pressed_outside`.

### 2.9 Scroll-wheel routing

`scroll_area_axes(id, rect, layer, x, y)` registers a rectangle (taken as given, no clip; nothing is registered if it has no positive area or inside a hidden section) as a scroll area on the stated axes and returns the wheel movement for it this frame: the frame's x scroll if `x` and this id is the x-axis target, the y scroll likewise. `scroll_area(id, rect, layer)` is the same with both axes. The layout-level variant cuts the rectangle to the region's clip first and returns zero in a disabled region. Routing per axis is described in 2.4. Shift turns a vertical wheel sideways before routing (4.5).

### 2.10 Drag and drop primitives

- `start_drag(source_id, payload, grab_offset, size)`: begins a drag carrying a payload of any type; makes the source the active widget; requests a repaint. One drag at a time; starting a new one replaces the old.
- `dragged_id()`: the source id while a drag is on. `dragged::<P>()`: a clone of the payload if it has type P.
- `drag_rect()`: where the dragged item is drawn — pointer position minus the grab offset, with the given size; none without a drag or pointer.
- `drag_over::<P>(rect)`: a payload of type P is being dragged and the pointer is inside the rectangle (false in hidden sections).
- `take_drop::<P>(rect)`: in the frame the button is released, if `drag_over` holds, removes and returns the payload. Only the first caller gets it. Requests a repaint.
- While a drag is on, a repaint is requested every frame. At the end of a frame in which the button was released or is up, the drag is discarded (a drop nobody took is simply cancelled). Escape cancels at the start of a frame.

The lift, the glass plate, the fly-back and reordering are widget behaviour.

### 2.11 Morph between views

`morph(key, view, rect) -> rect` moves one visual element from the view that showed it before to the view that shows it now (a thumbnail growing into a detail page). Call it every frame the element is drawn, with the same key from every view, the id of the view drawing it, and where that view places it; draw the element at the returned rectangle.

State per key: the current view, a rectangle spring, the last target, a "moving" flag, the frame last seen.

- First call (or first after 1200 frames unseen): adopt the view and rectangle; return the rectangle. (The public documentation says "20 seconds"; the rule is frames.)
- Same view, not moving: the spring is reset to the rectangle and the rectangle is returned unchanged — scrolling and layout changes follow instantly.
- Different view: record the new view and start moving from wherever the element currently is.
- While moving: if the target's centre moved since the last frame, the spring's centre value is shifted by the same amount (the element is carried along with a scrolling page rather than trailing). Then the rectangle spring steps towards the target with centre tuning (0.38, 0.86) and size tuning (0.38, 0.94), both through the reduce-motion rule. A repaint is requested. The trip ends when the spring has stopped, or when both: every edge is within 0.25 pt of the target and the speed of centre and size is at most 8 pt/s on each axis. On ending, the target rectangle itself is returned.
- `is_morphing(key)`: true while the element is in transit (for example to draw it above the rest of the page).

### 2.12 Toasts and tooltips

The context holds the list of live toasts. `toast(optional icon, text)` appends one. The toast widget code draws and ages them at the end of every frame (before the layers are sorted), on the Toast order class. Tooltips have no engine state beyond the Tooltip order class; they are a widget built on hover responses. Timings and looks are specified with the widgets.

### 2.13 Clipboard, cursor, input-method area, images

- Clipboard write: `copy_text` (host command). Clipboard read: only as a paste event (4.1); there is no polling API.
- Cursor: a public field with six shapes (default, pointer, text, grab, horizontal resize, not allowed), reset to default at the start of each frame; widgets set it while hovered; the last write of the frame wins.
- Input-method area: a public optional rectangle, reset each frame; the focused text field sets it to its caret rectangle every frame it has focus. Its presence turns the platform input method on, its absence off (1.5).
- Images: `add_image(width, height, rgba)` returns an id immediately (ids count up from 1; 0 is the built-in white pixel) and queues the upload for the end of the frame; `remove_image(id)` queues the release. Pixels are 8-bit RGBA, not premultiplied, row by row. The byte count must equal width x height x 4.
- `measure(text, size, weight)`: the size of the text laid out on one line.
- `set_tilt(vec)` (device tilt in radians; only x is used) and `add_scroll_energy(v)` (accumulates, clamped to -1..1) feed the light angle (10.8.2).

### 2.14 End of frame

In order: resolve the reveal request (2.7); draw toasts; release capture and discard the drag if the button is up; keep repainting while a drag is on; clear focus that was not confirmed; every 600th frame sweep old state (2.2); sort and concatenate the layers used this frame; publish clear colour, light direction, time, `ppp` and quality to the renderer; request a repaint if a deferred release is pending or the glyph atlas overflowed; request a re-layout if the glyph atlas grew during the frame.

## 3. Layout

### 3.1 The layout region

A layout region (public type `Ui`) hands out rectangles to widgets. Public state:

| Field | Initial value (top-level region) | Meaning |
| --- | --- | --- |
| `ctx` | | The context. |
| `layer` | given | Layer widgets are drawn on. |
| `clip` | everything | Widgets are drawn and react only inside. |
| `mask` | 0 (none) | Mask applied to everything drawn. |
| `opacity` | 1 | Opacity of everything drawn. |
| `max_rect` | given | The space the region may use. |
| `cursor` | top left of `max_rect` | Where the next widget goes. |
| `spacing` | `theme.spacing` | Gap between consecutive widgets. |
| `align` | start | Cross-axis alignment in a vertical region. |
| `enabled` | true | Widgets react; disabled ones are drawn faded. |
| `surface` | content, in the theme's darkness | What widgets are drawn on (7.2). |
| `id` | given | Seed of widget ids. |

Hidden state: the direction (vertical, or horizontal with a row height), the bounding box of everything allocated so far ("used"), the automatic id counter, and a "nothing allocated yet" flag.

A nested region inherits layer, clip, mask, opacity, spacing, align, enabled and surface from its parent and starts with its own id, fresh counter and empty "used" box at the top left of its own `max_rect`.

Top-level regions are made by widget-level containers (a plain region, a panel, a window, popups); those belong to the widget specification.

### 3.2 Allocation

`allocate(size) -> rect`:

- Gap: 0 for the first allocation of the region, `spacing` for every later one.
- Vertical region: advance the cursor down by the gap. Horizontal position by `align` using the free width `max(max_rect.width - size.x, 0)`: start = left edge, centre = left + half the free width, end = left + all of it. The rectangle is placed at that x and the cursor's y; the cursor moves down by the height.
- Horizontal region with row height `row`: advance the cursor right by the gap. The rectangle is placed at the cursor's x and vertically centred in the row: `y = max_rect.top + max((row - size.y) / 2, 0)`; the cursor moves right by the width.
- The "used" box grows to include the (unrounded) rectangle.
- The returned rectangle has every edge rounded to the nearest whole physical pixel, which keeps edges and text crisp.

There is **no wrapping and no overflow handling**: allocations past the end of `max_rect` are simply placed there (and clipped only by the clip rectangle). Only text wraps (3.7).

Related calls:

- `allocate_response(size, sense)`: allocate, take the next automatic id, and query interaction on it.
- `interact(id, rect, sense)`: interaction on any rectangle without taking space (applies the region's clip, layer and enabled state).
- `next_pos()`: where the next widget would start.
- `available_width()`, `available_height()` (never negative), `available()` (the remaining rectangle), `used()` (the "used" box), `is_horizontal()`.
- `space(amount)`: moves the cursor along the main axis and extends the "used" box; no extra gap is added and the first-allocation flag is unchanged.
- `reserve(size)`: makes the "used" box at least `size` measured from the region's top left, and moves the cursor to at least that extent on the main axis.
- `next_id()`, `make_id(source)` (2.1).
- `add(widget)`: runs a widget (anything implementing the one-method widget trait) and returns its response.

### 3.3 Containers

All containers take a closure that fills an inner region and return the closure's result.

| Container | Inner region | Space taken in the parent |
| --- | --- | --- |
| `horizontal(f)` | A row starting at the next position; children side by side, each vertically centred on the row. | the row's used size |
| `horizontal_centered(f)` | The same, with the row centred in the available width. | (available width, row height) in a vertical parent; the used size in a horizontal parent |
| `horizontal_right(f)` | The same, pushed to the right edge. | as centred |
| `vertical(width, f)` | A column of the given width. In a row parent the column is vertically centred on the row. | (width, used height) |
| `with_max_width(max, f)` | A column of width `min(available, max)`, centred horizontally (in a vertical parent). | (available width, used height) in a vertical parent, placed at the start regardless of `align`; (width, used height) in a row |
| `scope(f)`, `scope_id(id, f)` | A column as wide as the remaining space, placed like one widget. Returns also the rectangle used. `scope_id` takes a caller-chosen id so state follows the content when it moves. | the used size, placed at the start regardless of `align` |
| `grid(columns, gap, f)` | `columns` equal columns side by side with `gap` between; `f(region, index)` is called once per column. Column width `max((available - gap * (columns - 1)) / columns, 1)`. This is one row of columns, not a wrapping grid. | (total width, tallest column) |
| `padded(padding, f)` | A column inset by `padding.x` left and right and `padding.y` at the top. | (available width, used height + 2 * padding.y) |
| `in_rect(key, rect, f)` | A column in a rectangle of the caller's choice; id = region id with the key. | none |
| `in_rect_sized(key, rect, f)` | The same, also returning the size used. | none |
| `row_in_rect(key, rect, f)` | A row in a rectangle of the caller's choice, children centred on its height. | none |
| `card(f)` | A column on a rounded, nearly opaque card (3.4). | (available width, content height + 32) |
| `glass_panel(material, f)` | The same geometry on glass (3.4). | the same |

The size-memory rule (rows, `vertical`, `scope`, cards, glass panels): these need to know their own size **before** their content is laid out (to centre a row, to centre a column on a row, to draw a card background behind its content). They use the size measured in the previous frame, stored under their id:

- If no size is stored yet, zero is used and a **re-layout** of the frame is requested (1.5). The re-run finds the stored size and places things correctly, so the user never sees the guess.
- After laying out, the measured size is stored. If it differs from the stored one by more than 0.5 pt (vector length), the new size is stored and a **repaint** is requested (the next frame corrects the placement); otherwise the old value is kept (and its retention stamp refreshed).

Row details: the row's height is the remembered height; a row nested in a row is vertically centred in the outer row; inside a row the alignment is always "start"; centred and right-aligned rows compute their offset from the remembered width.

### 3.4 Cards and glass panels

Card: full available width. Background: a filled rounded rectangle with corner `Radius(20)`; colour white at alpha 0.86 on a light surface, grey 0.13 at alpha 0.88 when the surface darkness is above 0.5. Content inset: 18 pt left and right, 16 pt top and bottom (height = content + 32). The background is drawn first using last frame's height. The surface of the content stays the parent's — cards are content, not glass.

Glass panel: the same geometry with corner `Radius(24)`, painted as non-adaptive glass in the given material; the inner region's surface becomes that glass.

`glass(id, rect, corner, material, adaptive) -> surface`: builds a one-shape glass element, queries the backdrop for the id (8.6), paints it with the region's painter and returns the surface for content on it.

### 3.5 Clip, masks, opacity, enabled

- Clip: a rectangle. Nothing is drawn outside (a hard per-pixel test) and nothing reacts outside (hit rectangles are intersected with it). Nested regions inherit it; containers such as scroll areas replace it with a smaller one.
- Mask: a number referring to a mask added during the frame (0 = none). A mask is a rounded rectangle with: a corner style; an **invert** flag (paint shows outside instead of inside); and four **feather** distances (left, top, right, bottom, in points) over which paint fades from 0 at that edge of the mask rectangle to full, with a smoothstep. A mask added while another is current is **combined** with it (coverages multiply), so content that masks itself still fades at the edge of an enclosing scroll area. Chains are followed at most 8 deep. Masks affect drawing only, not hit testing. Mask numbers are valid for the frame in which they were added.
- Opacity: multiplies the alpha of everything painted through the region's painter (for glass it multiplies the presence, so glass thins rather than merely fading).
- Enabled: `add_enabled(condition, f)` runs `f` with the region disabled if the condition is false (it can only disable, never re-enable inside a disabled parent). Disabled: painting opacity is multiplied by 0.4; interaction is as described in 2.6; scroll-wheel registration returns zero; accessibility nodes are marked disabled.
- Focus ring: `focus_ring(id, rect, corner)` draws, when the id shows keyboard focus, an outline 2.5 pt wide in the accent colour at alpha 0.85 around the rectangle grown by 3.5 pt.

### 3.6 The "size had to be guessed" rule

Summarised from 1.5 and 3.3: whenever layout uses a size it does not know yet, it uses zero and asks for the frame to be run again before it is shown; the host re-runs the whole frame without input, at most 3 times, and falls back to an ordinary repaint after that. Apps trigger the same mechanism with `request_relayout()` when input changes something that was already drawn earlier in the frame.

### 3.7 Text helpers and separators

| Call | Size | Weight | Colour (from the surface) | Accessibility role |
| --- | --- | --- | --- | --- |
| `label` | `theme.body_size` | regular | text | label |
| `secondary` | `theme.body_size` | regular | secondary | label |
| `caption` | `theme.caption_size` | regular | secondary | label |
| `strong` | `theme.body_size` | semibold | text | label |
| `heading` | `theme.title_size` | bold | text | heading |
| `subheading` | 17 pt | semibold | text | label |
| `styled_text(text, style, colour)` | as given | as given | as given | label |

Behaviour: in a vertical region, a style without an explicit wrap width wraps at `max(max_rect.width, 10)`; in a row text stays on one line. The text is laid out, its size allocated, drawn at the allocated top left, and an accessibility label node is described. The returned response is idle except that `hovered` is true when the pointer is geometrically inside the rectangle (no hit test, not in hidden sections); text does not register for input and does not block what is below. Each text call consumes one automatic id.

`layout_text(text, style)` returns a shared laid-out text for custom painting.

`separator()`: in a vertical region a line 1 pt high across the available width; in a row a line 1 pt wide and `0.6 * max(row height, 20)` tall, centred on the row; filled with the surface's separator colour.

## 4. Input model

### 4.1 Events

The host converts platform events to the following events (positions in points) and queues them for the next frame. Hosts other than the window (tests, headless) inject the same events.

| Event | Produced by the window host from | Effect on the frame's input state |
| --- | --- | --- |
| pointer moved (position) | cursor movement; every touch event (position of the touch) | position updated; movement accumulated into the frame's delta (only when a previous position is known) |
| pointer left | cursor leaving the window; end of a touch | position becomes unknown — unless the button is down (a drag continues to track outside) |
| pointer down | left button press; touch start | pressed this frame, button down, double-click test (4.3), press origin recorded |
| pointer up | left button release; touch end or cancel (followed by "pointer left") | released this frame, button up — see 4.2 for the same-frame case |
| secondary down | right button press | secondary-click flag for this frame |
| scroll (vector) | wheel or touchpad | added to the frame's scroll |
| key (key) | key press (including auto-repeat) of a known key | appended to the frame's key list with the modifiers current at that moment |
| text (string) | printable text of a key press when the shortcut modifier is not held; a committed input-method string | appended to the frame's typed text |
| modifiers | modifier state change | stored |
| focus (bool) | window focus gained or lost | stored; on loss while the button is down: button up and released this frame |
| paste (string) | the paste shortcut (shortcut modifier + V): the clipboard text is read at that moment | appended to the frame's typed text (indistinguishable from typing) |
| pre-edit (string, optional byte range) | input-method composition | stored composition text and cursor/selection range; an empty string ends the composition |
| access (id, action) | a request from assistive technology | see section 13 |

Platform events that are ignored without triggering a redraw: other mouse buttons, release of the right button, key releases, input-method "enabled", and anything not listed. Events that only trigger a redraw: resize, scale-factor change, the window becoming un-occluded, system theme change. A file drop calls the app callback directly.

When the paste shortcut is pressed, a paste event is produced **instead of** the key event for `v`; if the clipboard has no text nothing is produced.

A key press may produce both a key event and a text event (Space gives key Space and text " "). Text consisting only of control characters is dropped (Enter, Tab, Backspace give no text).

### 4.2 Pointer state per frame

Fields: position (or none), delta, down, pressed, released, secondary-clicked, double-clicked, press origin, scroll, keys, typed text, modifiers, window-focused (true initially), composition text.

One-frame fields (delta, pressed, released, secondary-clicked, double-clicked, scroll, keys, typed text) are cleared at the start of each frame before the events are applied.

Same-frame press and release: if "pointer up" arrives in a frame that also saw "pointer down", the release is **deferred**: this frame reports pressed and down, a repaint is requested, and the next frame begins with released and not down. A fast click is therefore never lost and widgets always see press and release in separate frames.

A press while the pointer position is unknown uses (-1, -1) as its origin.

### 4.3 Double click

A press is the second of a double click when it comes less than 0.35 s after the previous press **and** less than 5 pt from that press's origin. After a double click the timer is reset, so a third quick press starts a new sequence (press times 0, 0.2, 0.3 s give: no, yes, no).

### 4.4 Keys and modifiers

Keys: Enter, Escape, Tab, Space, Backspace, Delete, Left, Right, Up, Down, Home, End, PageUp, PageDown, and Char(c) for character keys — the first character of the key's text, converted to ASCII lower case. Other named keys (function keys and so on) are not delivered.

Modifiers: shift, ctrl, alt, and `command` — the shortcut modifier: the Command key on macOS, Control elsewhere.

Consuming keys: `key(k)` tells whether the key was pressed this frame and not yet taken; `take_key(k)` additionally removes every occurrence so that widgets drawn later do not see it. Widgets are polled in draw order, so earlier-drawn widgets get first refusal; the context itself takes Tab (always) and Escape (only during a drag) before any widget runs. Space/Enter key-clicks do not consume the key.

### 4.5 Scroll units

Scroll is in points. A wheel reporting lines is converted at **56 pt per line**; a device reporting pixels is converted to points by the scale factor. Signs are passed through from the platform. After all events of the frame are applied: if Shift is held and the frame's horizontal scroll is exactly zero, the vertical amount is moved to the horizontal axis (and vertical becomes zero).

### 4.6 Touch

Touch is mapped onto the single pointer: every touch event first moves the pointer to the touch position; start presses; move does nothing more; end or cancel releases and then reports the pointer as having left (so hover does not stick). There is no multi-touch, no gesture recognition and no secondary action for touch.

### 4.7 Text input and composition

- Committed text arrives in the frame's typed-text string (key text, input-method commits and pastes concatenated in arrival order).
- An input-method commit is delivered as "pre-edit cleared" followed by the text.
- While composing, the composition text and its cursor range (byte offsets, optional) persist across frames until replaced or cleared; the focused text field shows it underlined at the caret.
- The input method is enabled only while a text field reports a caret rectangle (1.5).
- Typed text is not consumed by reading; the focused field is the only reader by convention.

## 5. Animation

Everything that moves runs on a damped spring, so any motion can be interrupted or retargeted at any time without a jump (position and velocity are both state).

### 5.1 Tuning

A tuning has two numbers, in the convention of Apple's SwiftUI springs:

- `response` (seconds): the period of the undamped oscillator. Smaller is faster.
- `damping`: the damping ratio. 1 is critically damped (arrives without overshoot); lower values overshoot and oscillate.

Named tunings:

| Name | response | damping | Intended use |
| --- | --- | --- | --- |
| `SNAP` | 0.22 | 1.0 | Fast, no overshoot. Colour and opacity. |
| `SMOOTH` | 0.38 | 0.86 | The default for position and size. |
| `PRESS` | 0.36 | 0.62 | Lifts, presses and stretches. |
| `BOUNCY` | 0.48 | 0.68 | A clear wobble, for menus and drops. |

Other fixed tunings used inside the engine: light angle (0.55, 1.0); adaptive darkness (0.32, 1.0); shadow boost (0.4, 1.0); morph centre (0.38, 0.86); morph size (0.38, 0.94).

### 5.2 The spring

State: `value`, `velocity` (units per second), and a hidden "started" flag.

- A spring created from a value is started and at rest at that value.
- A default-constructed spring is **not started**. Its first step jumps straight to the target (value = target, velocity 0) and reports "not moving". This guarantees that a widget seen for the first time never animates in from zero by accident.
- `set(value)` jumps to the value and stops (started, velocity 0).

One step moves the spring towards `target` by `dt` seconds using the **closed-form solution** of the damped harmonic oscillator, not numerical integration. With `x = value - target` and `v = velocity` before the step:

```
omega = 2 * pi / max(response, 0.01)
zeta  = clamp(damping, 0.05, 1)
```

Critically damped case (`zeta > 0.999`):

```
k     = v + omega * x
x(dt) = (x + k * dt) * exp(-omega * dt)
v(dt) = (v - omega * k * dt) * exp(-omega * dt)
```

Under-damped case:

```
omega_d = omega * sqrt(1 - zeta^2)
B       = (v + zeta * omega * x) / omega_d
x(dt)   = exp(-zeta * omega * dt) * ( x * cos(omega_d * dt) + B * sin(omega_d * dt) )
v(dt)   = exp(-zeta * omega * dt) * ( v * cos(omega_d * dt) - (zeta * omega * B + omega_d * x) * sin(omega_d * dt) )
```

Consequences: the result after a given total time is the same whatever the frame rate (60 steps of 1/60 s equal 240 steps of 1/240 s to within 0.001), and an arbitrarily long step cannot make it unstable (a single 5-second step lands within 1 unit of a target 100 units away). Over-damping is not available: damping above 1 behaves as 1, damping below 0.05 as 0.05, a response below 0.01 s as 0.01 s.

### 5.3 Rest rule

After each step the spring computes a bound on how far the value can still stray from the target for the whole remainder of the motion (the "reach"):

- critically damped: `reach = |x| + |v + omega * x| / (e * omega)` (the largest future excursion of the term that grows before it decays);
- under-damped: `reach = sqrt( x^2 + ((v + zeta * omega * x) / omega_d)^2 )` (the envelope amplitude of the oscillation).

If `reach < precision` the spring snaps exactly onto the target, sets velocity to 0, and reports "not moving". Otherwise it reports "moving". So the spring stops when the rest of its motion is invisible, not when its speed has died.

Precisions:

- Default (`Spring::PRECISION`): 0.002 — half a step of 8-bit colour for values in 0..1, a few thousandths of a pixel for positions in points.
- A step function with an explicit precision exists for values with large units (for example a speed in pt/s with precision 0.1).
- The reference system's widgets use 0.01 for positions and sizes in points where they care (under three hundredths of a pixel at any scale); that constant is internal.

With the default precision and 1/60 s steps from 0 to 1, each named tuning stops in fewer than 120 frames, and after stopping the free-running solution never departs from the target by 0.002 or more.

### 5.4 Compound springs

- 2D spring: two independent springs (x, y) stepped with the same tuning. Reports moving if either does. Exposes value and velocity as vectors, `set`, and the explicit-precision step.
- Rectangle spring: a 2D spring for the **centre** and a 2D spring for the **size**, stepped with separate tunings for centre and size. Its current rectangle is built from centre and size with each size component at least 1. Animating centre and size separately (with a bouncier centre) is what gives reshaping surfaces their liquid look.

### 5.5 Context helpers and frame requests

- `animate(id, target, tuning)`: loads the spring stored under the id (default-constructed if none, hence a jump to the target on first use), steps it by the frame's `dt` with the tuning passed through the reduce-motion rule, stores it back, requests a repaint if it is still moving, and returns the value.
- `animate_bool(id, on, tuning)`: the same towards 1 or 0.
- `animate_vec2(id, target, tuning)`: the same for a 2D spring; returns the spring so velocity can be read.
- A spring kept by the app itself must request repaints itself while its step reports "moving".

Timestep: `dt` is the time since the previous frame clamped to 0..1/24 s, so an idle gap never becomes one giant animation step. When a frame is run again for layout (section 1.5) the time is unchanged, so `dt` is 0 in the re-run and springs do not advance twice.

Animations never run a timer. The loop is: a spring that still moves requests a repaint; the host draws another frame as soon as it can; when no spring moves and nothing else asks, the window goes idle.

### 5.6 Reduce motion

`Context::tuning(t)` returns the tuning to actually use: unchanged normally; with `theme.reduce_motion` on it returns `(min(response, 0.25), 1.0)` — at most a quarter of a second and no overshoot. The context helpers and the morph apply it. In addition reduce-motion pins the light angle to 0. Turning off stretching of moving glass is done by widgets.

## 6. Geometry and colour

### 6.1 Vector

A 2D vector of two f32 (`x` right, `y` down); used for points and sizes. Value type, default zero. Operations: construction (function and both-components-equal constructor), the zero constant, length (hypot), normalised (zero vector for lengths of 1e-6 or less), dot product, component-wise min, max and abs, lerp, and the operators vector + vector, vector - vector, vector * scalar, vector / scalar, negation, `+=`, `-=`.

Free functions: scalar `lerp` and `smoothstep` as defined in the conventions.

### 6.2 Rectangle

Axis-aligned, stored as `min` (top left) and `max` (bottom right) in points. Default is all zeros.

- Constants: `EVERYTHING` = (-1e6, -1e6)..(1e6, 1e6), a clip that clips nothing; `NOTHING` = (1e6, 1e6)..(-1e6, -1e6), an inverted rectangle that is the identity for union.
- Constructors: from x, y, width, height; from min and size; from centre and size.
- Queries: width, height, size, centre, left, right, top, bottom.
- `contains(point)`: left and top edges inclusive, right and bottom edges **exclusive**.
- `intersects(other)`: strict overlap (touching edges do not intersect).
- `intersect(other)`: component-wise max of mins and min of maxes; the result is inverted (not "positive") when there is no overlap.
- `union(other)`: bounding box.
- `is_positive()`: width and height both greater than zero.
- `expand(a)`, `expand2(vec)`, `shrink(a)`, `shrink2(vec)`: move every side out or in; shrinking more than the size inverts the rectangle (no clamp).
- `translate(offset)`.
- `scale_from_center(sx, sy)`: scale width and height about the centre.
- `lerp(other, t)`: corner-wise.
- `snap(ppp)`: round each edge to the nearest whole physical pixel.
- `clamp_inside(outer)`: move without resizing so it lies inside `outer`; if it is larger than `outer` on an axis its top/left edge is aligned with `outer`'s.

### 6.3 Colour

Four f32 components r, g, b, a in 0..1. **Not premultiplied**, in the **sRGB encoding**. All mixing in the public API and all blending in the renderer happens directly on these encoded values, the way desktop compositors do; there is no linear-light path. The renderer premultiplies at the last moment when it writes a pixel.

Named colours (opaque unless noted):

| Name | Value |
| --- | --- |
| `TRANSPARENT` | black with alpha 0 |
| `WHITE` | #FFFFFF |
| `BLACK` | #000000 |
| `BLUE` | #0A84FF (the default accent) |
| `GREEN` | #34C759 |
| `RED` | #FF3B30 |
| `ORANGE` | #FF9500 |
| `YELLOW` | #FFCC00 |
| `PINK` | #FF2D6F |
| `PURPLE` | #AF52DE |
| `TEAL` | #30B0C7 |
| `INDIGO` | #5856D6 |

Operations: constructors from rgba, rgb, a 24-bit hex number (each byte / 255), a grey level, black with alpha, white with alpha (all usable in constants); `alpha(a)` replaces the alpha; `fade(k)` multiplies the alpha; `lerp(other, t)` on all four components (un-premultiplied); `luma()` with weights 0.299 / 0.587 / 0.114; `to_array()`; `to_hex()` (clamps, rounds each channel to 8 bits, drops alpha); `from_hsv(h, s, v)` (hue wraps modulo 1; standard six-sector conversion; opaque) and `to_hsv()` (hue 0 when the channel spread is below 1e-5, saturation 0 when the maximum is below 1e-5). HSV round-trips to the same 8-bit hex for the named colours.

### 6.4 Corner styles

A corner style resolves, for a rectangle of a given size, to a pair of radii `(rx, ry)` and an exponent `n`, which the distance field of section 10.3 turns into a superellipse corner `(x/rx)^n + (y/ry)^n = 1`. Let `half = min(width, height) / 2`.

| Style | Radii | Exponent | Look |
| --- | --- | --- | --- |
| `Circular(r)` | `min(r, half)` on both axes | 2 | An ordinary circular arc. |
| `Radius(r)` (a bare number converts to this) | see below | 2 to 2.83 | A continuous-curvature corner that looks like a circular corner of radius r. |
| `Capsule` | see below | 2 to 2.18 | Fully rounded ends, slightly squared off. |
| `Stretched { base, power }` | see below | `power` | A capsule of size `base` stretched per axis to the rectangle. |

`Radius(r)`: a superellipse of extent `1.35 r` and exponent 2.83 touches a circle of radius r on the diagonal, so it reads as "radius r" but its curvature ramps up from the straight edge. It needs more room than a circle; when the rectangle is too small the shape blends back to a plain circle:

```
want = 1.35 * r
room = clamp( max(half - r, 0) / max(want - r, 0.01), 0, 1 )
rx = ry = max( lerp( min(r, half), want, room ), 0.01 )
n       = lerp( 2, 2.83, room )
```

So with at least `1.35 r` of half-thickness available the corner is the full continuous curve; with exactly `r` it is a true circle (a pill).

`Capsule`:

```
k       = clamp( max(w, h) / max(min(w, h), 0.1) - 1, 0, 0.3 ) / 0.3
(rx,ry) = lerp( (half, half), min( 1.16 * (half, half), (w/2, h/2) ), k )
n       = lerp( 2, 2.18, k )
```

A square (aspect 1) is an exact circle. From aspect 1.3 upwards the curve is extended 16 % along the long side (it cannot exceed half the side) and the exponent is 2.18, which flattens the ends slightly.

`Stretched { base, power }`: resolve `Capsule` for the size `base`, then scale `rx` by `width / max(base.x, 0.1)` and `ry` by `height / max(base.y, 0.1)`; the exponent is `power` as given. A power above 2 squares the shoulders. It is used for shapes that squash and stretch while keeping the character of their rest shape.

In all cases the renderer finally clamps radii to at most the half-extents and at least 0.001 px.

## 7. Theme

The theme is a plain, cloneable, comparable struct held by the context (`ctx.theme`). The app may change any field at any time (in set-up or in the middle of a frame); changes apply to whatever is drawn afterwards.

### 7.1 Fields

| Field | Default | Effect |
| --- | --- | --- |
| `dark` | false | Dark appearance of content: the default surface of a new layout region is "content, dark"; default text and background colour helpers switch (below); non-adaptive glass uses its dark range; adaptive glass uses the dark-theme thresholds (8.6). With the host option on, the native title bar follows it. |
| `accent` | BLUE (#0A84FF) | Prominent buttons, selections, links and the focus ring. |
| `glass_tint` | 0.35 | 0 clearest glass, 1 fully tinted. Acts on every painted glass according to the material's response (8.5). Widgets also read it to decide how clear lifted lenses are and how milky the lifted tab-bar selection is (internally: 1 under reduce-transparency, otherwise `0.75 * clamp(glass_tint, 0, 1)`; and "how far past the default", 1 under reduce-transparency, otherwise `clamp((glass_tint - 0.35) / 0.65, 0, 1)`). |
| `adaptive` | true | Lets glass that asks for it switch between light and dark with its backdrop (8.6). Off: all glass follows `dark`. |
| `reduce_transparency` | false | Makes glass nearly opaque: +12 pt blur and the range pulled 90 % towards a solid sheet, scaled by the material's response (8.5). |
| `reduce_motion` | false | Springs become at most 0.25 s and critically damped (5.6); the light angle stays at rest. Widgets also stop stretching. |
| `increase_contrast` | false | Dark edge of glass +0.5, capped 0.9, for glass with a rim (8.5). Widgets may strengthen outlines further. |
| `regular` | REGULAR | Material of controls and bars. |
| `clear` | CLEAR | Material of clear buttons over media. |
| `thick` | THICK | Material of menus, sheets, windows and panels. |
| `lens` | LENS | Material of a lifted slider, switch or segment thumb. |
| `blob` | BLOB | Material of the lifted tab-bar selection. |
| `blob_labels` | BLOB_LABELS | Material that bends the tab labels under the lifted selection. |
| `control_height` | 36 pt | Height of buttons and fields. |
| `spacing` | 10 pt | Default gap between widgets; copied into each new top-level layout region. |
| `body_size` | 14 pt | Body font size. |
| `caption_size` | 12 pt | Caption font size. |
| `title_size` | 24 pt | Heading font size. |

Constant: the default glass tint, 0.35.

Helpers: text colour on the window background — grey 0.97 when dark, grey 0.04 when light; window background colour — grey 0.07 when dark, grey 0.95 when light. (The context's clear colour is separate: it defaults to grey 0.85 and does not follow the theme; an app that wants the themed background sets it.)

The three global settings that affect painting (`glass_tint`, `reduce_transparency`, `increase_contrast`) are sampled **once at the start of each frame**; changing them mid-frame affects glass from the next frame on. `dark`, `adaptive`, `accent`, the materials and sizes are read at the moment of use.

### 7.2 Surfaces

A surface says what a widget is drawn on, and decides label and fill colours. Two kinds: content (with a boolean dark flag) and glass (with a darkness from 0 to 1). `darkness()` is 0 or 1 for content and the stored value for glass; `is_glass()` tells the kinds apart.

All colours are a blend between a light-surface value and a dark-surface value by the darkness `d`:

| Colour | On light (d = 0) | On dark (d = 1) | Use |
| --- | --- | --- | --- |
| text | grey 0.04 | grey 0.99 | primary text |
| secondary | black, alpha 0.52 | white, alpha 0.62 | less important text |
| tertiary | black, alpha 0.30 | white, alpha 0.36 | hints, disabled text |
| fill | black, alpha 0.085 | white, alpha 0.13 | tracks, wells, hovered rows |
| strong fill | black, alpha 0.15 | white, alpha 0.22 | selections, switches that are off |
| separator | black, alpha 0.10 | white, alpha 0.14 | hairlines |
| thumb | white | grey 0.96 | a thumb at rest |

The blend is the plain four-channel colour lerp, so at intermediate darkness (glass in the middle of switching) the translucent colours pass through a mid grey at intermediate alpha.

How a region knows its surface: a new top-level layout region starts with "content" in the theme's darkness; every nested region inherits its parent's; a container that paints glass sets the surface of its inner region to the glass surface returned by the backdrop query (so labels follow the glass, not the theme). Cards do not change the surface.

## 8. Material

A material is a plain value type holding every optical parameter of a glass element. All lengths are in points. It is `Copy`, comparable, and can be built in a constant context from a preset with field overrides.

### 8.1 Fields and what they do

| Field | Type | Visible effect | Useful range |
| --- | --- | --- | --- |
| `refraction` | f32 | How far (pt) the curved edge displaces the backdrop lookup towards the middle of the element, at the very rim. | 0 and up; presets use 17 to 34 |
| `depth` | f32 | Width (pt) of the curved edge zone, measured inwards from the outline. The displacement falls from full at the rim to zero at this depth. | > 0 (values below 0.1 are treated as 0.1 when scaling) |
| `outer_refraction` | f32 | Displacement in the opposite direction (outwards), in a thin ring right at the outline; pulls in content from outside the shape. | 0 to about 6 |
| `outer_depth` | f32 | Width (pt) of that outer ring. | > 0 |
| `pinch` | f32 | Outward displacement in a wide zone further in, like the raised shoulder of a drop. 0 disables it. | 0 to about 6 |
| `pinch_width` | f32 | Width (pt) of the pinch zone. | > 0 |
| `sideways` | f32 | 0: main bend acts equally in all directions. 1: the main bend acts only where the outline normal is horizontal, and the pinch only where it is vertical. | 0 to 1 |
| `dispersion` | f32 | Colour separation at the edge as a fraction of the bend (red displaced more, blue less). | 0 to about 1.2 |
| `corner_dispersion` | f32 | 0: colours separate evenly around the outline. 1: only in the corners, with the colour order alternating from corner to corner. | 0 to 1 |
| `blur` | f32 | Blur radius (pt) of the backdrop seen through the body. | 0 and up |
| `magnify` | f32 | Magnification of the backdrop about the element centre. 1 is real size. | > 0.05 |
| `light_range` | (f32, f32) | (darkest, brightest): the output range the backdrop brightness is squeezed into when the glass is in its light appearance. | each 0 to 1 |
| `dark_range` | (f32, f32) | Same for the dark appearance. | each 0 to 1 |
| `saturation` | f32 | Saturation multiplier of the backdrop (1 unchanged). | 0 and up |
| `rim` | f32 | Strength of the bright specular edge. | 0 to 1 |
| `rim_width` | f32 | Width (pt) of the bright edge. | about 0.6 to 1 |
| `rim_base` | f32 | Fraction of the rim visible all the way round regardless of light direction. | 0 to 1 |
| `dark_edge` | f32 | Strength of the thin dark line just inside the outline. Also weakens the rim on the side facing the light and adds a small contact shadow. | 0 to 0.9 (capped) |
| `light_spill` | f32 | Light from the wider surroundings mixed onto the edge. | 0 to about 0.3 |
| `inner_glow` | f32 | Whitening of the side facing away from the light; also feeds a halo on that side of the rim. | 0 to about 0.25 |
| `inner_shadow` | f32 | Darkening of the side facing the light. | 0 to about 0.1 |
| `shadow` | f32 | Opacity of the drop shadow. Final opacity is capped at 0.6. | 0 to 0.6 |
| `shadow_radius` | f32 | Softness (pt) of the drop shadow. | 0 and up |
| `shadow_y` | f32 | Downward offset (pt) of the drop shadow. | any |
| `shadow_tint` | f32 | How much of the colour of the light that passed through the glass the shadow carries; 0 is a neutral (black) shadow. | 0 to 1 |
| `tint` | optional colour | Coloured glass. The colour's alpha is the strength. Absent by default. | |
| `tint_follow` | f32 | 0: the tint is a flat fill. 1: the tint's brightness follows the backdrop behind it. Also gates whether the global tint setting applies to tinted glass (only when > 0.5). | 0 to 1 |
| `glass_tint_response` | f32 | How much the theme's global glass-tint setting and reduce-transparency change this material. 0 keeps the glass exactly as authored. | 0 to 1 |
| `liquidity` | f32 | How liquid the glass feels in motion, 0 rigid to 1. The engine does not use it; moving widgets (thumbs, the tab-bar selection) read it to decide how far they stretch and how long they wobble. | 0 to 1 |

### 8.2 Presets (full values after inheritance)

Each later preset is defined as an earlier one with overrides; the table shows the resolved numbers.

| Field | REGULAR | CLEAR | THICK | LENS | BLOB | BLOB_LABELS | `blur(r)` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| refraction | 17 | 24 | 34 | 20 | 24 | 23 | 0 |
| depth | 13 | 18 | 26 | 9.4 | 8 | 16 | 0.1 |
| outer_refraction | 3 | 4 | 4 | 6 | 0 | 0 | 0 |
| outer_depth | 4 | 4 | 5 | 1.6 | 2 | 2 | 0.1 |
| pinch | 0 | 0 | 0 | 0 | 6 | 0 | 0 |
| pinch_width | 20 | 20 | 20 | 20 | 26 | 26 | 20 |
| sideways | 0 | 0 | 0 | 0 | 0 | 0.5 | 0 |
| dispersion | 0.10 | 0.20 | 0.10 | 0.17 | 1.2 | 0.18 | 0 |
| corner_dispersion | 0 | 0 | 0 | 0 | 0.3 | 0 | 0 |
| blur | 4.2 | 0.5 | 11 | 0 | 0 | 0 | r |
| magnify | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| light_range | (0.62, 1.0) | (0.10, 1.0) | (0.68, 1.0) | (0.15, 1.0) | (0, 1) | (0, 1) | (0, 1) |
| dark_range | (0.06, 0.52) | (0.04, 0.92) | (0.09, 0.44) | (0.06, 1.0) | (0, 1) | (0, 1) | (0, 1) |
| saturation | 1.45 | 1.25 | 1.6 | 1.06 | 1.05 | 1.0 | 1 |
| rim | 0.75 | 0.85 | 0.75 | 1.0 | 0.55 | 0.55 | 0 |
| rim_width | 0.8 | 0.8 | 0.8 | 0.75 | 0.6 | 0.6 | 0.8 |
| rim_base | 0.34 | 0.34 | 0.34 | 0.06 | 0.12 | 0.12 | 0 |
| dark_edge | 0.22 | 0.22 | 0.22 | 0.92 | 0 | 0 | 0 |
| light_spill | 0.18 | 0.18 | 0.26 | 0 | 0 | 0 | 0 |
| inner_glow | 0.16 | 0.12 | 0.10 | 0.20 | 0.05 | 0 | 0 |
| inner_shadow | 0.05 | 0.07 | 0.05 | 0.09 | 0 | 0 | 0 |
| shadow | 0.16 | 0.16 | 0.26 | 0.17 | 0.13 | 0 | 0 |
| shadow_radius | 16 | 16 | 34 | 9 | 11 | 11 | 0 |
| shadow_y | 6 | 6 | 14 | 5 | 5 | 5 | 0 |
| shadow_tint | 0.35 | 0.35 | 0.35 | 0.95 | 0.2 | 0.2 | 0 |
| tint | none | none | none | none | none | none | none |
| tint_follow | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| glass_tint_response | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| liquidity | 0.5 | 0.5 | 0.5 | 0.5 | 0.5 | 0.5 | 0.5 |

Intended use of each preset:

- REGULAR: controls and bars; readable over any content.
- CLEAR: controls over photos and video; stays transparent.
- THICK: menus, sheets, windows, panels; thicker edge, deeper shadow, softer light.
- LENS: what a slider, switch or segment thumb turns into while held. Never milky (`glass_tint_response` 0).
- BLOB: the lifted selection of a tab bar; a clear blob with strong rainbow fringes in the corners.
- BLOB_LABELS: a second, shadowless pass under BLOB that only bends the tab labels.
- `blur(radius)`: a function, not a constant. Glass that only blurs: no bend, no edge, no light, no shadow, no tint, and unaffected by the global tint setting.

Inheritance chain, for reference: CLEAR, THICK, LENS and `blur` derive from REGULAR; BLOB from LENS; BLOB_LABELS from BLOB.

### 8.3 Operations on a material

- `tinted(colour)`: returns the material with `tint` set. Alpha is the strength.
- `scaled(k)`: returns a material that looks the same on an element k times as large. Multiplies by k: `refraction`, `depth`, `outer_refraction`, `outer_depth`, `pinch`, `pinch_width`, `shadow_radius`, `shadow_y`. Multiplies `rim_width` by `sqrt(max(k, 1))` (the rim never gets thinner when scaling down). Everything else is unchanged.
- `lerp(other, t)`: every numeric field (including both components of the two ranges, `tint_follow`, `glass_tint_response`, `liquidity`) is linearly interpolated. `tint`: none + none stays none; two colours are colour-lerped (all four channels); a colour on one side only gives that colour with its alpha multiplied by `(1 - t)` (when it is on the start side) or `t` (on the end side).

### 8.4 A glass element

A glass element (public type `Glass`) is what the painter draws. Fields and defaults:

| Field | Default | Meaning |
| --- | --- | --- |
| `shapes` | one shape | A list of shapes (rectangle, corner style, optional per-shape tint). Shapes of one element that come close fuse. |
| `material` | given | The material. |
| `fuse` | 12 pt | Smooth-union radius between the shapes of this element. |
| `presence` | 1 | How formed the element is, 0 (absent) to 1. Scales the optics, not only opacity, so glass appears by "thickening". Builder clamps to 0..1. |
| `darkness` | 0 | 0 uses the material's light range and dark labels, 1 the dark range and light labels. Builder clamps to 0..1. |
| `shadow_boost` | 0 | Extra shadow over busy backdrops, 0..1 (set from the backdrop measurement). |
| `brightness` | 0 | Even whitening of the body, used as press feedback. |
| `light_bend` | 0 | Extra rotation of the light direction for this element, radians. |
| `glow` | none | Press light: a position (pt) and a strength 0..1. The builder drops strengths of 0.001 or less and caps the strength at 1. |
| measurement key | none (not public) | When set (by `Context::prepare_glass`), the renderer measures the backdrop behind the element's first shape and reports it under this key. |

`bounds()` is the union of the shape rectangles (an "inverted" empty rectangle when there are no shapes).

### 8.5 From material to draw parameters (how theme settings modify a material)

When a glass element is painted, the painter converts the material to per-element draw parameters. This is where the global settings act. The right-hand column of the table at the end of this subsection names the symbol each result has in the optical model of section 10.8. Let:

- `T = clamp(theme.glass_tint, 0, 1)` and `T0 = 0.35` (the default setting, for which presets are tuned).
- `R = material.glass_tint_response`.
- `frost = max((T - T0) / (1 - T0), 0) * R` — how far the setting is on the tinted side.
- `clear = max((T0 - T) / T0, 0) * R` — how far the setting is on the clear side.
- `solid_ui = R` when `theme.reduce_transparency` is on, else 0.
- `P = glass.presence * painter opacity` (the painter's opacity includes the 0.4 factor of disabled regions).
- `D = glass.darkness`.

The element is skipped entirely when the painter is hidden, when `presence <= 0.001`, when it has no shapes, or when painter opacity `<= 0.001`.

Per shape: each side of the shape's size is raised to at least 0.5 pt; the corner style is resolved to radii and exponent (section 6); the shape's tint is the per-shape tint, else the material tint, else none. A shape whose tint has zero alpha is given the RGB of the material tint (or white when the material has none) with alpha 0, so that a tint-less shape fused to a tinted neighbour does not drag the blend towards black.

Size limit of the bevel: let `m` be the smallest half-side over all shapes (pt). `k = min(0.98 * m / max(depth, 0.1), 1)`. So the curved zone can never be wider than 98 % of the element's half-thickness, and the bend shrinks with it but never below 35 % of the authored amount (see the table).

Brightness range:

1. `lo = lerp(light_range.0, dark_range.0, D)`, `hi = lerp(light_range.1, dark_range.1, D)`.
2. `solid = max(0.9 * solid_ui, 0.72 * frost)`.
3. Only if the material has no tint: `lo = lo * (1 - 0.05 * clear)` and `hi = lerp(hi, 1, 0.25 * clear)` (the clear side of the setting widens the range a little).
4. Only if the material has no tint, or `tint_follow > 0.5`: `lo = lerp(lo, lerp(0.97, 0.13, D), solid)` and `hi = lerp(hi, lerp(1.0, 0.18, D), solid)`. That is, fully tinted light glass tends to a near-white sheet (0.97..1.0), fully tinted dark glass to a near-black one (0.13..0.18).

Blur: `blur_pt = blur * (1 + 1.5 * frost) * (1 - 0.62 * clear) + 12 * solid_ui`.

Resulting draw parameters (lengths are converted from points to pixels by multiplying with `ppp` unless stated):

| Draw parameter | Value | Symbol in 10.8 |
| --- | --- | --- |
| main bend amount | `refraction * max(k, 0.35) * P` | `A_in` |
| main bend width | `depth * k` | `W_in` |
| outer ring amount | `outer_refraction * k * P` | `A_out` |
| outer ring width | `outer_depth * k` | `W_out` |
| pinch amount | `pinch * k * P` | `A_p` |
| pinch width | `pinch_width * k` | `W_p` |
| sideways | unchanged | `psi` |
| dispersion | unchanged | `chi` |
| corner dispersion | unchanged | `kappa` |
| blur radius | `blur_pt * ppp * sqrt(P)` | `beta` |
| magnification | `lerp(1, magnify, P)` | `M` |
| opacity | `P` | `P` |
| darkness | `D` | `D` |
| range floor / ceiling | `lo`, `hi` from above | `F_lo`, `F_hi` |
| saturation | unchanged | `S` |
| rim strength | `min(rim * lerp(1, 0.72, D), 1)` (28 % weaker on dark glass) | `rho` |
| rim width | `rim_width * max(ppp, 1)` px | `w_r` |
| rim base | unchanged | `rho_0` |
| dark edge | `min(dark_edge + c, 0.9)`, `c = 0.5` when `theme.increase_contrast` is on and `rim > 0`, else 0 | `E` |
| light spill | `light_spill * P` | `L_s` |
| inner glow | `inner_glow * lerp(1, 0.6, D)` | `G_in` |
| inner shadow | unchanged | `H_in` |
| brightness | unchanged | `b` |
| light bend | unchanged | `theta` |
| shadow opacity | `min(shadow * (1 + shadow_boost), 0.6) * P` | `a_s` |
| shadow radius, offset | unchanged | `R_s`, `y_s` |
| shadow tint | unchanged | `t_s` |
| tint follow | unchanged | `phi` |
| fuse radius | unchanged | `k_f` |
| origin | centre of `bounds()` | `o` |
| glow position | given position, or the origin | `p_g` |
| glow strength | `strength * P` (0 without a glow) | `g` |
| glow radius | `clamp(max(bounds width, bounds height) / 2, 22, 70)` pt | `R_g` |
| drawn rectangle | `bounds()` expanded by `2 * shadow_radius + abs(shadow_y) + 3 + 0.3 * fuse` pt, later cut by the clip | |

The glow radius rule means the press light covers a small control entirely and stays a spot on a large surface.

Summary of what each global setting does to glass:

| Setting | Effect on a material with response R |
| --- | --- |
| `glass_tint` below 0.35 | Blur reduced by up to 62 %; untinted glass: floor of the range lowered by up to 5 %, ceiling moved up to 25 % of the way to 1. |
| `glass_tint` above 0.35 | Blur increased by up to 150 %; range pulled up to 72 % of the way towards the solid sheet values. |
| `reduce_transparency` | Adds 12 pt of blur and pulls the range 90 % of the way to the solid sheet values (combined with the tint setting by taking the larger pull). |
| `increase_contrast` | Dark edge +0.5 (capped at 0.9) on any glass that has a rim. |
| `dark` / adaptive darkness | Chooses between `light_range` and `dark_range`; weakens rim, inner glow, light spill, edge band and the soft part of the rim as listed in section 10. |

### 8.6 Adaptive light/dark and shadow boost

Purpose: a small glass element over dark content turns into dark glass with light labels and vice versa, and glass over busy content gets a stronger shadow.

API contract (`Context::backdrop(id, adaptive)` and `Context::prepare_glass(id, &mut glass, adaptive)`): called once per frame per glass element, returns `darkness` (0..1) and `shadow_boost` (0..1). `prepare_glass` additionally writes both into the element and attaches the id as the measurement key. The returned value converts to a surface (`Surface::Glass { dark: darkness }`) from which content drawn on the glass picks its colours.

Measurement (GPU side, section 10.14): for each keyed element whose backdrop was re-captured this frame, the renderer samples an 8 x 8 grid over the bounding rectangle of the element's **first** shape, in the backdrop captured for that element's pass (i.e. everything drawn below it, not the glass itself), and computes the mean luma and the standard deviation of luma. Results arrive one or two frames later.

Per-id state: last mean, last deviation, a "known" flag, a boolean "is dark", one spring for darkness and one for shadow boost, plus last-used frame and time.

- Initial state on first use: mean 0.9 in a light theme and 0.1 in a dark theme, deviation 0, not known, "is dark" equal to the theme's `dark`. Both springs are un-started, so their first step jumps to the target without animating.
- If the caller passes `adaptive = false`, or `theme.adaptive` is false: "is dark" simply follows `theme.dark` every frame.
- Otherwise, once a measurement is known, hysteresis applies:

| Theme | Light glass turns dark when mean is | Dark glass turns light when mean is |
| --- | --- | --- |
| light (`dark = false`) | below 0.30 | above 0.44 |
| dark (`dark = true`) | below 0.62 | above 0.78 |

  Between the two thresholds the current state is kept. In a dark theme glass is therefore dark over anything but really bright content, and the other way round.
- Each call steps the darkness spring towards 1 or 0 with response 0.32 s, damping 1.0, and the shadow-boost spring towards `min(4 * deviation, 1)` with response 0.4 s, damping 1.0. These tunings are used as they are (not altered by reduce-motion). Both outputs are clamped to 0..1. While either spring moves a repaint is requested.
- When the **first** measurement for an id arrives, and `theme.adaptive` is on, and the id was used within the last 4 frames, the darkness spring is reset to its un-started state so that the element adopts the measured appearance without a visible cross-fade.
- A measurement counts as "changed" (the host schedules a redraw for it when the window is otherwise idle) when it is the first for that id, or the mean moved by more than 0.012, or the deviation by more than 0.02.
- Measurements for ids the context does not know are ignored.
- State of ids not used for a while is dropped under the same rule as widget state (section 2.2).

### 8.7 Press glow and brightness

Two independent press feedbacks exist on a glass element: an even whitening (`brightness`) and a spot of light at the touch position (`glow`). Their formulas are in section 10.8.12 and 10.8.13. Which widgets set these, and with what strength over time, is a widget concern.

### 8.8 Liquidity

A number from 0 to 1 on the material, 0.5 in every preset. Nothing in the engine reads it. Contract for widget authors: higher values make moving glass stretch more with acceleration and wobble longer before settling; thumbs read it from the theme's lens material and the tab bar from the theme's blob material.

## 9. Painter and draw list

### 9.1 The painter

A painter draws into one layer. It is obtained from a layout region (inheriting that region's layer, clip, mask and opacity — the opacity already multiplied by 0.4 in a disabled region) or from the context for a given layer and clip (mask none, opacity 1). Public state: `layer`, `clip`, `mask`, `opacity`. All positions and sizes passed to it are in points; the painter converts to pixels with `ppp` as it records.

Every primitive records: its geometry, its colour(s) with alpha multiplied by the painter's opacity, the painter's clip rectangle, and the painter's mask number. A painter created inside a hidden section records nothing (except that adding a mask still registers the mask).

### 9.2 Ordering guarantees

- Within a layer, primitives appear in the order they were painted, glass included. Glass refracts everything painted before it on its own layer and everything on lower layers; things painted after it on the same layer are on top of it.
- Layers are stacked by (order class, z) (2.3).
- The renderer may move a primitive to an earlier pass only when that cannot change the picture (10.5).
- Consecutive non-glass primitives are batched; a batch uses one image, and primitives that do not sample an image join any batch.

### 9.3 Culling at record time

- A shape whose colours both have alpha 0 or less is dropped.
- A shape whose rectangle, grown by its stroke width and (for rounded rectangles) 2.5 times its softness, lies entirely outside its clip is dropped.
- Text entirely outside the clip (with a margin of 1.5 times the scaled font size) is dropped before rasterising; individual glyphs outside that margin are skipped.
- An icon whose square does not intersect the clip is dropped.
- Text whose colour alpha times opacity is 0.002 or less is dropped.

### 9.4 Primitives

All rounded-rectangle primitives take a corner style (section 6.4; a bare number means `Radius`), resolved against the rectangle's size, and share the distance field and anti-aliasing of section 10.3. `s` below is the signed distance in px.

| Primitive | Parameters | Coverage / colour |
| --- | --- | --- |
| `fill` | rect, corner, colour | coverage `cov(s)`; flat colour |
| `gradient` | rect, corner, start colour, end colour, direction (in the rectangle's own 0..1 coordinates; (0, 1) is top to bottom) | coverage `cov(s)`; colour = lerp(start, end, t) with `t = clamp(dot((p - rect.min) / rect.size, direction), 0, 1)`; interpolation on un-premultiplied sRGB values |
| `stroke` | rect, corner, width, colour | a band of the given width (px = `max(width * ppp, 0.75)`) lying **inside** the outline: covered where `-width <= s <= 0`, anti-aliased on both sides. (The public documentation says "centred on its edge"; the behaviour is inset.) |
| `shadow` | rect, corner, softness, colour | coverage `1 / (1 + exp(s / (0.42 * softness_px)))`: a logistic fall-off, 0.5 on the outline; the drawn quad extends `2.5 * softness + 1` px beyond the rectangle. Softness 0 is a plain fill. |
| `line` | from, to, width, colour | a capsule: distance to the segment minus the half width (px = `max(0.5 * width * ppp, 0.35)`), anti-aliased; round ends |
| `arc` | centre, radius, width, start angle, sweep, start colour, end colour | a ring segment with round caps. Angles in radians, measured clockwise on screen from the +x axis. Sweep is clamped to 0..2 pi. The **outer** edge of the stroke is at `radius`; the centre line at `radius - width / 2`. Colour runs linearly with angle from start to end colour; the round cap before the start keeps the start colour, the cap after the end the end colour. |
| `image` | rect, corner, image id, uv rectangle (0..1 on both axes), tint | rounded-rectangle coverage; texel = bilinear/trilinear sample at an explicit mip level `max(log2(largest ratio of source texels to destination pixels), 0)`; colour = texel rgb x tint rgb, alpha = texel alpha x tint alpha |
| `text` | position (top left), laid-out text, colour | see 9.5 |
| `text_scaled` | position, laid-out text, colour, scale, origin | see 9.5 |
| `text_centered` | rect, laid-out text, colour, scale | the text centred in the rectangle, scaled about the rectangle's centre |
| `icon` | centre, size, icon, colour | see section 12 |
| `glass` | a glass element | section 8.5 and 10.8 |
| `blur` | rect, corner, radius | blurs what is already painted under the rectangle, on this layer and below: a glass element with the `blur(radius)` material, painted at opacity 1 regardless of the painter's opacity. A radius under 0.5 pt does nothing. |

Final colour of every non-glass primitive: `alpha = colour alpha * coverage * clip test * mask coverage`; the pixel written is `(rgb * alpha, alpha)`, blended source-over.

Images uploaded by the app are not premultiplied. Their mip levels are made on the CPU by repeated 2 x 2 box averaging of the 8-bit channels (rounded to nearest, each dimension halved down to 1), on the un-premultiplied values.

### 9.5 Text and scaled text

- Each glyph of the laid-out text becomes a small textured quad. Glyph coverage comes from the single-channel atlas and is multiplied by the colour; colour glyphs (emoji) come from the colour atlas and ignore the colour's rgb but honour its alpha.
- At rest (scale 1): glyphs are rasterised at `font size * ppp`. Each glyph's baseline y is rounded to a whole pixel; x keeps its sub-pixel position (11.4).
- Scaled (`|scale - 1| > 0.001`): the wanted pixel size `font size * ppp * scale` is rounded to the nearest half pixel (at least 1 px) for rasterising, and the remaining factor is applied to the quads, so text stays sharp while a control grows or shrinks and the glyph cache stays small. Each glyph moves away from the **same snapped rest position** about the origin, so when the scale returns to 1 the text lands exactly where it rests, without a sub-pixel hop.

### 9.6 Masks

`add_mask(rect, corner, invert, feather) -> number` registers a mask for the frame, combined with the painter's current mask, and returns its number (numbers start at 1). `with_mask(number, f)` runs a closure with that mask current and restores the previous one. Coverage of one mask at a pixel: `cov(s)` of its rounded rectangle (or one minus it when inverted), multiplied for each edge with a non-zero feather by `smoothstep(0, 1, distance into the rectangle from that edge / feather)`. Coverage of a chain: the product along the parents.

### 9.7 Background layer

`Context::background()` returns a painter on the lowest order class whose clip is the window grown by 64 pt. The clear colour is behind everything. Glass with nothing behind it shows a flat sheet of the clear colour.

## 10. Glass rendering pipeline

This section describes the renderer as a graphics model. All distances in this section are physical pixels unless marked pt.

### 10.1 Overview

1. UI code produces, per layer, an ordered list of draw items: ordinary shapes (rounded rectangles, glyphs, images, lines, arcs) and glass elements.
2. Layers are concatenated bottom to top into one command list.
3. The renderer splits the command list into **passes**. Pass 0 holds content with nothing below it. A glass element is placed in a pass later than everything under its body. Before a pass that contains glass is drawn, the part of the scene that this glass looks through is copied ("captured") into a separate backdrop texture and reduced into a chain of progressively smaller, blurrier levels. The glass of that pass samples this backdrop. Because the capture includes all earlier passes, glass refracts everything below it, including other glass.
4. The scene texture persists between frames. Each frame is compared with the previous one on a tile grid; only the bounding rectangle of what changed is redrawn, and glass whose input did not change keeps the backdrop it captured earlier.
5. Finally the scene is copied to the window surface with a dither.

### 10.2 GPU objects and formats

| Object | Format | Size | Notes |
| --- | --- | --- | --- |
| Scene | 10-bit RGB + 2-bit alpha, unsigned normalised | window size in px, each side rounded **up** to a multiple of 32 | One level. Persistent across frames. Only colour is written (alpha channel writes are masked off). |
| Backdrop, one per pass that has glass | same as scene | same as scene | 6 mip levels (level 0 full size ... level 5 at 1/32). Created the first time a pass index has glass, then kept. |
| Half-resolution target | 16-bit float RGBA | half the scene size on each axis | Shared by all passes. Needs a real alpha channel. |
| Glyph atlas | 8-bit single channel | 2048 x 2048, may double once to 4096 x 4096 | Coverage. |
| Colour-glyph atlas | 8-bit RGBA | 1024 x 1024 | Stored premultiplied. |
| Images | 8-bit RGBA, not premultiplied | as uploaded | Full mip chain. Id 0 is a built-in 1 x 1 white pixel. |
| Window surface | first available of 8-bit BGRA / 8-bit RGBA (non-sRGB variants), else the surface's first format | window size | Headless target: 8-bit RGBA. |

Margin beyond the window: the scene texture is only larger than the window by the rounding to 32 px (0 to 31 px on the right and bottom). Pixel (0, 0) of the window is texel (0, 0). Vertex positions are mapped to clip space using the **padded** texture size. All backdrop lookups made by glass clamp their sample position to the visible window (`0.5 .. window size - 0.5` px), so glass at the window border sees the edge pixels repeated, not the padding. (The public guide tells apps to extend their wallpaper 64 pt beyond the window and the background painter's clip is the window grown by 64 pt; neither is required by the renderer as written.)

Blending for everything drawn into the scene: premultiplied alpha, "source over" (`out = src + dst * (1 - src_alpha)`). No depth buffer, no multisampling; all anti-aliasing is analytic from signed distances.

One sampler is used for everything: linear magnification, minification and mip filtering, clamp to edge.

Surface presentation: present mode is "automatic vsync" when the vsync option is on, otherwise "automatic no-vsync". Desired maximum frame latency is 1. Every frame ends with one full-surface draw that copies the scene texel-for-texel (integer fetch, no filtering) to the surface, adding an ordered-noise dither of amplitude half a step of 8 bits: `n = fract(52.9829189 * fract(x * 0.06711056 + y * 0.00583715)) - 0.5`, output `rgb + n / 255`, alpha 1 (x, y are the pixel's window coordinates at its centre). This copy always covers the whole surface, also in frames where nothing in the scene was redrawn. The dither breaks up banding when the 10-bit scene is written to an 8-bit surface.

Colour space: no conversion at any stage. Values are sRGB-encoded numbers, blended, blurred and tone-mapped as they are, and written to a non-sRGB surface format.

GPU set-up: the graphics instance enables the primary native back ends (Vulkan, Metal, DirectX 12) and honours the graphics library's own environment overrides; validation/debug flags are off in release builds. The adapter is requested with low-power preference when the `low_power` option is on (the default; always on for headless), high-performance otherwise, compatible with the window surface. The device requests the timestamp-query feature only if the adapter has it, default limits adjusted to the adapter's maximum texture resolution, and a "prefer low memory use" hint.

### 10.3 Shape geometry: the distance field

Every rounded rectangle (fills, strokes, shadows, images, masks and glass shapes) is the same primitive: a rectangle with half-extents `h = (hx, hy)`, corner radii `r = (rx, ry)` and a corner exponent `n` (section 6 derives `r` and `n` from a corner style). `r` is clamped per axis to at most `h` and at least 0.001.

For a point `v` relative to the rectangle's centre, let `q = (|v.x|, |v.y|) - (h - r)`.

Corner region (`q.x > 0` and `q.y > 0`): with `u = q / r` (component-wise),

```
N(u)  = (u.x^n + u.y^n)^(1/n)                  superellipse norm; N = 1 on the outline
grad  = ( u.x^(n-1), u.y^(n-1) ) * N^(1-n) / r   gradient of N with respect to position
s     = (N - 1) / |grad|                        first-order signed distance
n_hat = sign(v) * grad / |grad|                 outward unit normal (signs of v restored per axis)
```

What it models: the corner outline is the superellipse `(x/rx)^n + (y/ry)^n = 1` instead of a circular arc. With n = 2 this is an ellipse (a circle when rx = ry); with n above 2 the curvature rises gradually from the straight edge instead of jumping, the "continuous corner" look. The distance is not the exact Euclidean distance but the level-set value divided by its gradient length, which is accurate near the outline, where it matters for anti-aliasing and for the bevel.

Elsewhere (edge and interior region): `s = max(q.x - r.x, q.y - r.y)`, and the normal is the axis of the larger term, with the sign of `v` on that axis.

`s` is negative inside and positive outside.

Anti-aliasing: coverage of a pixel whose centre is at signed distance s is

```
cov(s) = smoothstep(+0.72, -0.72, s)
```

a ramp 1.44 px wide centred on the outline (0.5 at s = 0, 1 at s <= -0.72, 0 at s >= +0.72). It is deliberately a little wider than one pixel, which hides stair-steps on nearly straight edges. The same function is used for every edge in the system.

### 10.4 Fusing the shapes of one element

What it models: drops of liquid that merge when they come close.

The shapes of a glass element are combined with a polynomial smooth minimum of radius `k_f` (the fuse distance in px, at least 0.001). Start with the first shape's distance `s`, normal, tint (RGBA) and half-thickness `H` (the smaller half-extent of that shape). Fold in each further shape, whose own values are `s2`, normal2, tint2, H2:

```
t = clamp( 0.5 + 0.5 * (s2 - s) / k_f , 0, 1 )
s = lerp(s2, s, t) - k_f * t * (1 - t)
(normal, tint, H) = lerp( (normal2, tint2, H2), (normal, tint, H), t )
```

and renormalise the normal after the last shape. Where the two distances differ by more than `k_f`, `t` is 0 or 1 and the nearer shape wins unchanged. Where they are equal, `t = 0.5` and the surface bulges outwards by `k_f / 4`, forming the neck. Tints blend across the neck with the same weight. The shadow uses the distance of the same union (without normal and tint).

### 10.5 Pass planning

Goal: as few passes as possible while (a) keeping draw order wherever two things overlap and (b) putting each glass element after everything it must see.

Data: a grid of 8 x 8 px cells over the padded scene. Each cell stores two small integers: A = (highest pass that has drawn into the cell) + 1, and S = the highest pass whose glass casts a shadow over the cell. Both start at 0.

Commands are visited in draw order.

Ordinary shape:
1. Its extent is its rectangle grown by `2.5 * softness + stroke + 1` px, intersected with its clip and the scene. Empty extent: the shape is dropped.
2. Over the cells under the extent take the maxima of A and S. Its pass is `max(A - 1 (not below 0), S)`: the same pass as the topmost thing already there (it will be drawn after it within that pass), but not before a glass whose shadow lies there.
3. Set A to pass + 1 on those cells.
4. Append it to that pass. Consecutive shapes of a pass that use the same image binding form one instanced draw.

Glass element:
1. Body = union of its shape rectangles. B = body grown by 1 px, intersected with the element's clip and the scene. Drawn rectangle = its draw bounds intersected the same way. If either is empty the element is dropped (off-screen glass costs nothing).
2. Over the cells under B take the maxima of A and S. Its pass is `max(A, S, 1)`, capped at 63: strictly after the topmost content under its body, and never pass 0.
3. Shadow footprint = body grown by `0.55 * R_s`, its bottom extended by `y_s`, clipped; set S to at least this pass on those cells. (Shapes drawn later over the visible part of the shadow therefore land in this pass or later, on top of the shadow.)
4. Set A to pass + 1 on the cells under B.
5. Record for the element: the drawn rectangle, the rectangle it **reads** from the backdrop (B grown by its reach, clipped to the scene), the deepest blur level it needs, and the first blur level it needs (below).

Consequences that must hold (they are covered by the reference system's tests):

- Two glass elements that do not overlap share a pass and a backdrop.
- Glass stacked on glass gets a later pass (2 elements stacked: 3 passes in total).
- A label drawn after a glass, over it, is in the same pass as the glass and drawn after it.
- A shape drawn between two stacked glasses is seen (refracted) by the upper one.
- Alternating "track, glass thumb, track, glass thumb" side by side needs only 2 passes: later tracks move to pass 0.
- Glass entirely outside the window is not planned at all.

Limits: at most 64 passes (pass indices 0..63); deeper stacks collapse into the last pass. The number of passes equals 1 + the deepest stack of overlapping glass (counting shadows as described).

Reach and blur level of a glass element (symbols of 10.8; `half_B` = half the smaller side of B):

- `r = beta`; if `L_s > 0`, `r = max(r, 14 * ppp)`; if it has a shadow and `t_s > 0`, `r = max(r, max(1.6 * half_B, 10 * ppp))`; if `E > 0`, `r = max(r, max(0.85 * half_B, 6 * ppp))`. (These are the radii of the soft reads in 10.8.)
- deepest level = `ceil(log2(1 + 0.75 * r))`; if the element is measured, at least `min(ceil(log2(longer side of B / 8)), 4)`; clamped to 0..5.
- `bend = (A_out + A_in + 1.6 * A_p) * (1 + |chi|)`: the furthest the lens can move a lookup.
- `reach = 4 * 2^level + 0.8 * W_in + bend + 6 * ppp`. The first term is four texels of the deepest level: the blur chain reads slightly beyond a capture's edge.

First level: 0 (needs the sharp copy) when `0.45 * beta < 1.5` px, i.e. blur under about 3.3 px; also 0 when the element is measured and the longer side of its measurement rectangle is under 16 px; otherwise 1 (the sharp level is never read, so it need not be copied).

### 10.6 Damage tracking (partial redraw)

Grid: 32 x 32 px tiles over the padded scene. Each tile carries a 64-bit running hash of everything drawn onto it this frame, folded in pass order and draw order (any order-sensitive mix is fine).

Item hashes:
- Mask: hash of its parameters chained with the hash of its parent mask.
- Shape: hash of all its draw parameters (rectangle, colours, radii, clip, kind, ...), seeded with its mask hash and its image id. It is folded into the tiles under its clipped extent.
- Glass "look": hash of all its draw parameters and of its shapes, seeded with its mask hash. Folded into the tiles under its drawn rectangle.

Global hash: clear colour, light direction and `ppp`. Time is **not** part of any hash.

Per glass element an **input key** is formed when its pass is reached: (its look, a hash of the tiles under its read rectangle as they stand after all earlier passes, its pass index). The list of keys in plan order is kept for the next frame.

A glass element must **re-read** (re-capture) its backdrop when any of:
- the frame is invalid (see below);
- its key differs from the key at the same position in the previous frame's list;
- its read rectangle intersects the drawn rectangle of a glass element of an earlier pass that itself re-reads this frame (that glass may look different, and its changed pixels are not visible in the tile hashes).

The redraw area is one rectangle: the bounding box of every tile whose hash differs from the previous frame, united with the read and drawn rectangles of every glass that re-reads, grown outwards to multiples of 32 px and clipped to the scene. If nothing differs and no glass re-reads, the area is empty: no scene pass runs, only the final copy to the surface, and the statistics report 0 passes, 0 shapes and 0 redrawn pixels.

Note that the area is a single bounding box: two small changes in opposite corners redraw the rectangle spanning both.

The frame is **invalid** (drawn in full, every glass re-reads) on: the first frame; a change of the scene size or tile-grid size; a change of the global hash; creation of a new backdrop texture for a pass index that had none; the glyph atlases having been emptied; a change of quality step (manual or automatic) or a switch to automatic quality; toggling half-resolution interiors; and always when full redraw is forced (`<PREFIX>_FULL_REDRAW` set to anything but `0`, or the headless switch).

Drawing a partial frame:
- All scene passes are scissored to the redraw area.
- If the area is the whole scene, pass 0 starts by clearing to the clear colour (alpha 1). Otherwise pass 0 starts with one opaque rectangle in the clear colour covering the area grown by 4 px.
- Every item of every pass is still submitted; the scissor discards what lies outside. Glass whose visible rectangle (bounds, clip, area) is empty is skipped.
- Glass that is redrawn but does not re-read samples the backdrop it captured in an earlier frame.

Required equivalence: a partial frame must match a full redraw pixel for pixel.

### 10.7 Backdrop capture, blur chain and filter weights

For each pass with glass, in order, before that pass is drawn:

1. Capture rectangles. For every glass of the pass that re-reads: its read rectangle intersected with the redraw area, tagged with `min(first level, deepest level)`. A new rectangle is merged with every existing one of the pass that it touches when that one is grown by 32 px (repeat until nothing more merges); the merged rectangle is the union and its tag the minimum. Glass far apart therefore gets separate captures; neighbours share one.
2. Each capture rectangle is grown outwards to multiples of 32 px and clipped to the scene.
3. A capture tagged 0 is copied from the scene to level 0 of the pass's backdrop (a plain texture-to-texture copy). A capture tagged 1 is not copied.
4. For level L = 1 up to the deepest level needed by any re-reading glass of the pass: one render pass into level L, in which each capture rectangle (coordinates divided by `2^L`, at least 1 texel) is filled by the reduction filter reading level L-1 — except that at L = 1 a capture tagged 1 reads the **scene texture itself** instead of backdrop level 0.
5. If the pass has measured glass that re-reads, the measurement compute step runs now (10.14).

`captured_px` in the frame statistics is the sum over captures of the copied area; a capture tagged 1 counts a quarter of its area.

Reduction filter (level L-1 to level L). With `c0` the bilinear sample of the source at the destination texel's centre and `c1..c4` bilinear samples offset by one **source** texel diagonally, (+-1, +-1):

```
out = ( 4 * c0 + c1 + c2 + c3 + c4 ) / 8
```

Because each destination texel centre lies on a corner shared by four source texels, every bilinear tap is the mean of a 2 x 2 block. The effective footprint is 4 x 4 source texels: the inner 2 x 2 texels weigh 5/32 each and the twelve around them 1/32 each (sum 1). It is a small, cheap low-pass that does not shimmer when content moves.

Blur level selection. A blur radius `r` (px) is mapped to a fractional level

```
lod(r) = clamp( log2(1 + 0.75 * r), 0, 5 )
```

Sampled values: r = 0.35 gives 0.34; r = 1.33 gives 1.0; r = 4 gives 2.0; r = 9.3 gives 3.0; r = 20 gives 4.0; r = 41.3 gives 5.0 (the maximum; larger radii blur no further).

Sharp-to-blurred lookup `B(x, r)` of the backdrop at pixel position `x` (first clamped to the visible window) with radius `r`:

- `r < 0.35`: one bilinear sample of level 0.
- otherwise, with `l0 = floor(lod)` and `f = lod - l0`:
  - if `f < 0.02`: the bicubic sample of level `l0`;
  - else `lerp(low, bicubic(level min(l0 + 1, 5)), f)`, where `low` is the bicubic sample of level `l0`, except when `l0 = 0`, where `low` is the plain bilinear sample of level 0 (so slightly blurred glass stays crisp).
- At quality step "low": one trilinear sample at `lod`.

Soft lookup `Bw(x, r)`, used for the wide, low-frequency reads (shadow colour, light spill, body colour of the dark line): one bicubic sample at level `round(lod(r))` (one trilinear sample at "low").

Bicubic sample: the uniform cubic B-spline reconstruction of a mip level. For the fractional texel position `f` on each axis the four weights are

```
w0 = (1 - f)^3 / 6
w1 = (4 - 6 f^2 + 3 f^3) / 6
w3 = f^3 / 6
w2 = 1 - w0 - w1 - w3
```

and the 16-texel sum is evaluated with 4 bilinear taps by the standard trick of merging each pair of neighbouring weights into one tap placed at their weighted centre (`(w0 + w1)` at offset `-1 + w1 / (w0 + w1)` and `(w2 + w3)` at offset `+1 + w3 / (w2 + w3)` from the base texel, per axis). The B-spline is smoothing (it never rings), which is what makes up-scaled low mip levels look like a real blur rather than blocky texels.

### 10.8 The optical model of glass

This subsection is the complete mathematics of how a glass pixel gets its colour, organised by optical effect. It is evaluated independently for every pixel covered by the element's drawn rectangle.

#### 10.8.1 Symbols

Per-element parameters (how each is derived from the material is in section 8.5):

| Symbol | Meaning | Unit | Range |
| --- | --- | --- | --- |
| `P` | presence x opacity of the element | - | 0..1 |
| `D` | darkness (0 light glass, 1 dark glass) | - | 0..1 |
| `A_in`, `W_in` | amount and width of the main inward bend | px | >= 0 |
| `A_out`, `W_out` | amount and width of the thin outward ring at the outline | px | >= 0 |
| `A_p`, `W_p` | amount and width of the pinch | px | >= 0 |
| `psi` | sideways factor | - | 0..1 |
| `chi` | dispersion | fraction of bend | 0..~1.2 |
| `kappa` | corner dispersion | - | 0..1 |
| `beta` | blur radius of the body | px | >= 0 |
| `M` | magnification | - | > 0.05 |
| `o` | origin: centre of the element | px | |
| `F_lo`, `F_hi` | floor and ceiling of the brightness range | - | 0..1 |
| `S` | saturation | - | >= 0 |
| `T`, `T_a` | fused tint colour and its alpha | - | 0..1 |
| `phi` | tint follow | - | 0..1 |
| `rho`, `w_r`, `rho_0` | rim strength, rim width, rim base | -, px, - | |
| `E` | dark edge | - | 0..0.9 |
| `L_s` | light spill | - | 0..~0.3 |
| `G_in`, `H_in` | inner glow, inner shadow | - | 0..1 |
| `b` | brightness | - | 0..1 |
| `theta` | light bend | rad | |
| `a_s`, `R_s`, `y_s`, `t_s` | shadow opacity, radius, downward offset, tint | -, px, px, - | |
| `g`, `p_g`, `R_g` | press-glow strength, position, radius | -, px, px | |
| `k_f` | fuse radius | px | |

Per-pixel quantities:

| Symbol | Meaning |
| --- | --- |
| `x_p` | position of the pixel (px) |
| `s` | fused signed distance at the pixel (10.3, 10.4); negative inside |
| `n_hat` | outward unit normal of the fused outline nearest the pixel |
| `H` | fused half-thickness of the element at the pixel (px) |
| `z = max(-s, 0)` | depth below the outline (px) |
| `C = cov(s)` | edge coverage (10.3) |
| `l_hat` | unit vector towards the light for this element |
| `near`, `far` | how much the nearest edge faces towards / away from the light, each 0..1 |
| `c` | the working RGB colour |

Frame-wide: `ppp`; the quality step (0 full, 1 reduced, 2 low); the global light direction.

#### 10.8.2 Light direction

What it models: one virtual light, above the screen, shared by all glass, so highlights agree across the interface.

The global light is the unit vector `(sin a, -cos a)` with light angle `a` (0 at rest, i.e. pointing to the top of the screen). For each element it is rotated by `theta`:

```
l_hat = rotate( (sin a, -cos a), theta )
near  = max(  dot(n_hat, l_hat), 0 )
far   = max( -dot(n_hat, l_hat), 0 )
```

The light angle follows a spring (response 0.55 s, damping 1) towards `tilt.x + 0.22 * scroll_energy`. Scroll energy is an app/widget-fed quantity in -1..1 that is multiplied by `exp(-9 * dt)` each frame. With reduce-motion the target is 0. While the spring moves, frames are requested, and because the light direction is part of the global hash those frames are full redraws.

#### 10.8.3 Bevel profile and displacement (refraction)

What it models: the glass is flat in the middle and curves down to its outline like a quarter-round edge. A ray through the curved part is bent towards the middle, so pixels near the edge show the backdrop from further inside — compressed, and mirrored right at the rim. A thin ring at the very outline bends the other way and pulls in light from outside the shape; an optional wide "pinch" zone further in also bends outwards, like the raised shoulder of a water drop.

Bevel profile, for a normalised depth `t`:

```
bevel(t) = 1 - sqrt( 1 - (1 - clamp(t, 0, 1))^2 )
```

It is 1 at the outline (t = 0), falls steeply, and reaches 0 with zero slope at t = 1. Sampled values: bevel(0) = 1, bevel(0.1) = 0.564, bevel(0.25) = 0.339, bevel(0.5) = 0.134, bevel(0.75) = 0.032, bevel(1) = 0. This is the slope profile of a circular-arc edge.

Directional factor: `sigma = n_hat.x^4`. It is 1 where the outline faces left or right, 0 where it faces up or down, and 0.25 on a diagonal.

Displacement of the backdrop lookup along the outward normal, at depth `z`, for a colour offset `w` (w = 0 for the reference lookup; see dispersion):

```
wide(w)  = clamp( 1 + 1.5 * w, 0.4, 3 )

d(z, w)  =   A_out * bevel( z / max(W_out, 0.5) )
           - A_in  * lerp(1, sigma, psi) * bevel( z / max(W_in * wide(w), 0.5) )
           + A_p * (1 + 0.3 * w) * lerp(1, 1 - sigma, psi) * sin^2( pi * clamp(z / max(W_p, 1), 0, 1) )
```

(the last term only when `A_p > 0`). Positive `d` moves the lookup outwards, negative inwards. With `psi = 0` the bend is the same all round; with `psi = 1` the main bend acts only on the left and right flanks and the pinch only on the top and bottom.

Magnification and lookup position:

```
base = o + (x_p - o) / max(M, 0.05)
look(w) = base + n_hat * d(z, w)
```

Footprint — how many backdrop pixels one screen pixel spans along the normal, used to detect the compressed zone near the rim:

```
foot = | 1 - d(z + 0.5, 0) + d(max(z - 0.5, 0), 0) |
```

Local blur — the rim of real glass is clearer than its body:

```
beta_z = beta * lerp( 0.45, 1, smoothstep(0, max(W_in, 1), z) )
```

#### 10.8.4 Dispersion (colour fringes)

What it models: red light bends more than blue, so the bent zone separates colours. On the side of the element away from the light, where light leaves the body, the order of the colours flips and the effect is weaker. Optionally the separation is concentrated in the corners, alternating from corner to corner.

```
even    = lerp( 1, -0.55, smoothstep(0, 0.5, far) )
e       = chi * even * (1 - kappa)                 even dispersion around the outline
corner  = 2 * chi * n_hat.x * n_hat.y * kappa      corner dispersion; zero on straight edges,
                                                   opposite sign in neighbouring corners
spread  = | d(z, 0) * e |  +  4 * |corner| * [ z <= max(W_p, W_in) ]
```

`spread` estimates the separation in pixels; dispersion is only computed where it exceeds 0.35 px.

Three ways of reading the backdrop, chosen per pixel:

1. **Spectral supersampling** — used when `beta_z < 3`, and (`spread > 0.35` or `foot > 1.3`), and the quality step is below "low". It both produces a continuous rainbow and anti-aliases the strongly compressed rim. N = 16 samples when `|corner| > 0.1`, otherwise N = 8. For sample i = 0..N-1:

   ```
   t_i   = (i + 0.5) / N                      position in the spectrum, 0 red ... 1 blue
   hue_i = 1 - 2 * t_i                        +1 red ... -1 blue
   j_i   = ((5 i + 2) mod N + 0.5) / N - 0.5  sub-pixel depth offset in -0.5..0.5, visited in a
                                              different order from t_i so that colour and
                                              position are decorrelated
   k_i   = d( max(z + j_i, 0), corner * hue_i ) * (1 + e * hue_i) - j_i
   s_i   = B( base + n_hat * k_i , r_ss )
   W_i   = max( 1 - 1.9 * | t_i - (0, 0.5, 1) | , 0 )   per-channel weights for (R, G, B)
   c     = sum(s_i * W_i) / sum(W_i)                    per channel
   ```

   with lookup radius `r_ss = max( beta_z if beta_z >= 1.2 else 0 , min(0.09 * foot, 2) )`. The weights are three overlapping triangles: red peaks at the first sample, green in the middle, blue at the last, each reaching zero 0.526 of the spectrum away.

2. **Three-tap dispersion** — otherwise, when `spread > 0.35` and the quality step is below "low". First `beta_z` is raised to `max(beta_z, min(0.4 * (foot - 1), 6))` (extra blur stands in for supersampling where the lens compresses). Then with `d0 = d(z, 0)`:

   ```
   c.r = B( base + n_hat * d0 * (1 + e), beta_z ).r
   c.g = B( base + n_hat * d0,           beta_z ).g
   c.b = B( base + n_hat * d0 * (1 - e), beta_z ).b
   ```

3. **Single lookup** — otherwise: the same raise of `beta_z`, then `c = B( base + n_hat * d0, beta_z )`.

#### 10.8.5 Light spill

What it models: light from the wider surroundings scattering into the edge of the glass, so the edge picks up the colour of what is next to the element.

Only when `L_s > 0` and the quality step is below "low":

```
m_spill = L_s * (1 - 0.5 * D) * exp( -z / max(0.8 * W_in, 1) )
if m_spill > 0.008:
    c = lerp( c, sat( Bw( x_p + n_hat * (0.8 * W_in + 6 * ppp), 14 * ppp ), 1.5 ), m_spill )
```

The read point lies outside the element (beyond the outline by most of the bevel width plus 6 pt), the read is very soft (14 pt radius), and its saturation is raised by half. The effect is strongest at the outline and decays into the body; it is halved on dark glass.

#### 10.8.6 Saturation and brightness range compression

What it models: the "vibrancy" of the material and the legibility guarantee. Whatever is behind the glass, its brightness is squeezed into a fixed window — near white for light glass, near black for dark glass — so labels on top keep their contrast.

```
c    = sat( c, lerp(1, S, P) )
Y    = luma(c)                      remembered for the tint
lo   = P * F_lo
hi   = lerp(1, F_hi, P)
c    = lo + c * (hi - lo)           per channel
```

At `P = 0` this is the identity; the compression fades in as the element forms. With the REGULAR preset on light glass (0.62..1.0) black behind the glass becomes 0.62 grey and white stays white.

#### 10.8.7 Tint

What it models: coloured glass that keeps its hue but still shows a hint of the brightness behind it.

```
m_t   = T_a * P
toned = T * (0.86 + 0.26 * Y) + 0.05 * Y
c     = lerp( c, lerp(T, toned, phi), m_t )
```

With `phi = 0` the tint is a flat colour; with `phi = 1` it runs from 86 % of the tint over black to 112 % plus a 5 % lift over white.

#### 10.8.8 Directional body light (inner shadow and inner glow)

What it models: the thickness of the glass. The side of the body near the light source is slightly shaded; the opposite side receives the light focused through the body and glows.

```
body = max( min(0.95 * H, 34 * ppp), 1 )
q    = 1 - smoothstep(0, body, z)             1 at the outline, 0 at depth `body`
c    = c * ( 1 - H_in * q^2 * near * P )
c    = lerp( c, white, G_in * q^2 * far * P )
```

The effect reaches across the whole of a small control and at most 34 pt into a large panel.

#### 10.8.9 Dark line

What it models: at the very rim rays turn the most, so a hairline just inside the outline shows a dense, saturated version of the colour of the whole body behind it. It gives small lenses their crisp, inked edge.

```
m_line = exp( -( max(-s - 0.18 * ppp, 0) / max(0.40 * ppp, 0.7) )^2 )
if m_line > 0.01 and E > 0:
    x_b    = lerp( x_p - n_hat * H , o , 0.8 )                 a point near the middle of the body
    c_body = sat( Bw( x_b, max(0.85 * H, 6 * ppp) ), 10 )
    c      = lerp( c, 0.5 * c_body, E * m_line * P * (1 - 0.92 * smoothstep(0.1, 0.8, far)) )
```

The line is a Gaussian about 0.4 pt wide whose peak sits 0.18 pt inside the outline (it is at full strength from there outwards, where the coverage cuts it off). It almost vanishes (8 % left) on the side facing away from the light.

#### 10.8.10 Edge band

What it models: the surface curving away at the end of the glass, read as the body turning rather than a drawn outline.

```
w_b  = max( min(0.55 * W_in, 0.5 * H), 2 * ppp )
band = 1 - smoothstep(0, w_b, z)
c    = lerp( c, grey(D), band^2 * lerp(0.05, 0, D) * P )
```

On light glass (D = 0) the rim is up to 5 % darker (mixed towards black); the strength falls linearly to nothing on dark glass.

#### 10.8.11 Specular rim

What it models: the bright edge where the bevel catches the light — a fine line that fades softly into the body, strongest facing the light and on the opposite side where light exits, plus a soft halo on the exit side.

```
w      = max(w_r, 0.9)
line   = exp( -( (-s - 0.55 * w) / (0.68 * w) )^2 )            fine line centred 0.55 w inside
soft   = exp( -max(-s, 0) / (3.2 * w) )                         slow fall-off into the body
prof   = 0.55 * line + 0.45 * soft * (1 - 0.5 * D)              cross-section profile
dir    = (1 - 0.9 * E) * near^1.6 + far^1.2                     where around the outline it shows
key    = rho_0 + (1 - rho_0) * min(dir, 1)
halo   = exp( -z / max(2 * ppp, 0.8) ) * min(2.4 * G_in, 0.6) * smoothstep(0, 0.5, far)
c_rim  = lerp( white, min(1.5 * sat(c, 1.4) + 0.15, 1), 0.25 )  mostly white, a quarter body colour
m_rim  = clamp( rho * (key * prof + dir * halo), 0, 1 ) * P
c      = lerp( c, c_rim, m_rim )
```

`rho_0` is the part of the rim that shows all the way round. A strong dark line (`E`) suppresses the rim on the side facing the light, leaving the highlight mainly on the far side. The soft part is halved on dark glass.

#### 10.8.12 Brightness

```
c = lerp( c, white, b * P )
```

An even lift of the whole body, used as press feedback.

#### 10.8.13 Press glow

What it models: light under a finger pressing the glass; it spreads through the body from the touch and catches the rim nearby.

Only when `g > 0.001`:

```
u   = (x_p - p_g) / max(R_g, 1)
m   = g * exp( -1.6 * |u|^2 )
c   = lerp( c, white, clamp( m * lerp(0.42, 0.30, D) + 0.6 * m * prof, 0, 1 ) * P )
```

`prof` is the rim cross-section of 10.8.11. At the touch point the body is lifted 42 % towards white on light glass and 30 % on dark glass at full strength; at one glow radius away the lift is a fifth of that.

#### 10.8.14 Drop shadow and coloured shadow

What it models: the glass floats above the content and casts a soft shadow displaced downwards; because the body is transparent, the shadow carries the colour of the light that passed through it (a caustic tint) rather than being pure grey. A thin contact shadow hugs the outline of glass that has a dark line.

Evaluated only where the body does not fully cover the pixel (`C < 1`) and `a_s > 0.001`:

```
s_sh    = fused distance at the point  x_p - (0, y_s)
soft    = 1 / ( 1 + exp( s_sh / (0.38 * R_s) ) )                 logistic fall-off
contact = exp( -max(s, 0) / (1.2 * ppp) ) * min(E, 0.3) * 0.30
A_sh    = clamp( a_s * soft + contact * P, 0, 1 )
```

`soft` is 0.5 on the (offset) outline, 0.93 at `R_s` inside and 0.07 at `R_s` outside.

Shadow colour: black, unless `t_s > 0`, `A_sh > 0.004` and the quality step is below "low", when

```
x_c   = lerp( x_p - n_hat * (max(s, 0) + 0.95 * H) , o , 0.55 )   a point inside the body
c_c   = sat( Bw( x_c, max(1.6 * H, 10 * ppp) ), 2.4 )
c_sh  = min( 1.05 * c_c^2, 1 ) * t_s                              per channel
```

Squaring deepens the colour so the shadow stays darker than the light that made it. The shadow's premultiplied output is `(c_sh * A_sh, A_sh)`.

#### 10.8.15 Composition order and colour space

Order of operations for one pixel:

1. distance field, normal, coverage (10.3, 10.4);
2. shadow (10.8.14), if the pixel is not fully covered;
3. if `C > 0`: lens lookup with dispersion (10.8.3, 10.8.4), light spill, saturation and range compression, tint, body light, dark line, edge band, rim, brightness, press glow — in exactly that order, each acting on the result of the one before;
4. body alpha: `alpha = C * smoothstep(0, 0.25, P)`. The body becomes fully opaque once `P` reaches 0.25; before that the element fades in while its optics grow with `P`;
5. output (premultiplied) `= ( clamp(c, 0, 1) * alpha , alpha ) + shadow * (1 - alpha)`;
6. multiply by the mask coverage and by the clip test (a hard rectangle test, inclusive of the clip's edges);
7. blend over the scene with premultiplied "source over".

Inside the outline the glass therefore fully replaces what is below it (it has already read it from the backdrop); outside it only the shadow is laid over the scene.

Colour space: all of the above operates directly on sRGB-encoded values in 0..1. No step converts to linear light.

#### 10.8.16 Table of constants

| Constant | Value | Where |
| --- | --- | --- |
| anti-aliasing half-width | 0.72 px | coverage |
| minimum corner radius | 0.001 px | distance field |
| minimum bevel widths | 0.5 px (main, outer), 1 px (pinch) | displacement |
| colour widening of the main bend | 1.5 per unit offset, limited to 0.4..3 | displacement |
| pinch colour gain | 0.3 per unit offset | displacement |
| minimum magnification | 0.05 | lookup |
| rim clarity | 0.45 of the blur at the outline | local blur |
| far-side dispersion | -0.55, reached at far = 0.5 | dispersion |
| corner weight in spread | 4 | dispersion |
| dispersion threshold | 0.35 px | mode choice |
| footprint threshold | 1.3 | mode choice |
| blur limit for supersampling | 3 px | mode choice |
| samples | 8, or 16 when corner term > 0.1 | supersampling |
| sample permutation | (5 i + 2) mod N | supersampling |
| channel weight slope | 1.9 | supersampling |
| supersample radius | blur if >= 1.2 px else 0; at least min(0.09 foot, 2) | supersampling |
| compensation blur | min(0.4 (foot - 1), 6) px | other modes |
| spill: dark factor, decay, offset, radius, saturation, threshold | 0.5, 0.8 W_in, 0.8 W_in + 6 pt, 14 pt, 1.5, 0.008 | light spill |
| tint: gain, slope, lift | 0.86, 0.26, 0.05 | tint |
| body depth | min(0.95 H, 34 pt), at least 1 px | body light |
| dark line: offset, width, floor, read radius, saturation, colour factor, far suppression | 0.18 pt, 0.40 pt, 0.7 px, max(0.85 H, 6 pt), 10, 0.5, 0.92 over far 0.1..0.8, mix 0.8 to origin | dark line |
| edge band: width, strength | max(min(0.55 W_in, 0.5 H), 2 pt), 0.05 | edge band |
| rim: min width, line centre, line width, soft length, mix, dark factor | 0.9 px, 0.55 w, 0.68 w, 3.2 w, 0.55 / 0.45, 0.5 | rim |
| rim direction: near exponent, far exponent, dark-edge suppression | 1.6, 1.2, 0.9 | rim |
| rim halo: length, gain, cap, onset | max(2 pt, 0.8 px), 2.4, 0.6, far 0..0.5 | rim |
| rim colour: saturation, gain, lift, body share | 1.4, 1.5, 0.15, 0.25 | rim |
| glow: falloff, light lift, dark lift, rim share, threshold | 1.6, 0.42, 0.30, 0.6, 0.001 | press glow |
| shadow: softness scale, threshold | 0.38 R_s, 0.001 | shadow |
| contact shadow: length, cap, gain | 1.2 pt, 0.3, 0.30 | shadow |
| shadow colour: inset, radius, mix to origin, saturation, gain, threshold | 0.95 H, max(1.6 H, 10 pt), 0.55, 2.4, 1.05, 0.004 | shadow |
| presence fade | full opacity at P = 0.25 | composition |
| blur level | log2(1 + 0.75 r), 0..5; sharp below r = 0.35; mip blend skipped below fraction 0.02 | 10.7 |
| luma weights | 0.299, 0.587, 0.114 | everywhere |

("pt" entries are multiplied by `ppp` to give pixels.)

### 10.9 Half-resolution interior

The smooth interior of large blurred glass is shaded at half resolution and scaled up; the full-resolution draw then only covers the ring around it.

An element qualifies when all hold: the feature is on (default; off with `<PREFIX>_NO_HALF` set to anything but `0`, or the headless switch); it has exactly one shape; `beta` is at least 6 px; its opacity is above 0; and the interior rectangle is at least 64 px on both axes. The interior is the shape rectangle inset on every side by `max(W_in, W_out, W_p, 2 * ppp) + 8 * max(w_r, 0.9) + 4 * ppp + 0.3 * (larger corner radius)`, with edges rounded inwards to whole pixels. The lens, rim, band and dark line all lie in the margin outside it.

Per pass: the interiors of that pass's glass are shaded (the same optical model, without mask and clip) into the half-resolution target over the interior grown by 2 px, scissored to the redraw area grown by 6 px. In the scene pass, immediately before each such glass, a textured rectangle covering the interior samples the half target bilinearly (premultiplied) and applies the element's clip and mask; then the glass itself is drawn as a frame-shaped strip (outer edge = its clipped bounds, inner edge = the interior) so the interior is not shaded twice. Elements without an interior are drawn as a plain quad over their clipped bounds.

Required equivalence: within one step of 8-bit colour of the full-resolution result.

### 10.10 Quality steps

| Step | What is dropped |
| --- | --- |
| 0 Full | nothing |
| 1 Reduced | Glass shadows: shadow opacity is zeroed and the element's draw rectangle shrinks to its body grown by `2 + 0.3 * k_f` px. (Glass cost is dominated by covered pixels.) |
| 2 Low | Also: both dispersion modes and rim supersampling (always the single lookup), light spill, shadow colour, and bicubic filtering (plain trilinear reads). |

Setting (`Context::quality`): `Full`, `Reduced`, `Low` force a step. `Auto` (default for windows) starts at step 0 and adapts from measured GPU time:

- Only frames whose redraw area is at least 25 % of the scene area are considered.
- More than 14 ms on 3 consecutive considered frames: one step down (to at most step 2); counters reset.
- Less than 14 / 1.8 ms (about 7.8 ms) on 120 consecutive considered frames: one step up; counters reset.
- A frame between those two bounds resets both counters.
- Changing the setting resets the automatic state. Any change of step invalidates the frame (full redraw).
- Without GPU timing support `Auto` never leaves step 0.

Headless starts at `Full`. The step actually used is reported in the frame statistics.

### 10.11 GPU timing

If the device supports timestamp queries, one frame at a time is timed: a timestamp at the beginning of the first scene pass (or of the final copy when no scene pass ran) and one at the end of the final copy. The difference is reported as the last GPU time in ms and folded into a smoothed value (`0.9 * old + 0.1 * new`, the first sample adopted directly). A new measurement starts only when the previous one has been read back, so not every frame is timed. Without support both values are absent.

### 10.12 Frame statistics

Per frame: number of scene passes; captured pixels; number of shapes submitted (including the internal clear rectangle and interior composites; 0 when nothing was drawn); number of glass elements in the frame; smoothed and last GPU time; redrawn pixels (area of the redraw rectangle); quality step.

### 10.13 Memory reuse

- All per-frame CPU lists (command list, pass lists, capture lists, hash grids) are kept and cleared, not reallocated; a steady frame allocates nothing in the renderer's own code.
- GPU instance buffers start with room for 2048 shapes, 128 glass elements, 256 glass shapes and 64 masks, and are replaced by one of the next power-of-two byte size when exceeded.
- Backdrop textures are created lazily per pass index and kept until the scene size changes.
- On resize, the scene, half target and all backdrops are recreated (next frame is full).

### 10.14 Backdrop measurement

For each measured glass that re-reads this frame (at most 512 per frame; extra ones are not measured), one compute invocation: take an 8 x 8 grid of sample points at cell centres across the measurement rectangle (the bounding box of the element's first shape, px), clamp each to the visible window, read the pass's backdrop at level `clamp(log2(longer side / 8), 0, 4)`, and output

```
mean = average of luma over the 64 samples
dev  = sqrt( max( average of luma^2 - mean^2 , 0 ) )
```

Results are copied to one of 3 read-back buffers (if all are busy the frame's results are dropped) and delivered asynchronously, tagged with the elements' keys. The host collects finished results at the start of each frame and, while idle with results pending, polls again every 8 ms; a result that changes an element's appearance (section 8.6) triggers a redraw.

In headless mode each step waits for the GPU and applies results immediately after rendering.

## 11. Text

### 11.1 Styles

A text style has: `size` (font size in points), `weight` (Regular 400 — the default —, Medium 500, Semibold 600, Bold 700), `mono` (use the monospaced family), `wrap` (optional width in points at which lines break) and `align` (Left — the default —, Center, Right). A style is built from a size and chained setters for the rest. There is no italic, no underline, no letter-spacing, no per-run styling: one layout has one style and one colour.

### 11.2 Fonts

The engine loads the fonts installed on the system at creation and picks one family for interface text and one for monospaced text: the first installed family of each list.

| Use | Candidates, in order | If none is installed |
| --- | --- | --- |
| Interface | SF Pro Text, .SF NS, Inter, Segoe UI Variable, Segoe UI, Cantarell, Noto Sans, DejaVu Sans, Arial | the generic sans-serif family |
| Monospaced | SF Mono, Cascadia Mono, Consolas, JetBrains Mono, Menlo, DejaVu Sans Mono | the generic monospace family |

The chosen family names are public fields and may be overwritten by the app. `add_font(bytes)` registers a font file's contents (so a family name in those fields can refer to it) and empties the layout cache. Characters missing from the chosen family are drawn from other system fonts by the shaping library's fallback (the locale given to it is `en-US`). Shaping is full ("advanced") shaping: ligatures, kerning, combining marks, right-to-left runs and complex scripts are handled by the library.

### 11.3 Layout

`layout(text, style)` returns a shared, immutable laid-out text.

- Shaping is done at `font size * ppp` physical pixels, so metrics are in pixels and are converted back to points for the caller.
- Line height: `round(1.28 * font size in px)` pixels — a whole number of pixels, so every line of a paragraph sits on the pixel grid in the same way.
- Wrapping: with a wrap width, lines break at word boundaries and, for a word wider than the line, inside the word at glyph boundaries. Without a wrap width only explicit line breaks start new lines.
- Alignment applies within the wrap width. Without a wrap width there is nothing to align within and text is left-aligned.
- Reported size: width = the widest line (for wrapped text that is centred or right-aligned: the wrap width); height = the bottom of the last line. Empty text has the size of one empty line (width 0, one line high). A trailing line break adds one empty last line.
- The engine never truncates or adds an ellipsis; widgets that need it do it themselves.

A laid-out text answers two geometric questions, used by text fields:

- `caret(byte index) -> (x, top, height)`: where the caret stands before the character at that byte offset; an offset at or past the end gives the end of the last line.
- `hit(point) -> byte index`: the character boundary nearest to a point (relative to the layout's top left); points above the first line or below the last are clamped to those lines.

Both work in points and in byte offsets into the original UTF-8 string.

### 11.4 Glyph rasterising and sub-pixel positioning

Glyphs are rasterised on demand by the shaping library's rasteriser at the pixel size used for drawing, cached by (font, glyph, size, sub-pixel bin), and stored in an atlas. Horizontal positions keep a fractional part through that library's sub-pixel binning; vertical positions are whole pixels at rest (9.5). Coverage is greyscale: if the rasteriser returns a per-channel (LCD) mask it is reduced to one channel (the middle one). Colour glyphs are kept as premultiplied RGBA.

### 11.5 Atlases

| Atlas | Format | Size | Full |
| --- | --- | --- | --- |
| Glyph coverage (also icons) | one 8-bit channel | starts 2048 x 2048, doubles once to 4096 x 4096 | see below |
| Colour glyphs | RGBA 8-bit, premultiplied | 1024 x 1024, fixed | see below |

Packing is by shelves (rows of the height of their first glyph), with a 1-pixel gap around every entry, starting at (1, 1).

Growing: when the coverage atlas has no room and is below its maximum, it doubles in both dimensions. Existing glyphs keep their pixel positions (the renderer copies the old texture into the top-left of the new one); because texture coordinates of everything already recorded this frame are now wrong, a re-layout of the frame is requested (1.5), so the user never sees the wrong frame.

Overflow: when a glyph cannot be placed at all (coverage atlas at maximum, or the colour atlas full), that glyph is not drawn this frame, and at the start of the next frame **both atlases are emptied** and refilled with what the frame actually uses; a repaint is requested and the next frame is redrawn in full.

A change of `ppp` empties both atlases and the layout cache (all pixel sizes change).

New atlas content is uploaded once per frame, before rendering, as the changed region only.

### 11.6 Layout cache

Layouts are cached under a 64-bit hash of (text, size, weight, mono, wrap, align); two different inputs with the same hash would share a layout (not checked). Every 240th frame the cache drops layouts for which both hold: not used for 240 frames or more, and not used for the retention time or more (default 30 s; `set_retention`). If the cache holds more than 20,000 layouts, the time condition is waived for that sweep. `cached_layouts()` reports the count. Text that changes every frame (a clock, a counter) therefore produces one entry per distinct string until the sweep.

## 12. Icons

A built-in set of 51 monochrome line icons, drawn on a 24 x 24 design grid and rasterised on demand as coverage at the exact pixel size needed.

Names (also the strings returned by `name()`, and the order of the "all icons" list):

Check, Close, Plus, Minus, ChevronRight, ChevronLeft, ChevronDown, ChevronUp, ChevronsUpDown, Search, Home, Grid, Play, Pause, Forward, Backward, Heart, Star, Bell, User, Gear, Ellipsis, Share, Copy, Trash, Pencil, Folder, Camera, Photo, Music, Phone, Mail, Sun, Moon, Wifi, Bluetooth, Plane, Volume, Eye, Info, Warning, Flash, Download, Link, Sliders, Drop, Layers, Keyboard, Palette, Window, Calendar.

Drawing model: an icon is a list of vector parts, each either **stroked** (stroke width 1.9 grid units, round caps, round joins) or **filled** (non-zero winding). Parts are rasterised separately and combined by taking, per pixel, the greatest coverage, so overlapping parts do not darken.

| Kind | Icons |
| --- | --- |
| Stroked outlines only | Check, Close, Plus, Minus, ChevronRight, ChevronLeft, ChevronDown, ChevronUp, ChevronsUpDown, Search, Bell, Gear, Share, Copy, Trash, Pencil, Folder, Camera, Photo, Mail, Sun, Bluetooth, Eye, Download, Link, Sliders, Layers, Keyboard, Window, Calendar |
| Solid fills only | Home, Grid, Play, Pause, Forward, Backward, Heart, Star, User, Ellipsis, Phone, Moon, Plane, Flash, Drop |
| Both | Music, Wifi, Volume, Info, Warning, Palette |

Painting `icon(centre, size, icon, colour)`:

- raster size = `size * ppp` rounded to the nearest **even** whole pixel, at least 4 px; cached by (icon, raster size) in the coverage atlas for the life of the atlas;
- the icon is drawn as a square of exactly the requested size centred on the given point; when the requested pixel size is within 0.51 px of the raster size, the square is drawn at the raster size and snapped to whole pixels (crisp at rest), otherwise it is scaled (smooth while animating);
- coverage is multiplied by the colour (alpha times painter opacity), clip and mask apply.

The shapes themselves are the reference system's own artwork and are **not** part of this specification: the new system needs its own drawings for the same 51 names, following the same grid and weight.

## 13. Accessibility

### 13.1 Model

While a screen reader (or other assistive technology) is connected, each frame also produces a tree of nodes that mirrors the drawn widgets. When none is connected nothing is collected (describing a node is then a no-op that returns nothing).

Widgets describe themselves during drawing with `access_node(id, role, rect, layer)`, which returns a node to fill in (or nothing when accessibility is off or the section is hidden). Node fields: id, role, rectangle (points), `label` (name), `value` (text value), `numeric` (value, min, max, optional step), `toggled` (optional bool), `selected` (optional bool), `expanded` (optional bool), `disabled`, `focusable`. Builder-style setters exist for label, value, numeric, toggled, selected, expanded.

Helpers: `access_label(id, text)` sets the label of an already described node; `access_label_since(mark, text)` gives a label to nodes described since a mark that have none and are not plain labels (so a button built from an icon and a caption gets the caption's text as its name); `access_nodes()` lists the frame's nodes; the layout region's `access(id, role, rect)` fills in layer and disabled state.

Roles: Button, Link, CheckBox, Switch, RadioButton, Slider, SpinButton, TextInput, MultilineTextInput, PasswordInput, SearchInput, Label, Heading, Tab, TabList, MenuItem, ComboBox, ProgressIndicator, Meter, Image, ColorWell, ScrollView, List, ListItem, Group.

"Clickable" roles: Button, Link, CheckBox, Switch, RadioButton, Tab, MenuItem, ComboBox, ColorWell.

### 13.2 The tree handed to the platform

- Root: a window node named with the window title; bounds = the window in points; a scale transform of `ppp` so the platform gets physical coordinates.
- One container per drawn layer that has nodes, in draw order (bottom to top), with a role by the layer's order class: Window class → window; Modal → dialog; Toast → alert; Tooltip → tooltip; everything else → generic group. Its bounds are the union of its children's.
- Children in the order they were described. If a widget id is described twice in a frame the first description is kept.
- A Label node with no value exposes its label as its value (so readers read static text); other nodes expose label and, if present, value.
- Numeric nodes expose value, minimum, maximum and step.
- Toggled, selected and expanded are exposed when set. Disabled nodes are marked disabled and offer no actions.
- Actions offered by enabled nodes: click (clickable roles); focus (focusable nodes); increment, decrement and set-value (nodes with a numeric value whose role is Slider or SpinButton); set-value and replace-selected-text (the four text-input roles).
- Focus: the node of the focused widget if it is in the tree, otherwise the root.
- The tree is rebuilt and sent in full every frame while active.

### 13.3 Requests coming back

Platform requests become access events for the next frame (and trigger a redraw):

| Platform request | Action delivered | Engine handling at frame start |
| --- | --- | --- |
| click / default action, expand, collapse | Click | stored; the widget's interaction query reports `clicked` this frame (2.6) |
| focus | Focus | keyboard focus moves to the widget, marked "by key" (focus ring shows), reveal requested for 3 frames |
| blur | Blur | focus cleared if that widget has it |
| increment | Increment | focus moves to the widget ("by key") and a Right-arrow key press is injected |
| decrement | Decrement | the same with Left arrow |
| set value (text) | SetValue(text) | stored; the widget collects it with `take_access_text(id)` |
| set value (number) | SetNumber(number) | stored; the widget collects it with `take_access_number(id)` |
| replace selected text | ReplaceSelection(text) | focus moves to the widget and the text is appended to the frame's typed text |

Other requests are ignored. Stored requests live for one frame. `access_requested(id, action)` tests for one. Every request asks for a repaint.

Host wiring: the platform adapter is created before the window is shown; "tree requested" turns collection on (`set_accessibility(true)`), "deactivated" turns it off; both redraw. `accessibility()` reports the state. A headless or custom host can turn it on and read `access_nodes()` or `access_update(title)` directly.

## 14. Headless

A headless host drives the same context and the same renderer without a window, rendering into an off-screen RGBA 8-bit texture. It is used for tests, screenshots and benchmarks.

- Creation: width and height in physical pixels and `ppp`. Chooses a low-power adapter with no surface requirement; fails with an error string when no adapter or device is available. Quality is fixed at Full (no automatic stepping). Public fields: the context and the frame information.
- `describe()`: the adapter's name and back end, for logs.
- `step(app, dt, events)`: advances the clock by `dt` seconds, runs one frame exactly as the window host does (including up to 3 re-layout runs, image and atlas uploads, rendering), then **waits for the GPU** and applies backdrop measurements immediately, so results are deterministic from frame to frame. The reported frame interval is `dt`.
- `settle(app, max_seconds)`: steps at 1/60 s without events until the interface is at rest — 6 consecutive frames in which no repaint was requested and no timed repaint falls due — or until `max_seconds` of simulated time have passed.
- `pixels()`: reads the target back as tightly packed rows of RGBA bytes, top row first, `width * height * 4` bytes; an empty buffer if the read-back fails.
- `set_full_redraw(on)`, `set_half_resolution(on)`: the two renderer switches of 1.13, at run time.
- `last_frame_partial()`: whether the last frame redrew less than the whole target (to test damage tracking).

Differences from the window host: `setup` is **not** called (the caller calls it); `window_created`, `file_dropped` and `close_requested` are never called; there is no waker (`waker()` returns nothing); host commands are queued but never executed (the caller may inspect or clear the queue); no cursor, input method, clipboard, title bar or trace; time is simulated, not measured, though UI and encode times in the frame information are real.

## 15. Public API inventory

Names are those of the reference system, recorded so that the new system can decide deliberately what to keep, rename or drop. Section numbers point to the behaviour.

### 15.1 Entry point and app

| Item | Kind | Meaning |
| --- | --- | --- |
| `run(options, app)` | function | Open a window and run until it closes (1.1). |
| `App` | trait | The application contract. |
| `App::setup` | method | Once before the first frame. |
| `App::update` | method | Describe one frame. |
| `App::file_dropped` | method | A file was dropped on the window. |
| `App::close_requested` | method | The user asked to close; return whether to. |
| `App::window_created` | method | Native window access before it is shown. |
| `Options` | struct | Window options (1.2). |
| `Options::title`, `size`, `min_size`, `vsync`, `low_power`, `visible`, `icon`, `title_bar_follows_theme`, `title_bar_colors` | fields | See 1.2. |
| `WindowIcon { width, height, rgba }` | struct | Window icon pixels. |
| `FrameInfo { ui_ms, encode_ms, gpu, interval_ms, last, peak }` | struct | Timings passed to `update` (1.11). |
| `FrameTimes { ui_ms, encode_ms, gpu_ms, interval_ms }` | struct | One frame's unsmoothed timings. |
| `FrameStats { passes, captured_px, shapes, glasses, gpu_ms, gpu_ms_last, redrawn_px, quality }` | struct | Renderer statistics of a frame (10.12). |
| `Quality` | enum | `Auto` (default), `Full`, `Reduced`, `Low` (10.10). |
| `Quality::AUTO_BUDGET_MS` | constant | 14.0 — the GPU time budget of automatic quality. |
| re-export of the windowing library | module | For `window_created`. |
| `prelude` | module | The commonly used names in one import. |

### 15.2 Context

| Item | Kind | Meaning |
| --- | --- | --- |
| `Context` | struct | State of one window. |
| `input`, `theme`, `text`, `time`, `dt`, `frame`, `screen`, `pixels_per_point`, `clear_color`, `quality`, `cursor`, `host_commands`, `ime_area` | fields | See section 2. |
| `Context::new()` | constructor | Fresh context with defaults. |
| `begin_frame(size, ppp, time, events)` | method | Start a frame (hosts). |
| `end_frame()` | method | Finish a frame (hosts). |
| `request_repaint()`, `wants_repaint()` | methods | Ask for / query another frame. |
| `request_repaint_after(delay)`, `repaint_deadline()` | methods | Timed repaint. |
| `request_relayout()`, `wants_relayout()` | methods | Re-run this frame before showing it. |
| `waker()` | method | Thread-safe wake handle, if there is a window. |
| `set_retention(duration)` | method | How long unused widget state is kept. |
| `hidden(f)`, `is_hidden()` | methods | Run UI without showing it (1.8). |
| `set_tilt(vec)`, `add_scroll_energy(v)` | methods | Feed the light angle. |
| `get`, `try_get`, `take`, `set` | methods | Typed per-id state (2.2). |
| `animate`, `animate_bool`, `animate_vec2`, `tuning` | methods | Spring helpers and reduce-motion rule (5.5, 5.6). |
| `layer(id, order)`, `painter(layer, clip)`, `background()` | methods | Layers and painters (2.3). |
| `interact(id, rect, clip, layer, sense)` | method | Interaction query (2.6). |
| `focusable(id)`, `set_focus(option)`, `shows_focus(id)` | methods | Keyboard focus (2.7). |
| `scroll_area(id, rect, layer)`, `scroll_area_axes(id, rect, layer, x, y)` | methods | Wheel routing (2.9). |
| `is_active(id)`, `grab(id)`, `any_active()` | methods | Pointer capture (2.5). |
| `backdrop(id, rect, adaptive)`, `prepare_glass(...)` | methods | Adaptive glass query (8.6). |
| `set_accessibility(on)`, `accessibility()`, `access_node`, `access_label`, `access_label_since`, `access_nodes`, `access_requested`, `take_access_text`, `take_access_number`, `access_update(title)` | methods | Accessibility (13). |
| `morph(key, view, rect)`, `is_morphing(key)` | methods | Shared-element transition (2.11). |
| `start_drag`, `dragged_id`, `dragged`, `drag_rect`, `drag_over`, `take_drop` | methods | Drag and drop (2.10). |
| `add_image(w, h, rgba)`, `remove_image(id)` | methods | Image upload and release. |
| `hide_window()`, `show_window()`, `copy_text(text)` | methods | Queue host commands. |
| `measure(text, size, weight)` | method | Single-line text size. |
| `toast(icon, text)` | method | Show a toast. |
| `popup_open(id)`, `set_popup(id, open)`, `toggle_popup(id)` | methods | Popup flags (2.8). |
| `pressed_outside(rect)`, `pointer_or(fallback)` | methods | Pointer helpers. |
| `Id(u64)`, `Id::new`, `Id::with` | struct | Widget identity (2.1). |
| `Order` | enum | Background, Content, Bar, Window, Modal, Popup, Toast, Tooltip. |
| `Sense` | enum | Hover, Click, Press, Drag. |
| `Cursor` | enum | Default, Pointer, Text, Grab, ResizeHorizontal, NotAllowed. |
| `Response { id, rect, hovered, held, pressed, released, clicked, double_clicked, secondary_clicked, focused, changed, delta, pointer }` | struct | Result of an interaction query; accessors `clicked()`, `changed()`, `hovered()`. |
| `Backdrop { darkness, shadow_boost }`, `Backdrop::surface()` | struct | Result of a backdrop query. |
| `HostCommand` | enum | Copy(text), OpenUrl(text), Close, Hide, Show. |
| `Waker`, `Waker::wake()` | struct | Wake the window from any thread. |

### 15.3 Layout

| Item | Kind | Meaning |
| --- | --- | --- |
| `Ui` | struct | Layout region (3.1). |
| `ctx`, `layer`, `clip`, `mask`, `opacity`, `max_rect`, `cursor`, `spacing`, `align`, `enabled`, `surface`, `id` | fields | See 3.1. |
| `Ui::new(ctx, layer, id, max_rect)` | constructor | Top-level vertical region. |
| `allocate`, `allocate_response`, `interact`, `scroll_wheel`, `reserve`, `space` | methods | Space and interaction (3.2). |
| `next_pos`, `available_width`, `available_height`, `available`, `used`, `is_horizontal` | methods | Queries. |
| `next_id`, `make_id` | methods | Ids (2.1). |
| `painter`, `layout_text`, `add`, `access`, `hidden`, `add_enabled` | methods | Painting, widgets, accessibility, hidden and disabled sections. |
| `horizontal`, `horizontal_centered`, `horizontal_right`, `vertical`, `with_max_width`, `scope`, `scope_id`, `grid`, `padded`, `in_rect`, `in_rect_sized`, `row_in_rect`, `card`, `glass_panel`, `glass` | methods | Containers (3.3, 3.4). |
| `label`, `secondary`, `caption`, `strong`, `heading`, `subheading`, `styled_text`, `separator`, `focus_ring` | methods | Text helpers and decorations (3.5, 3.7). |
| `Align` | enum | Start, Center, End. |
| `Widget` | trait | One method: draw into a region, return a response. |

### 15.4 Input

| Item | Kind | Meaning |
| --- | --- | --- |
| `Input { pointer, delta, down, pressed, released, secondary_clicked, double_clicked, press_origin, scroll, keys, text, modifiers, focused, preedit }` | struct | Input state of a frame (4.2). |
| `Input::new()`, `key(k)`, `take_key(k)` | methods | Construction; test / consume a key. |
| `Event` | enum | PointerMoved, PointerLeft, PointerDown, PointerUp, SecondaryDown, Scroll, Key, Text, Modifiers, Focus, Paste, Preedit, Access (4.1). |
| `Key` | enum | Enter, Escape, Tab, Space, Backspace, Delete, Left, Right, Up, Down, Home, End, PageUp, PageDown, Char(c). |
| `Modifiers { shift, ctrl, alt, command }` | struct | Modifier state. |
| `Preedit { text, cursor }` | struct | Input-method composition. |

### 15.5 Animation

| Item | Kind | Meaning |
| --- | --- | --- |
| `Tuning { response, damping }`, `Tuning::new` | struct | Spring tuning. |
| `Tuning::SNAP`, `SMOOTH`, `PRESS`, `BOUNCY` | constants | Named tunings (5.1). |
| `Spring { value, velocity }` | struct | One-dimensional spring. |
| `Spring::PRECISION` | constant | 0.002, the default rest precision. |
| `Spring::new(value)`, `step`, `step_within`, `set` | methods | See 5.2, 5.3. |
| `Spring2d { x, y }`; `new`, `value`, `velocity`, `step`, `step_within`, `set` | struct | Two-dimensional spring. |
| `SpringRect { center, size }`; `new(rect)`, `step`, `step_within`, `rect` | struct | Rectangle spring. |

### 15.6 Geometry and colour

| Item | Kind | Meaning |
| --- | --- | --- |
| `Vec2 { x, y }`, `vec2(x, y)` | struct, function | Vector. |
| `Vec2::ZERO`, `splat`, `length`, `normalized`, `dot`, `min`, `max`, `abs`, `lerp`, arithmetic operators | items | See 6.1. |
| `lerp(a, b, t)`, `smoothstep(e0, e1, x)` | functions | Scalar helpers. |
| `Rect { min, max }`, `rect(x, y, w, h)` | struct, function | Rectangle. |
| `Rect::EVERYTHING`, `Rect::NOTHING` | constants | See 6.2. |
| `from_min_size`, `from_center_size`, `width`, `height`, `size`, `center`, `left`, `right`, `top`, `bottom`, `contains`, `intersects`, `intersect`, `union`, `is_positive`, `expand`, `expand2`, `shrink`, `shrink2`, `translate`, `scale_from_center`, `lerp`, `snap`, `clamp_inside` | methods | See 6.2. |
| `Color { r, g, b, a }` | struct | Colour. |
| `TRANSPARENT`, `WHITE`, `BLACK`, `BLUE`, `GREEN`, `RED`, `ORANGE`, `YELLOW`, `PINK`, `PURPLE`, `TEAL`, `INDIGO` | constants | Named colours (6.3). |
| `rgba`, `rgb`, `hex`, `gray`, `black`, `white`, `alpha`, `fade`, `lerp`, `luma`, `to_array`, `to_hex`, `from_hsv`, `to_hsv` | methods | See 6.3. |

### 15.7 Theme, material, painting

| Item | Kind | Meaning |
| --- | --- | --- |
| `Theme` and its fields | struct | See 7.1. |
| `Theme::DEFAULT_GLASS_TINT` | constant | 0.35. |
| `Theme::text_color()`, `background_color()` | methods | Default colours. |
| `Surface::Content { dark }`, `Surface::Glass { dark }` | enum | What a widget is drawn on. |
| `Surface::darkness`, `is_glass`, `text_color`, `secondary_color`, `tertiary_color`, `fill_color`, `strong_fill_color`, `separator_color`, `thumb_color` | methods | See 7.2. |
| `Material` and its fields | struct | See 8.1. |
| `Material::REGULAR`, `CLEAR`, `THICK`, `LENS`, `BLOB`, `BLOB_LABELS`, `Material::blur(radius)` | constants, function | Presets (8.2). |
| `Material::tinted`, `scaled`, `lerp` | methods | See 8.3. |
| `Corner` | enum | `Radius(r)`, `Capsule`, `Stretched { base, power }`, `Circular(r)`; conversion from a number; `resolve(size)` (6.4). |
| `Glass`, `GlassShape` | structs | A glass element and its shapes (8.4). |
| `Painter { layer, clip, mask, opacity }` | struct | See section 9. |
| `add_mask`, `with_mask`, `fill`, `gradient`, `stroke`, `shadow`, `line`, `arc`, `image`, `text`, `text_scaled`, `text_centered`, `icon`, `blur`, `glass` | methods | Primitives (9.4). |
| `ImageId(u32)` | struct | Image handle; 0 is the white pixel. |
| `Feather { left, top, right, bottom }` | struct | Mask edge fades. |

### 15.8 Text, icons, accessibility, headless

| Item | Kind | Meaning |
| --- | --- | --- |
| `TextEngine`; `new`, `add_font`, `set_retention`, `cached_layouts`, `layout`; fields `sans`, `mono` | struct | See section 11. |
| `TextStyle { size, weight, mono, wrap, align }`; `new(size)`, `weight`, `mono`, `wrap`, `align` | struct | Text style. |
| `TextLayout { size, font_size }`; `caret`, `hit` | struct | Laid-out text. |
| `Weight` | enum | Regular, Medium, Semibold, Bold. |
| `TextAlign` | enum | Left, Center, Right. |
| `Icon` (51 variants), `Icon::ALL`, `Icon::name()` | enum | See section 12. |
| `Role` (25 variants), `Role::clickable()` | enum | Accessibility roles. |
| `Node` and its fields; `new`, `label`, `value`, `numeric`, `toggled`, `selected`, `expanded` | struct | Accessibility node. |
| `Numeric { value, min, max, step }` | struct | Numeric value of a node. |
| `Action` | enum | Click, Focus, Blur, Increment, Decrement, SetValue, SetNumber, ReplaceSelection. |
| `Headless`; `new`, `describe`, `step`, `settle`, `set_full_redraw`, `set_half_resolution`, `last_frame_partial`, `pixels`; fields `ctx`, `info` | struct | See section 14. |

Exact parameter lists were not transcribed; where the new system keeps an item it designs its own signature from the behaviour described.

## 16. Edge cases, quirks and limits

Behaviours a compatible implementation must decide on deliberately — each is either part of the look and feel, or a defect of the reference system that need not be copied (marked "defect").

### 16.1 Frames and timing

- A window with a zero-sized side draws no frames at all (minimised windows on some platforms).
- `dt` never exceeds 1/24 s; after a long idle period animations continue from where they were rather than jumping.
- A re-layout run increments the frame counter, has `dt` 0 and no events, but does deliver a deferred pointer release. Code that counts frames must expect several counts per presented frame.
- At most 3 re-layout runs per frame; a layout that never converges degrades to continuous repainting.
- Hit testing lags one frame: a widget cannot be hovered or pressed in the frame it first appears, and a widget that moved is hit at its previous position for one frame.
- The timing information passed to `update` describes earlier frames.
- The frame interval is reported as 0 for the first frame after idling.

### 16.2 Input

- A press and release within one frame are spread over two frames.
- A third quick press is not a double click.
- A key-click with Space or Enter does not consume the key; another widget reading the same key in the same frame also sees it.
- Tab is always consumed by the engine; a text field cannot receive a Tab key.
- Only the first character of a key is delivered as a character key, in lower case.
- Paste is indistinguishable from typing.
- Pressing while the pointer position is unknown records the press origin at (-1, -1).
- Right-button release, middle and other buttons do not exist for the engine.
- The grab cursor shows the ordinary arrow (defect).
- Shift swaps wheel axes only when the horizontal amount is exactly zero.

### 16.3 Layout

- No wrapping of widgets; rows overflow to the right.
- A grid with zero columns divides by zero (defect; the new system should treat it as empty).
- Automatic ids are positional; conditional widgets shift the identity of later ones.
- Containers that remember their size are wrong for one (hidden) run when first seen and for one visible frame when their size changes.
- A new layer created inside a hidden section is still marked as used in that frame, though nothing is drawn on it (defect, harmless).
- Masks added inside a hidden section are still recorded.
- Text helpers report hover geometrically, ignoring what is on top of them.

### 16.4 Painting

- `stroke` lies inside the outline though documented as centred (decide and document one).
- Drawing a removed or unknown image paints a rounded rectangle in the tint colour, though documented as showing nothing (defect).
- Uploading an image whose byte count is not `width * height * 4` aborts the program (defect; should be an error).
- Removing image 0 is ignored.
- A mask chain deeper than 8 ignores the outermost masks.
- `blur` ignores the painter's opacity.
- An arc's radius names its outer edge, not its centre line.
- Gradients interpolate un-premultiplied sRGB values; a gradient to a transparent colour passes through that colour's rgb.
- Glass shapes have a minimum side of 0.5 pt; a rectangle spring never reports a size under 1 x 1.

### 16.5 Renderer limits

| Limit | Value |
| --- | --- |
| Glass passes per frame | 64 |
| Backdrop measurements per frame | 512 |
| Measurement read-back buffers in flight | 3 |
| Blur chain levels per pass | 6 |
| Pass-planning grid | 8 px |
| Damage tile | 32 px |
| Layer slot reuse | after 240 unused frames |
| Widget state / adaptive state sweep | every 600 frames; unused 1200 frames and the retention time (300 s) |
| Morph record lifetime | 1200 unseen frames |
| Text layout sweep | every 240 frames; unused 240 frames and 30 s; cap 20,000 |
| Glyph atlas | 2048² growing to 4096² |
| Colour glyph atlas | 1024² |
| Minimum window size (default) | 480 x 360 pt |

- Damage is tracked as one bounding rectangle per frame; two small changes in opposite corners redraw everything between them.
- The scene is padded only up to the next multiple of 32 px, and backdrop lookups beyond the window are clamped to its edge; a wallpaper does not have to extend beyond the window for glass at the edge to look right, though the background painter allows 64 pt of overdraw.

### 16.6 Animation and state

- Springs have no guards against non-finite input; a NaN target poisons the spring until it is `set`.
- Damping above 1 is treated as 1.
- A morph record's lifetime is counted in frames, so it lasts 20 s only at 60 frames per second (documentation mismatch).
- Popup flags are never garbage-collected.
- The layout cache key is a hash without collision check.
- Title-bar colours are ignored unless the title bar follows the theme.
- The headless host does not call `setup`.
- `http://` and `https://` are the only URL schemes that can be opened.

## 17. Open questions

1. **Sub-pixel glyph bins.** The number of horizontal sub-pixel positions per glyph is decided inside the shaping library and was not determined from the reference system's own sources. The new system must choose (3 or 4 is customary) and verify visually.
2. **Title-bar colour.** The exact platform call and its behaviour on Windows 10 (where it is unsupported) were not examined beyond "Windows 11 only". Behaviour on other platforms: none.
3. **Shader time input.** A time value is published to the renderer every frame, but no drawing effect described in section 10 was found to use it. Either it is unused or reserved; the new system can omit it.
4. **Consumers of engine values.** How widgets use the material `liquidity`, the "tint above default" and "tab blob veil" theme values, device tilt and scroll energy belongs to the widget specification, which this reader did not see. The engine side only stores and clamps them.
5. **Toasts, tooltips, scroll containers, popups, drag visuals, text fields.** The engine provides the primitives listed in section 2; timings, looks and dismissal rules are in the widget sources and must come from the other specification. The two documents should be cross-checked for the reveal request (2.7), the scroll target rule (2.4) and the input-method area (2.13).
6. **Hash stability.** Ids use the standard library's default hasher. Nothing depends on the numeric values across runs as far as the engine sources show; if the widget layer or apps persist ids, that would need a fixed hash.
7. **Screen-reader coverage.** The reference documentation states which screen readers were tried; the tree shape in 13.2 is what the sources produce, not a verified statement of what every screen reader announces.
8. **Present mode names.** "vsync on/off" maps to the graphics library's automatic vsync / no-vsync modes; the precise fallback on each back end is the library's.
9. **Touch.** Multi-touch produces interleaved single-pointer events with undefined results; the intended behaviour is not stated anywhere.
10. **Wheel sign and platform differences.** Scroll signs are passed through unchanged; whether "natural scrolling" settings are already applied depends on the platform and was not verified.
11. **Idle cost of measurement polling.** While measurements are in flight an otherwise idle window wakes every 8 ms; whether that can persist indefinitely in some state was not established by reading.
12. **Accessibility of text selection.** No text-selection or caret information is exposed to assistive technology in the engine sources; whether that is intended is unknown.
