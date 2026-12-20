# Widgets, tests and showcase: behavioural specification

This document describes what the widgets, the interaction tests and the showcase application of **the reference system** do. It was written by a reader who studied the reference system; it contains no code from it. It is the only input for the author of the new library's widgets, who has not seen the reference system.

Scope: the widget layer, its test list, the showcase application, and the build and release process. The engine (context, layout, painter, glass renderer, text shaping, input, accessibility bridge, headless host) is specified in a sibling document; here it is referred to only by the contract a widget relies on.

## Conventions used throughout

**Units.** Every length is in points. A point is `pixels_per_point` physical pixels. "Snapped" means rounded to whole physical pixels: `round(v × ppp) / ppp`.

**Immediate mode.** A widget is a short-lived value built each frame from references to application data. Adding it to a layout region allocates space, senses input, mutates the data it was given, paints, and returns a *response*. There are no retained widget objects and no callbacks. Small per-widget state (springs, scroll offset, caret) is stored by the engine under the widget's identifier and type.

**Identity.** Unless stated otherwise a widget's identifier is derived from its position in the layout (the n-th widget of its region). Widgets that take an explicit identifier say so.

**Theme defaults** (a widget reads these every frame):

| Setting | Default |
|---|---|
| control height | 36 |
| spacing between widgets | 10 |
| body font size | 14 |
| caption font size | 12 |
| title font size | 24 |
| accent colour | blue `#0A84FF` |
| glass tint | 0.35 (0 = clearest, 1 = fully tinted) |
| dark | off |
| adaptive glass | on |
| reduce transparency / reduce motion / increase contrast | off |

Named colours used by widgets: white, black, blue `#0A84FF`, green `#34C759`, red `#FF3B30`, orange `#FF9500`, yellow `#FFCC00`, pink `#FF2D6F`, purple `#AF52DE`, teal `#30B0C7`, indigo `#5856D6`.

**Surface.** Every layout region knows what it is drawn on: *content* (light or dark) or *glass* (with a darkness from 0 to 1). The surface supplies the colours a widget uses. With `d` = darkness (0 light, 1 dark; content is exactly 0 or 1), each colour is a linear blend from the light value to the dark value by `d`:

| Surface colour | Light value | Dark value |
|---|---|---|
| text | grey 0.04 | grey 0.99 |
| secondary text | black at 52 % alpha | white at 62 % alpha |
| tertiary text (hints, disabled) | black at 30 % | white at 36 % |
| fill (tracks, wells, hovered rows) | black at 8.5 % | white at 13 % |
| strong fill (selections, switch off) | black at 15 % | white at 22 % |
| separator | black at 10 % | white at 14 % |
| thumb at rest | white | grey 0.96 |

**Glass on glass rule.** A control placed on a glass surface never draws glass of its own; it draws a flat fill instead. A control placed on content draws real glass. Every widget section below gives both variants as "on glass" and "on content".

**Adaptive glass.** When a widget asks the engine to prepare a piece of glass as *adaptive*, the engine measures the backdrop and reports a darkness from 0 to 1; the widget takes its label colours from a glass surface of that darkness. Non-adaptive glass follows the theme's light/dark setting.

**Materials.** The theme carries six glass materials: *regular* (controls, bars), *clear* (controls over media), *thick* (menus, sheets, windows, panels), *lens* (lifted thumbs), *blob* (lifted tab-bar selection) and *blob labels* (bends the tab labels under the blob). Their parameter values belong to the engine document. Widgets modify individual parameters; those modifications are given here by parameter name (refraction, depth, dispersion, blur, rim, rim width, rim base, dark edge, inner glow, inner shadow, light spill, shadow, shadow radius, shadow y-offset, shadow tint, tint, tint-follow, saturation, light range floor, dark range floor, pinch, liquidity). Every preset has liquidity 0.5.

**Presence.** A piece of glass has a presence from 0 to 1 that fades the whole element (body, rim and shadow) in and out.

**Springs.** Animation uses damped springs described by a *tuning*: `(response, damping)`. Response is the approximate period in seconds; damping is the damping ratio (1 = critically damped, no overshoot; lower = bouncier). Named tunings:

| Name | Response | Damping |
|---|---|---|
| snap | 0.22 | 1.0 |
| smooth | 0.38 | 0.86 |
| press | 0.36 | 0.62 |
| bouncy | 0.48 | 0.68 |

A spring is "at rest" when the remainder of its motion stays within a precision of the target: 0.002 by default (unit-less values such as opacity or progress), 0.01 for values measured in points. While any spring of a widget is not at rest the widget requests another frame; when all are at rest it requests nothing, so an idle window stops drawing.

**Reduce motion.** When the theme's reduce-motion flag is on, a tuning that is "motion-mapped" becomes `(min(response, 0.25), 1.0)`: short and without overshoot. Each section states which springs are motion-mapped and which geometric effects are switched off.

**Response.** What a widget returns:

| Field | Meaning |
|---|---|
| id | the widget's identifier |
| rect | where it was laid out |
| hovered | pointer is over it and no other widget holds the pointer |
| held | the button is down and the press began on it |
| pressed | the press began on it this frame |
| released | a press that began on it ended this frame |
| clicked | see sensing rules below |
| double clicked | this frame's press is the second of a double click (second press within 0.35 s and within 5 points of the first) |
| secondary clicked | the secondary button was pressed over it |
| focused | it has keyboard focus |
| changed | the value it edits changed this frame (set by each widget as specified) |
| delta | pointer movement this frame while held, else zero |
| pointer | pointer position if inside the window |

**Sensing modes.**

| Mode | Click is reported |
|---|---|
| hover | never; the widget still blocks what is under it |
| click | on release, if the pointer is still over the widget |
| press | in the frame the button goes down |
| drag | on release over the widget; also reports held/delta |

In *click* and *press* modes, a widget that holds keyboard focus *obtained from the keyboard* is also clicked by Enter or Space. In every mode except hover, an assistive-technology "click" request clicks it. A frame in which a click or release happens always requests one more frame.

**Disabled regions.** Inside a disabled region (the layout's enabled flag is false): every widget senses as hover-only and never reports hovered; everything painted through the region is drawn at 40 % opacity; accessibility nodes are marked disabled. Individual widgets additionally behave as noted.

**Hidden regions.** Inside a hidden region nothing is painted, nothing reacts, nothing joins the focus order and nothing requests frames, but layout runs and text is shaped and cached.

**Focus ring.** A widget that has focus *obtained from the keyboard or an assistive technology* (not from a pointer press) shows a ring: a stroke 2.5 wide in the accent colour at 85 % alpha, drawn 3.5 outside the given rectangle with the given corner shape. A pointer press anywhere clears the "from keyboard" state, so rings never appear on mouse use.

**Focus order.** Tab moves focus to the next focusable widget in the order widgets registered themselves this frame; Shift+Tab to the previous; both wrap. With nothing focused, Tab goes to the first and Shift+Tab to the last. Moving focus this way asks enclosing scroll areas to reveal the widget.

**Corner shapes.** *Radius r* = continuous ("squircle-like") corner that reads as a circular corner of radius r; *capsule* = fully rounded ends; *circular r* = plain circular corner; *stretched capsule* = a capsule of a base size stretched per axis to the rectangle, with an exponent (2 = circle, above 2 = squarer shoulders).

**Layer order** (bottom to top): background, content, bar, window, modal, popup, toast, tooltip. Within one order the layer used or clicked most recently is on top.

**Cursor names** used below: pointer (hand), grab, text (I-beam), horizontal resize.

---

# Part A — Widgets

## A1. Press effect

**Purpose.** A shared reaction used by buttons and many other controls: while pressed the surface swells, stretches toward the pointer, and lights up where it was touched. It is public so that custom controls can use it.

**Inputs.** The widget's response (rest rectangle, held, hovered, pressed, pointer) and a *strength* from 0 to 1 (0 disables the geometric effect and the glow).

**Outputs** (per frame):

| Output | Meaning |
|---|---|
| rect | where to draw the surface; equals the rest rectangle exactly when nothing is in motion and the control is not held |
| scale | factor for the content so it grows with the surface; never below 1 |
| amount | how far the press has progressed, 0 to about 1 (may overshoot slightly) |
| hover | hover progress 0 to 1, for fills and rows (glass itself does not react to hover) |
| bend | rotation for glass highlights while pulled sideways, radians |
| glow | optional (position, strength 0–1): light where the pointer pressed |

**State kept per widget.** Four springs — press amount, pull (2-D), hover, glow — and the glow position relative to the control's centre.

**Rules.**

- *Press amount* target: 1 while held with the pointer inside; 0.55 while held with the pointer dragged outside; 0 when not held. Tuning (0.24, 0.78) while held, (0.40, 0.80) after release; motion-mapped. The release tuning is deliberately near-critically damped so labels do not shake.
- *Pull* target while held: the offset of the pointer from where the press started, passed per axis through the rubber-band function with limit `L = clamp(0.42 × rest height, 8, 18)`. Zero when not held. Tuning (0.16, 0.62) while held, (0.42, 0.62) after release; motion-mapped.
- *Rubber band* (public helper): `rubber(d, L) = sign(d) × L × (1 − 1 / (0.55·|d| / L + 1))`. It approaches but never reaches L.
- *Hover* target 1 when hovered else 0, snap tuning (not motion-mapped).
- *Glow* target 1 while held else 0; tuning (0.16, 1.0) while held and (0.55, 1.0) after release (not motion-mapped) — it rises at once and fades slowly.
- *Glow position.* On the press frame, or whenever the glow value is below 0.05, it is set to the pointer position relative to the centre. On later held frames it moves 25 % of the way each frame toward the pointer position clamped to the control's rest rectangle. It stays where it was after release.
- *Geometry.* With `m` = strength, or 0 under reduce motion:
  - grow = `min(0.16 × height, 7) × amount × m` (a fixed number of points added to both width and height, so wide controls do not balloon);
  - `p` = pull × m;
  - stretch.x = `0.55·|p.x| − 0.22·|p.y|`, stretch.y = `0.55·|p.y| − 0.22·|p.x|`;
  - drawn size = rest size + grow + stretch, at least 4 × 4; drawn centre = rest centre + `p / 2`;
  - scale = `1 + 0.45 × max(grow, 0) / max(height, 1)`;
  - bend = `0.018 × p.x`.
- *Glow output* exists only when the glow value exceeds 0.003 and strength > 0. Its position is the drawn centre plus the stored relative position multiplied by (drawn width / rest width); its strength is the glow value clamped to 0–1.

**Applying to glass.** With `a = max(amount, 0)`: glass brightness = 0.02·a; glass glow = the glow output; highlight rotation = bend; the material's refraction is multiplied by `1 + 0.25·a` and its shadow strength by `1 + 0.35·a`.

**Reduce motion.** No swelling, stretching or content scaling; brightness and glow still respond.

## A2. Thumb / lens behaviour

Shared by the slider, the switch, the segmented control and (with a different tuning) the tab bar. It is not public API; it is specified because it defines the look and motion of four public widgets.

**Concept.** At rest the thumb is a small opaque knob. While held, or while travelling a long way, it *lifts* into a larger clear lens through which the content below is visible and refracted. While moving it deforms like a droplet: the deformation is driven by **acceleration**, not speed.

**State per thumb.** Position spring (points along the travel axis, measured from the control's left edge, so moving the whole control — dragging its window, scrolling — never moves the thumb within it); lift spring (0 to 1); and a *chase* spring that follows the position spring's velocity. The chase spring's own rate of change is a smoothed acceleration.

**Per-frame update.** Inputs: target position, follow tuning, *raised* flag (normally "held"), rest size, lifted size, flex parameters.

1. Position steps toward the target with the follow tuning (motion-mapped), precision 0.01.
2. `far` = |position − target| > 0.18 × rest width. The thumb is *up* if raised, or if far and the lift value is already above 0.3 — so a thumb sent on a trip stays lifted until nearly home.
3. Lift steps toward 1 if up else 0. Tuning (0.27, 0.72) when up; the flex's *settle* tuning when going down. Both motion-mapped.
4. Base size = rest size blended toward lifted size by `max(lift, 0)` (overshoot above 1 extrapolates slightly).
5. Chase steps toward the position spring's velocity with the flex's chase tuning (not motion-mapped). It is considered at rest when what remains of it would change the size by less than 0.01 points.
6. With `u` = chase rate of change ÷ 1000 (thousands of points per second squared): `s = amount × tanh(u / at)`, or 0 under reduce motion. `w = 1 + s × (0.2 + 0.8 × min(lift, 1))`. Drawn size = (`base.x × w^share`, `base.y / w`). With share = 1 the area is exactly preserved. A resting knob therefore deforms only one fifth as much as a fully lifted lens.
7. Highlight rotation = clamp(position velocity / 1800, −0.35, 0.35) radians.
8. The thumb is *at rest* when nothing moved this frame and it is not raised; then its rectangle is snapped to whole pixels. While moving it is not snapped.

**Flex presets.**

| | chase tuning | amount | at | share | settle tuning |
|---|---|---|---|---|---|
| thumb | (0.628, 0.5) | 0.159 | 2.4 × k | 1.0 | (0.36, 0.76) |
| blob (tab bar) | (0.42, 0.90) | 0.16 | 2.3 | 1.0 | (0.20, 0.95) |

For thumbs `k = clamp(rest height / 24, 1, 3)`: larger controls need more acceleration for the same deformation. "amount" is the change of height at the limit; "at" is the acceleration (in 1000 pt/s²) that reaches about three quarters of the limit (tanh(1) ≈ 0.76).

**Liquidity.** Before use, a flex is adjusted by a liquidity `l` in 0–1 read from the theme's lens material (thumbs) or blob material (tab bar):

- `l ≤ 0.5`, `t = l / 0.5`: amount × t; chase response = blend(0.25 → preset response, t); chase damping = blend(1.0 → preset damping, t). At 0 the thumb is rigid.
- `l > 0.5`, `t = (l − 0.5) / 0.5`: amount × (1 + 0.6 t); chase response × (1 + 1.4 t); chase damping × (1 − 0.35 t). More stretch, longer wobble.
- 0.5 (the default) leaves the preset unchanged.

**Verified limits** (from the reference system's own unit tests, to be kept as parity tests):

- A lifted thumb (rest 37 × 24, lifted 50 × 34, follow (0.085, 0.95)) driven along `200 + 120·sin(6t)` keeps width × height within 2 % of 50 × 34 once lifted.
- On the same path its width swings above 52 and below 48 but stays inside 50 × 0.83 … 50 × 1.17.
- The blob (rest 86 × 54, lifted 116 × 82, follow (0.14, 0.88)) driven along `200 + 150·sin(6t)` for two seconds and then stopped: area within 2 % while moving; width varies by more than 10 points; width never exceeds 1.25 × lifted and height never drops below 0.8 × lifted; after the stop it is within 1 point of its lifted size in fewer than 24 frames at 60 Hz.
- The rubber-band function never exceeds its limit for inputs from −10 000 to 100 000.

**Drag target helper** (switch, segmented, tab bar). On the press frame it records a grab offset: if the pointer is within 2.5 × *limit* of the thumb's centre, the offset pointer − centre is kept so the thumb does not jump; otherwise the offset is 0 and the thumb heads for the pointer. While held the target is the pointer position minus the offset, clamped to the travel range `[lo, hi]`, plus `rubber(overshoot, limit)` beyond the ends. When not held there is no drag target. The *limit* is given per widget.

**Thumb glass.** With `k` the control's scale factor:

- *Lens end* (fully lifted): the theme's lens material scaled by k, then veiled by `v = 0.75 × tintAboveDefault`, where `tintAboveDefault = clamp((glass tint − 0.35) / 0.65, 0, 1)`, or 1 under reduce transparency. Veil effects: light-range floor blends toward 0.62 by v, dark-range floor toward 0.30 by v, refraction × (1 − 0.35 v), dispersion × (1 − 0.6 v). At the default tint the lens is unveiled.
- *Knob end* (rest): same material with refraction, outer refraction, dispersion, inner glow, inner shadow, dark edge and light spill all zero; blur 9; rim 1.0 with rim base 0.3 and rim width `0.6 × sqrt(max(k, 1))`; shadow strength 0.15, shadow radius 9 k, shadow y-offset 2.5 k, shadow tint 0; tinted with the knob colour, tint not following the backdrop.
- In between, with `t = clamp(lift, 0, 1)`: all parameters blend linearly from knob to lens, except: knob tint opacity = `max(0, 1 − 1.35 t)^1.2` (the knob turns clear early in the lift while the lens keeps growing), and blur = blend(9 → lens blur, min(1, 1.1 t)).
- Shape: capsule. Highlight rotation from step 7. The glass darkness is 1 when the theme is dark, else 0 (thumb glass is not adaptive).

## A3. Button

**Purpose.** A push button with a text label, an icon, or both.

**Options.**

| Option | Default | Meaning |
|---|---|---|
| label | required (may be empty) | text |
| icon | none | drawn before the label |
| icon-only constructor | — | round button with only an icon (empty label) |
| kind | glass | glass / prominent / clear / tinted(colour) / plain |
| size | regular | small / regular / large |
| corner | capsule | any corner shape |
| minimum width | 0 | lower bound on the natural width |
| width | none | exact width; overrides natural and minimum width |
| selected | false | draw as switched on |
| id | positional | explicit identifier for buttons that move in the layout |

Shorthands on the layout region: glass button, prominent button, icon button.

**Metrics.** With H = theme control height:

| Size | Height | Font | Icon | Horizontal padding (each side) |
|---|---|---|---|---|
| small | 0.8 H (28.8) | 12 | 14 | 11 |
| regular | H (36) | 14 | 17 | 15 |
| large | 1.36 H (48.96) | 16 | 21 | 22 |

Label weight: semibold. Gap between icon and label: 7 (only when both exist). Natural width = `max(text + gap + icon + 2 × padding, minimum width)`. With no label the button is a square of side = height (a circle with the capsule corner). The hit target is the allocated rectangle.

**Kinds and colours.** A *fill colour* exists for prominent (accent), tinted (the given colour), or any kind with selected = true (accent).

- *Plain*: no surface at rest. Label and icon in the accent colour. Behind them a fill in the surface's fill colour at opacity `0.8 × hover + 0.8 × amount`, in the press-effect rectangle. Same on glass and on content.
- *On glass* (any other kind): a flat fill in the fill colour if there is one, else the surface fill colour; on top a white overlay at alpha `0.05 × hover + 0.08 × max(amount, 0)`. Label is white when there is a fill colour, else the surface text colour.
- *On content* (any other kind): real glass in the press-effect rectangle. Material: theme clear for kind clear, theme regular otherwise. With a fill colour the material is turned into *tinted glass*: tint = the colour at 86 % alpha, inner glow 0.15, rim 0.8, shadow tint 0.7. The glass is prepared adaptively and the press effect is applied to it. Label is white with a fill colour, otherwise the text colour of the adaptive glass surface.

**Content placement.** Icon and label are centred as a group on the press-effect rectangle's centre; the group width and icon size are multiplied by the press scale, and the label is drawn scaled by the same factor around its own centre.

**States.** Rest; hover (cursor becomes pointer; only plain and on-glass variants show hover — glass does not); pressed (press effect at strength 1); focused (focus ring around the press-effect rectangle with the button's corner); disabled (press strength 0, not focusable, no click, 40 % opacity); selected (accent fill, white label).

**Interaction.** Click sensing: a click is reported on release inside. Pressing and releasing outside does not click. Enter/Space click when keyboard-focused. `changed` is never set.

**Accessibility.** Role button. Name = label, or the icon's name when the label is empty. Selected state when selected. Focusable unless disabled.

**Edge cases.** Empty label and no icon gives an empty square. An explicit width smaller than the content is honoured (content overflows, centred).

**Tinted-material helper** (public function): takes a material and a colour and returns the tinted glass described above.

## A4. Button group

**Purpose.** A row of icon buttons sharing one piece of glass.

**Input.** A list of (icon, tooltip text). Returns the index of the clicked item, if any.

**Metrics.** Height = control height + 4 (40). Each cell is (height + 4) wide (44) and full height. Total width = 44 × n. Icon size 18.

**Behaviour.** Each cell senses clicks, is focusable, runs its own press effect at strength 1, and shows the tooltip (see A19) with its text while hovered. The shared glass (theme regular, capsule, adaptive) covers the whole row; while any cell's press amount exceeds 0.001 in magnitude the glass rectangle becomes the union of the row and that cell's press rectangle shrunk by 1 vertically, so the whole bar swells around the pressed item. Glass brightness = 0.02 × the largest press amount; glass glow = the strongest glow among the cells. Per cell: a capsule highlight in the adaptive surface's fill colour at opacity `0.8 × hover`, inset 4 from the cell; the icon at `18 × scale` centred on the cell's press rectangle, in the adaptive surface's text colour.

**Accessibility.** One button node per cell named by its tooltip text.

**Edge cases.** An empty list allocates zero width and draws an empty glass capsule of zero width. Always draws glass, also on a glass surface. No focus ring is drawn although cells are focusable.

## A5. Split button

**Purpose.** A round floating action button that, when clicked, splits into several tinted round "drops" to its right; all pieces are one fused glass surface, so they part and merge like liquid.

**Input.** A main icon and a list of (icon, colour). Returns the index of the clicked drop in the frame it is clicked.

**Metrics.** Diameter 52, gap 12. Allocated size: width `52 + 64 × n`, height 52. The main button occupies the leftmost 52 × 52. Icon size 22.

**State.** Open flag (stored). Clicking the main button toggles it. Clicking a drop reports it and closes.

**Motion.** Drop *i* (0-based) has a progress spring toward 1 when open, 0 when closed, tuning `(0.40 + 0.055 i, 0.72)` (motion-mapped) — each drop leaves a little later than the one before and overshoots slightly. With `t` = progress and `c = clamp(t, 0, 1)`:

- centre x = main centre x + `64 × (i + 1) × t` (overshoot allowed), centre y = main centre y;
- diameter = `52 × (0.45 + 0.55 c)`;
- tint = the item colour at alpha `0.62 × c`;
- hit area = the drop's rectangle while open, nothing while closed; click sensing only while open;
- each drop has its own press effect (strength 1 open, 0 closed) on its current rectangle.

**Fusion.** Let *lead* = the largest clamped progress and *tail* = the smallest. Fuse radius = `22 × smoothstep(0, 0.25, lead) × (1 − smoothstep(0.55, 0.96, tail))`. So the pull between pieces exists only while they are in motion: 0 while all drops sit inside the main one, rising as the first leaves, and exactly 0 again once the last has parted. (Unit test in the reference system: fuse is 0 before opening, exceeds 10 at some point during opening, and is exactly 0 about two seconds after the click.)

**Painting.** One glass group (theme regular, adaptive) of capsule shapes: the main button's press rectangle plus every drop. Brightness `0.02 × max(main amount, 0)`; glow = the strongest of all pieces. The main icon is drawn in the adaptive text colour: if it is the plus icon it is drawn as two strokes 2.4 wide and 8.5 × scale half-length that rotate by `45° × r`, where `r` is a spring toward 1 when open (bouncy tuning) — the plus turns into a cross; any other icon is drawn at `22 × scale` without rotation. Each drop's icon: opacity and size factor from `q = clamp((t − 0.35) / 0.5, 0, 1)`; drawn white at alpha q, size `22 × scale × (0.6 + 0.4 q)`.

**Accessibility.** Main: button named by the icon name, with expanded state. Drops: buttons named by their icon names, present only while open. Nothing is registered as focusable.

**Edge cases.** No items: a plain 52 round glass button that toggles a flag. Always draws glass.

## A6. Link and hyperlink

**Purpose.** Text that behaves like a link. The hyperlink variant additionally asks the host to open a URL in the browser when clicked.

**Metrics and look.** Body size, medium weight, accent colour; allocated size = text size. While hovered an underline grows from the left: a line 1.2 thick, 1 above the bottom edge, length `width × u`, opacity u, where u follows hover with snap tuning. Cursor: pointer. Focus ring with corner radius 4.

**Interaction.** Click sensing; focusable. **Accessibility.** Role link, name = label.

## A7. Slider

**Purpose.** Choose a number in a range by dragging a thumb along a track. While held the thumb is a clear lens, so the end of the filled track stays visible under the finger.

**Options.**

| Option | Default |
|---|---|
| value, range (inclusive) | required |
| step | none (continuous) |
| width | available width clamped to 80–420 |
| scale `k` | 1 (enlarges track and thumb) |
| tint (filled part) | accent |
| thumb colour (at rest) | surface thumb colour |
| track colour (empty part) | surface strong fill |

**Metrics.** Thumb rest 37 × 24 × k; lifted 50.4 × 34.6 × k. Track height 7.2 k, full width, vertically centred. Widget height = `max(24 k + 8 k, min(control height, 32))` = 32 at defaults. The thumb centre travels from `18.5 k` to `width − 18.5 k` (the thumb stays inside the track). Hit target: the whole allocated rectangle.

**Value mapping.** `span = max(hi − lo, 1e-6)`. Position for value v: `x0 + (x1 − x0) × clamp((v − lo) / span, 0, 1)`. Value for pointer x: `lo + span × clamp((x − x0) / max(x1 − x0, 1), 0, 1)`; with a step s: `clamp(lo + round((v − lo) / s) × s, lo, hi)`.

**Pointer.** Drag sensing. On the press frame: if the pointer is within `0.6 × lifted width` of the thumb's current centre, the offset is remembered (grabbing the thumb does not move it); otherwise the offset is 0 and the value jumps to the pointer. While held the value follows the pointer continuously (minus the offset). Dragging past an end clamps the value while the thumb itself overshoots by `rubber(overshoot, 10 k)`.

**Keyboard.** When focused: Right or Up adds one step, Left or Down subtracts one, clamped to the range. The step is the configured step, or span / 40 when continuous. Keys are consumed.

**Assistive technology.** A "set number" request sets the value clamped to the range. Increment/decrement requests arrive as Right/Left key presses with focus moved to the slider.

**`changed`** is set whenever the value differs from its value at the start of the frame, from any source.

**Cursor.** Grab while hovered or held.

**Motion.** Thumb target = position of the (possibly snapped) value plus the rubber overshoot. Follow tuning: while held and continuous, `(0.085 + 0.16 × smoothstep(0.4, 1.6, gap), 0.92)` where gap = |thumb − target| / lifted width — tight under the finger, looser while catching up after a press far from the thumb; otherwise (stepped, or not held) `(0.30, 0.82)`. Raised while held. Deformation per A2.

**Painting order.** Track (circular corners) in the track colour; filled part from the track's left edge to the thumb centre, never shorter than the track height, in the tint; step dots; thumb glass. Step dots appear only when there is a step and `n = round(span / step)` is between 1 and 12: n + 1 dots of 2 k × 2 k, black at 16 % alpha, at each step position on the centre line. Focus ring around the thumb, capsule.

**Accessibility.** Role slider with numeric value, minimum, maximum and step. It has no text of its own; the application names it (or a settings row does, see A28).

**Edge cases.** Zero-width range does not divide by zero. A value outside the range is drawn clamped and is not modified until the user interacts. Stepped sliders snap the thumb with the looser spring.

## A8. Stepper

**Purpose.** Minus and plus buttons on one capsule that change an integer by one.

**Options.** Value (integer) and inclusive range. No others.

**Metrics.** 92 × 32. Left half is minus, right half plus. Icons 16. A vertical divider 1 thick at the middle from 8 below the top to 8 above the bottom, in the label colour at 16 % alpha.

**Interaction.** Each half senses clicks and has its own press effect (strength 1). Minus subtracts 1, plus adds 1; assistive decrement/increment requests on the stepper do the same; a "set number" request sets the rounded value. The result is always clamped to the range. `changed` on the returned response (which belongs to the whole stepper and otherwise only reports hover) is set when the value differs from the start of the frame.

**Look.** The surface is the union of the 92 × 32 rectangle and any half whose press amount exceeds 0.001. On glass: capsule in the surface fill colour, label colour = surface text. On content: theme regular glass, adaptive, brightness `0.02 × max(amounts)`, glow = the stronger half's; label colour from the adaptive surface. A half that cannot go further (value at that end of the range) draws its icon at 30 % opacity but is not otherwise disabled.

**Accessibility.** One spin-button node (value, min, max, step 1) plus two button nodes named "Decrease" and "Increase". Not in the Tab order.

## A9. Drag value

**Purpose.** A compact numeric field changed by dragging sideways.

**Options.**

| Option | Default |
|---|---|
| value | required |
| speed (value change per point of movement) | 0.1 |
| range | the whole float range |
| decimals shown | 1 |
| suffix | empty |

**Metrics.** Text = value formatted with the given decimals plus suffix, body size, medium weight. Size: `max(text width + 26, 64)` × 30. Corner radius 9.

**Interaction.** Drag sensing; focusable. While held: value += horizontal pointer delta × speed, clamped. While focused: Right adds speed, Left subtracts speed (per key press; see Part F on repeats). "Set number" requests set the clamped value. `changed` when the value differs from the start of the frame. Cursor: horizontal resize while hovered or held.

**Look.** Press effect at strength 0.6. A fill in the surface fill colour whose opacity is multiplied by `1 + 0.6 × hover`, in the press rectangle; text centred, scaled by the press scale, in the surface text colour. Never glass. Focus ring radius 9.

**Accessibility.** Role spin button; numeric value, min, max, step = speed; value text = the formatted string.

## A10. Toggle (switch)

**Purpose.** On/off switch with an optional label.

**Options.** Value; label (default empty); tint when on (default green); scale k (default 1).

**Metrics.** Track 60 × 27 × k, capsule. Thumb rest 36 × 23 × k, lifted 52 × 35 × k (the lifted lens overhangs the track). Inner padding 2 k: thumb centre travels from `2k + 18k` to `60k − 2k − 18k`. Row height = 27 k + 4. Label: body size, regular weight, surface text colour, left-aligned, vertically centred; when present it adds its width + 12.

**Layout.** In a vertical layout a labelled toggle takes the full available width with the label at the left and the track at the right edge. In a horizontal layout, or without a label, it takes only track width (+ label). The track is always right-aligned in the allocated rectangle and snapped to pixels.

**Interaction.** Drag sensing on the whole row (label included); focusable; cursor pointer.

- On release: if the pointer moved more than 4 horizontally from the press point, the new value is "on" if the thumb's current position is past the midpoint of its travel; otherwise (a tap) the value flips.
- Space or Enter while focused flips it (keys consumed). An assistive click flips it.
- `changed` when the value differs from the start of the frame.

**Motion.** Drag target from the shared helper with limit 5 k. A press without movement only lifts the thumb where it is: the drag target is used only once the pointer has moved more than 3 horizontally from the press point; otherwise the target is the home position of the current value. Follow tuning (0.14, 0.9) while actually dragging, (0.32, 0.80) otherwise. Raised while held. When the value changes while the lift is below 0.3 (tap, keyboard), the lift is bumped to 0.31 so the thumb hops into its lens form for the trip and sets down on arrival.

**Look.** Track filled with the surface strong fill; over it the tint at opacity `t`, where t = thumb position normalised to 0–1 along its travel (so the colour follows the thumb, including during a drag). Thumb glass per A2 with the surface thumb colour. Focus ring around the track (capsule). Same on glass and on content.

**Accessibility.** Role switch, name = label, toggled state.

## A11. Checkbox

**Purpose.** A box that is checked or not, with a label.

**Metrics.** Box 22 × 22, corner radius 7. Gap 9. Label body size. Allocated: `(22 + 9 + label width)` × 28.

**Interaction.** Click sensing on the whole row; focusable; a click flips the value and sets `changed`. Cursor pointer.

**Motion.** Press effect at strength 0.8; the box side is `22 × (1 + 0.12 × amount)`. A check progress `t` follows the value with tuning (0.32, 0.62) (motion-mapped; overshoots).

**Look — the well.** On glass: a flat fill blending from the surface strong fill to the accent by clamp(t). On content: theme regular glass modified to refraction 8, depth 7, shadow × 0.8, shadow radius 6, shadow y 2, dark edge 0.24, tinted with the accent at alpha `0.92 × clamp(t)`; adaptive; brightness `0.02 × max(amount, 0)`; glow from the press effect.

**Look — the tick.** Drawn stroke by stroke in white, 2.3 thick, through three points relative to the box centre: (−5, 0.4) → (−1.5, 4) → (5.2, −4). With `q = clamp(1.1 t, 0, 1)`, nothing is drawn below q = 0.02; the first stroke is drawn to fraction `min(q / 0.4, 1)`; the second to fraction `clamp((q − 0.4) / 0.6, 0, 1)`.

Label in the surface text colour, vertically centred, 9 right of the box. Focus ring around the box, radius 7.

**Accessibility.** Role checkbox, name = label, toggled state.

## A12. Radio button

**Purpose.** One choice of a group. The plain widget only *shows* selected or not; the layout shorthand takes the group value and this option's value, shows it selected when they are equal, and on click assigns the option to the group value, setting `changed` only if it was different.

**Metrics.** Same row as the checkbox (22 circle, gap 9, height 28). Dot diameter `8.5 × t`.

**Motion and look.** Press effect 0.8, circle grows like the checkbox box. Progress t with tuning (0.34, 0.55). Well as for the checkbox but with a capsule shape. A white dot of diameter `max(8.5 t, 0)` at alpha clamp(t). Focus ring capsule.

**Accessibility.** Role radio button, name = label, toggled state.

## A13. Segmented control

**Purpose.** Pick one of a few options. The selected label is drawn inside the thumb and seen through it, so it bends at the lens rim while the thumb moves.

**Options.**

| Option | Default |
|---|---|
| selected index, labels | required |
| width | natural width |
| scale k | 1 |
| thumb colour | white on a light surface; grey 0.42 when surface darkness > 0.5 |
| track colour | surface fill |
| fit | off (equal segments); on = each segment as wide as its label needs |

**Metrics.** Height 34 k. Font 12.8 k; unselected labels medium weight, the selected rendering semibold. Natural segment width = semibold label width + 36 k. Natural total: equal mode = widest natural × n; fit mode = sum of naturals. Final width = `min(requested or natural, max(available width, 60))`. Equal mode: each segment = width / n. Fit mode: naturals scaled proportionally to fill the width.

**Thumb sizes.** A resting-width value follows (smooth tuning) the width of the segment nearest the thumb's target, so the thumb changes width smoothly between segments of different widths. Inset = `max(round(0.5 k × ppp), 1) / ppp` — half a point rounded to whole pixels, at least one pixel, identical above and below. Rest size = (segment width, 34 k − 2 × inset). Lifted size = (segment width × 1.07 + 4 k, 34 k × 1.34).

**Interaction.** Drag sensing on the whole control; focusable; cursor pointer.

- The selected index is first clamped to the last valid index.
- Drag target from the shared helper, travel from the first segment's centre to the last's, limit 8 k.
- On release: if the pointer moved more than 4 horizontally from the press point, select the segment whose centre is nearest the thumb's current position; otherwise select the segment containing the pointer (or the nearest one if outside).
- Focused: Right selects the next, Left the previous, clamped (no wrap). Keys consumed.
- An assistive click on a segment's node selects that segment.
- `changed` when the index differs from the start of the frame.

**Motion.** Target = drag target, or the selected segment's centre. Follow tuning (0.13, 0.9) while dragging after the press frame, else (0.36, 0.80). Raised while held. A change with lift below 0.3 bumps the lift to 0.31 (hop into the lens for the trip).

**Painting order.**

1. Track: capsule over the whole control in the track colour.
2. Unselected labels (medium weight, surface secondary colour at 78 %) centred in every segment, masked to the *outside* of the thumb shape.
3. Thumb face: a capsule in the thumb colour at opacity blend(1 → c, lift), where c = blend(0.68 → 0.92, tintAboveDefault) is how much of the face remains under the fully lifted lens.
4. Selected-style labels (semibold; black on light surfaces blending to white by surface darkness) centred in every segment, scaled by `1 + 0.15 × lift`, masked to the *inside* of the thumb shape. Because all labels are drawn in both styles and masked by the thumb, a thumb between two segments shows parts of both labels in the selected style.
5. Lens glass on top: the thumb glass of A2 with these changes — no tint, blur 0, refraction × 0.72, depth × 0.55, dispersion × 0.06, dark edge × 0.10, inner glow × 1.9, shadow × 0.48, shadow radius × (1 + 0.7 lift), shadow y × (1 + 0.9 lift), shadow tint × 0.3, saturation 1, light and dark range floors 0. It refracts the face and labels painted beneath it.
6. Focus ring around the whole control (capsule).

Masks added inside an already-masked region (for example a fading scroll area) combine with the outer mask.

**Accessibility.** One node per segment: role tab, name = its label, selected state. The control itself has no node.

**Edge cases.** No labels: treated as one empty segment. Selected index out of range: clamped. Narrow available width: shrinks to it (not below 60) and labels may overlap their segments.

## A14. Tab bar

**Purpose.** A floating glass bar of icon-and-label tabs. The selection rests as a flat shade; while pressed or travelling it lifts into a large clear *blob* that stands proud of the bar.

**API.** Built from a selected index and a list of (icon, label); shown at an explicit centre point with an explicit identifier, directly on the window (not inside a layout region), on the *bar* layer. Returns true when the selection changed.

**Metrics.**

| Quantity | Value |
|---|---|
| distance between tab centres (pitch) | 77 |
| resting selection pill | 86 × 54 |
| bar padding around the pill | 4 |
| lifted blob | 112 × 77 |
| bar size | `(77 × (n − 1) + 86 + 8)` × 62 |
| blob overhang beyond the bar, top and bottom | 7.5 each |
| icon | 23, centred 7.5 above the tab centre |
| label | 10.5 semibold, centred 14.5 below the tab centre |

Neighbouring pills overlap slightly because the pill is wider than the pitch. The bar rectangle is snapped to pixels. Tab i's centre is at `4 + 43 + 77 i` from the bar's left edge.

**Interaction.** Drag sensing on the bar; focusable; cursor pointer.

- Index clamped to valid range first.
- Drag target via the shared helper between the first and last tab centres, limit 10.
- Nearest tab for position x: `round((x − first centre) / 77)` clamped.
- Release: moved more than 4 horizontally → nearest tab to the blob's current position; otherwise nearest tab to the pointer.
- Focused: Right/Left move the selection, clamped. An assistive click on a tab's node selects it.
- Change with lift below 0.3 bumps lift to 0.31.

**Motion.** Follow tuning (0.12, 0.94) while dragging after the press frame, else (0.30, 0.90). Flex = blob preset adjusted by the blob material's liquidity. Raised while held. The corner of the selection shape is a *stretched capsule* whose base is the undeformed size from A2 and whose exponent blends 2.18 → 2.3 with lift, so the deformation squeezes the shape as a whole and a tall blob keeps flat top and bottom. The blob follows the pointer without overshooting the ends of the bar beyond the rubber limit, stretches wide as it lands, and settles without a wobble.

**Bar press.** A press value follows "held" with tuning (0.30, 0.74), floored at 0. The whole bar, contents included, scales about its centre by `(1 + 0.040 × press, 1 + 0.030 × press)`; tab x-positions scale with it. Off under reduce motion.

**Glow.** A value toward 1 while held (tuning (0.16, 1.0)) and 0 after ((0.5, 1.0)). Its position is the pointer clamped to the bar's body while held, and stays where it was on release, fading there. Bar glass glow strength = value × blend(0.5 → 0.2, backdrop darkness); blob glow strength = value × blend(0.45 → 0.12, darkness).

**Painting order.**

1. Bar glass: theme regular, capsule, adaptive, brightness `0.03 × press`, with the glow.
2. Resting selection: the selection shape filled with black at alpha blend(0.09 → 0.50, darkness), multiplied by `max(0, 1 − 1.5 × lift)` — slightly darker than the bar on light glass, much darker on dark glass; it disappears early in the lift.
3. Milk: the selection shape filled with (white blending to grey 0.30 by darkness) at alpha `0.85 × veil × lift`, where `veil = 0.75 × clamp(glass tint, 0, 1)`, or 1 under reduce transparency. At the clearest setting the blob is pure glass; toward tinted it gains a milky body.
4. All icons and labels in the adaptive text colour, masked to the outside of the selection shape.
5. Blob lens glass: the theme blob material with refraction × (1 − 0.55 veil), pinch × (1 − 0.6 veil), dispersion × (1 − 0.7 veil), inner glow + 0.10 veil; presence = lift; highlight rotation from A2; with the glow.
6. All icons and labels again in the accent colour (blended 15 % toward white when backdrop darkness > 0.5), scaled by `1 + 0.18 × lift` about each tab centre, masked to the inside of the selection shape.
7. Label warp: a second glass with the theme blob-labels material (refraction × (1 − 0.55 veil), dispersion × (1 − 0.7 veil)), same shape and presence, masked to the bar body inset by 3.5 with a 6-point feather on every side — so the labels bend only over the bar, and the caps that stand proud belong to the lens alone.
8. Focus ring: 2.5 stroke in the accent, 3.5 outside the bar body, capsule.

**Accessibility.** One node per tab: role tab, name = label, selected state, rectangle = the pill-sized cell at that tab.

**Edge cases.** No tabs: treated as one (an 94 × 62 bar with nothing in it). The bar is not clipped by any region.

## A15. Text edit (single line, multi-line, password, search)

**Purpose.** A text field with caret, selection, clipboard, undo/redo and input-method composition.

**Options.**

| Option | Default | Meaning |
|---|---|---|
| text | required | the edited string |
| hint | empty | placeholder shown while the field is empty |
| icon | none | drawn at the start of the field |
| password | off | every character is shown as a bullet (U+2022) |
| rows | 1 | values above 1 make a multi-line field that wraps and accepts Enter; 0 is treated as 1 |
| width | available width clamped to 80–420 | |
| search | off | sets the icon to the magnifier and adds a clear button |

Shorthands: a one-line field with a hint; a search field with a hint.

**Metrics.** Font: body size. Line height = `ceil(1.28 × font)` (18 at 14). Height: control height (36) for one row; `line × rows + 22` for multi-line. Shape: capsule for one row, corner radius 16 for multi-line. Text inset: 14 from the left (36 with an icon), 14 from the right (34 while the clear button is shown). Vertical: one row is centred; multi-line has 11 above and below. Icon: 16, centred 22 from the left edge, on the centre line (one row) or on the first line (multi-line), in the surface secondary colour. Clear button: a 20 × 20 hit area centred 19 from the right edge, drawn as a 17-diameter disc in the tertiary colour with a 12 close icon (black when the surface darkness is above 0.5, else white); shown only in search mode while the text is not empty.

**Look.** On glass: a fill in the surface fill colour with opacity multiplied by `1 + 0.4 × hover`. On content: theme regular glass with blur raised to at least 4; adaptive for one-row fields, not adaptive for multi-line. Text in the surface text colour; hint in the tertiary colour when the shown text is empty and nothing is being composed. Text is clipped to the inset rectangle grown by 2 on every side.

- *Selection*: per line, a rectangle of radius 3 in the accent at alpha `0.30 × f`, drawn only when the focus progress `f` exceeds 0.01 (f follows focus with smooth tuning).
- *Caret*: 2 wide, from 1 below the line top to 1 above its bottom, radius 1, accent colour. Blink: visible for the first 0.56 s of every 1.06 s cycle, measured from the last caret activity (press, key, typed text). Always visible while composing.
- *Focus outline*: a stroke 2 wide, 2 outside the field, in the accent at alpha `0.55 × f`. This is the field's own indicator and appears for pointer focus too; the generic focus ring is not used.
- *Hover*: progress with snap tuning; cursor becomes the I-beam.

**Focus.** A press on the field focuses it. Escape, or Enter in a one-row field, removes focus. The field is in the Tab order.

**Caret movement** (only while focused and not composing; every key press resets the blink). "Word" modifier = Ctrl or Alt. Shift extends the selection (the anchor stays), otherwise the anchor follows the caret.

| Key | Effect |
|---|---|
| Left / Right without Shift, with a selection | collapse to the selection's start / end |
| Left / Right | one grapheme cluster; with the word modifier, to the previous word start / next word end (Unicode word boundaries) |
| Up / Down, multi-line | to the same x on the line above / below; above the first line → start of text; below the last → end of text |
| Home / End | start / end of the current hard line (delimited by newline characters) |
| Up / Down, one row | start / end of the whole text |

**Editing keys.**

| Key | Effect |
|---|---|
| Backspace / Delete | delete the selection; without one, delete one grapheme backward / forward, or one word with the word modifier |
| Enter, multi-line | insert a newline |
| Enter (one row), Escape | drop focus |
| Cmd/Ctrl+A | select all |
| Cmd/Ctrl+Z | undo; with Shift, redo |
| Cmd/Ctrl+Y | redo (not on macOS) |
| Cmd/Ctrl+C | copy the selection to the clipboard (host command); nothing without a selection; disabled for password fields |
| Cmd/Ctrl+X | copy then delete the selection; disabled for password fields |

"Cmd/Ctrl" is the platform command modifier. Paste arrives as typed text from the host.

**Typed text.** All text received in the frame is inserted at once, replacing the selection. Control characters are dropped, except newline in multi-line fields.

**Pointer.** While held (and not composing) the caret follows the pointer by hit-testing the laid-out text, taking the scroll offset into account; on the press frame without Shift the anchor moves too, so dragging selects and Shift+click extends. A double click selects the word at the caret. While held and focused a frame is requested continuously so dragging past the edge keeps scrolling.

**Scrolling inside the field.** One row scrolls horizontally, multi-line vertically. After every frame the offset is adjusted by the minimum needed to keep the caret inside the inset rectangle, then clamped to `[0, content − view]`.

**Undo history.** Per field, at most 200 steps; the oldest is discarded beyond that. Every edit is classified: *insert* (exactly one grapheme typed with no selection), *delete* (Backspace/Delete removing at most 4 bytes), *other* (anything else: multi-character input, paste, cut, newline, clearing, deleting more than 4 bytes, assistive set-value). A new undo step is recorded before an edit unless it merges with the previous one. Merging requires all of: kind is insert or delete; same kind as the previous edit; less than 1.2 s since it; the caret is where the previous edit left it; and the history is not empty. Typing whitespace ends the current run, so the next character starts a new step — typing therefore undoes a word at a time. Any new edit clears the redo stack. Undo and redo restore text, caret and anchor. If the application changes the string between frames, the field's history starts over.

**Input-method composition.** While focused in a non-password field and the platform reports a composition string, key handling and pointer caret placement are suspended (keys belong to the input method). The composition is displayed in place of the selection, with an underline 1.4 thick, 2 above the line bottom, in the text colour at 80 %; the caret sits at the composition's reported cursor (or its end). The string itself is not modified until the input method commits, which arrives as ordinary typed text. Every focused frame the field reports the caret rectangle (1 wide, one line high) to the engine so the candidate window opens beside it.

**Frame requests.** A focused, idle field does not draw every frame: it asks for a single frame at the next blink edge (at most 0.56 s away).

**Assistive technology.** Role: password input, multi-line text input, search input (when the icon is the magnifier) or text input. Name = the hint. Value = the shown text (bullets for passwords). A set-value request replaces the whole text, puts the caret at the end, and is one undo step.

**`changed`** is set when the string differs from its content at the start of the frame.

**Clear button.** A click empties the text as one undo step and focuses the field. Accessibility: a button named "Clear text".

**Edge cases.** Caret and anchor are clamped to the text length and moved back to a character boundary every frame (the application may have shortened the string). Password offsets are mapped between characters and bullets. An empty last line after a newline is laid out once, so the caret appears on the correct line immediately. Very long text scrolls; it never widens the field.

## A16. Popup

**Purpose.** A glass bubble that grows out of an anchor rectangle while a named "popup open" flag is set in the engine, and flows back into the anchor when it closes. Menus, combo boxes, context menus and the colour picker are built on it.

**Inputs.** Identifier (whose open flag it follows), anchor rectangle, width, and a content closure.

**Size.** Width as given. Height = content height + 16, measured each frame and remembered; before the first measurement a height of 60 is assumed. When the measured size changes by more than 0.5 another frame is requested.

**Placement** of the fully open rectangle: its top edge aligns with the anchor's top (it covers the anchor) if it fits below — that is, if `anchor bottom + 6 + height ≤ screen bottom − 8` — or if it would not fit above either (`anchor top − height < 8`); otherwise its bottom edge aligns with the anchor's bottom (it grows upward). Horizontally: left edges align if the anchor's centre is in the left half of the screen, otherwise right edges align. Finally it is clamped inside the screen inset by 8.

**Open/close sequence.**

- A shape spring (a rectangle: centre and size) starts at the anchor and moves to the open rectangle; when closing it returns to the anchor. Opening: position tuning (0.36, 0.80), size tuning (0.40, 0.72). Closing: both (0.30, 0.95). Precision 0.01. Motion-mapped.
- A progress value `t` goes 0 → 1 with tuning (0.30, 1.0) opening and (0.24, 1.0) closing; clamped to 0–1 for use.
- Glass presence = `smoothstep(0, 0.4, t)`. The control that opened the popup fades its own surface and label by `1 − presence`, so the two cross over instead of the bubble lingering over the button.
- Material = blend from theme regular to theme thick by t. Corner radius = blend(half the anchor height → 22, t), never more than half the current shape height. Not adaptive.
- Content opacity = `smoothstep(0.30, 0.85, t)`. Content is always laid out at its full-size position, shifted by 0.6 × (current shape centre − final centre), clipped to the shape inset by 1, with 8 padding on every side and a spacing of 2 between items. It is laid out while open or while its opacity exceeds 0.01.
- Content blur ("coming into focus"): a blur of radius `10 × (1 − smoothstep(0.30, 0.95, t))` over the shape inset by 1, mixed in at the glass presence so it fades with the bubble and never outlasts it. Skipped below radius 0.5 or presence 0.001.
- The bubble is finished and removed when it is closing and either nothing is moving or t has fallen below 0.01.
- If the anchor moves (scrolling, a dragged window) the bubble is carried along by the same offset.

**Input.** The bubble blocks pointer input to what is beneath it. While open, and not in the frame it opened or the one after, a press outside the union of the bubble and the anchor closes it; Escape closes it (the key is consumed). The popup does not close itself when an item is clicked — the caller does.

**Layer.** Popup order, one layer per popup. The content's surface is glass with the thick material's (non-adaptive) darkness.

**Helper.** "Popup progress" for an identifier returns t while the popup is live, else 0.

## A17. Menu button, menu item, combo box, context menu

### Menu item

**Options.** Label; icon (none); shortcut text (empty; purely a label); checked (false); destructive (false).

**Metrics.** Full available width × 36. Hover highlight: corner radius 14, surface fill colour at opacity = hover progress (snap). Content starts 12 from the left: icon 18 centred 9 further in, then the label 30 after the start (label at 12 without an icon). Label body size, medium weight. From the right edge inward: 12 padding; a 16 check icon centred 8 in from there when checked (then 24 further in); then the shortcut text in caption size, secondary colour, right-aligned. Destructive items draw label, icon and check in red.

**Interaction.** Click sensing; focusable; cursor pointer. Additionally, *press-slide-release*: if the pointer is released over the item, the press started elsewhere more than 12 away, and the menu's content opacity is above 0.6, the item reports a click — so one can press the menu button, slide to an item and let go. Focus ring radius 14.

**Accessibility.** Role menu item, name = label, selected when checked.

### Menu button

**Options.** Label (empty for icon-only); icon; chevron (off) — an up/down chevron at the end, as on a combo box; menu width (230); minimum width (0) — when set and there is a label, the label starts at the left instead of being centred.

**Metrics.** Height = control height. Label body size, semibold. Icon 17, gap 7, chevron slot 18 (chevron icon 15, centred 18 from the right edge, secondary colour). Width with a label = `max(text + icon + gap + chevron + 30, minimum width)`; without a label = height (round). Left-aligned content starts 15 from the left.

**Behaviour.** A click opens the popup if it is closed (it does not toggle; closing is by outside press, Escape or the caller). The button's press rectangle is the popup's anchor, and the popup's width is `max(menu width, button width)`. The button fades by `1 − presence` as the popup forms. On content: theme regular glass, adaptive, with the press effect and presence = that fade. On glass: surface fill at opacity `fade × (1 + 0.5 × hover)`. Content scaled by the press scale. Focus ring capsule.

**Returns** the button's response; its id is what the caller passes to close the popup.

**Accessibility.** Role combo box with a chevron, otherwise button. Name = label, or the icon name, or "Menu". Expanded state.

### Combo box

**Options.** Selected index, option labels, width (180) used for both the button's minimum width and the menu.

**Behaviour.** A menu button with a chevron whose label is the selected option (index clamped; empty string when there are no options). The menu lists every option as a menu item, the current one checked. Clicking an item closes the menu, stores the index, and the function returns true only if the index actually changed.

### Context menu

**Inputs.** The response of a target widget, a width, content. When the target reports a secondary click, the pointer position is remembered (the target's centre if the pointer is unknown) and the popup opens. The anchor is an 18 × 18 square centred on that point, so the menu forms at the pointer; it fades out together with its shape and leaves nothing behind.

## A18. Colour picker

**Purpose.** A colour swatch that opens a picker.

**Swatch.** 46 × 30 capsule of theme regular glass tinted with the colour at 95 % alpha and tint-follow 0.4; press effect (strength 1) supplies rectangle, brightness and glow. Click toggles its popup. Focusable; cursor pointer. Always glass.

**Picker popup.** Width 244 (content 228 after padding), items stacked with spacing 2:

1. *Saturation/value pad*, 212 × 140, corner radius 14: the pure hue as base; a white-to-transparent gradient left to right; a transparent-to-black gradient top to bottom. While held: saturation = pointer x fraction, value = 1 − pointer y fraction, both clamped. The handle is centred on the current (s, v): a ring of diameter `20 + 14 × lift` with a 2-wide white (95 %) stroke and theme lens glass inside; lift follows "held" with press tuning.
2. *Hue bar*, 212 × 22 hit area; the visible track is inset 6 vertically (10 high), capsule, drawn as six equal segments each a horizontal gradient between consecutive hues at saturation 0.95, value 1. While held: hue = `clamp((x − left − 8) / (width − 16), 0, 0.999)`. Handle: theme lens glass capsule `(26 + 8 lift) × (20 + 8 lift)` centred on the hue.
3. A caption showing the colour as `#` followed by hexadecimal digits.

The colour is rewritten from (hue, s, v) only while the pad or the bar is held.

**Hue memory.** The widget remembers the hue separately, because black, white and greys have none. When the colour was changed from outside, the remembered hue is updated from it only if its saturation exceeds 0.01.

**`changed`** when the colour's packed value differs from the start of the frame.

**Accessibility.** Role colour well, name "Color", value `#RRGGBB`.

## A19. Tooltip

**Purpose.** A small bubble naming a control after the pointer rests on it. Requested each frame the anchor is hovered; a response has a convenience method that does so and returns the response.

**Timing.** The rest timer restarts whenever the tooltip was not requested in the previous frame. Nothing is shown while a pointer button is down. After 0.45 s of rest it fades in over 0.16 s (linear time, smoothstep-eased).

**Look.** Text 12, medium weight; bubble = text size + (22, 13), capsule, theme thick glass with shadow radius 14 and shadow y 5, presence = eased progress; it scales from 0.9 to 1.0 about its centre as it appears. Text in the glass surface's text colour at the same opacity.

**Placement.** Centred horizontally on the anchor, 8 above it; if that would put its top closer than 6 to the top of the screen, 8 below instead; clamped inside the screen inset by 6. Tooltip layer. Empty text shows nothing.

## A20. Toast

**Purpose.** A short message at the top of the window, queued through the context with an optional icon and a text. No widget call is needed; the engine draws the queue each frame.

**Lifetime.** A toast is shown for 2.6 s from the first frame it is drawn. At most the three newest are shown; older ones are dismissed immediately. A toast is dropped from the queue once its time is over and its progress has fallen to 0.01.

**Layout.** Slots stack downward from y = 24 with a pitch of 54; only shown toasts take a slot. Full size = `(text width + 40 + 28 if it has an icon) × 46`, centred horizontally. Text 14 semibold; icon 19, its centre 9 right of the content's left edge; the text starts 28 right of it.

**Motion.** Progress `p`: toward 1 while shown with tuning (0.46, 0.70), toward 0 with (0.30, 1.0); the slot's y follows with smooth tuning; all motion-mapped. Width = blend(46 → full width, p); height = blend(34 → 46, min(p, 1.1)); centre y = blend(−30 → slot y + 23, p); never smaller than 8 × 8. So a toast starts as a small drop above the top edge, falls in and widens with a slight overshoot. Content opacity = `smoothstep(0.45, 0.95, p)`.

**Look.** All toasts are one glass group (theme thick, capsules, fuse radius 5 so neighbours merge like drops), shadow radius 22, blur 6, not adaptive. Toast layer.

**Frame requests.** While anything moves, frames are requested; a resting toast requests one frame at the moment the earliest toast is due to leave.

**Accessibility.** None declared.

## A21. Modal and alert

### Modal

**Purpose.** A centred glass panel over a dimmed window with caller-supplied content. Called every frame with a mutable open flag so it can animate out.

**Geometry.** Width as given; height = content height + 40 (measured, minimum 80 before measuring; a change of more than 0.5 re-runs the frame's layout). Corner radius 30. Content padding 20 on every side.

**Sequence.** Progress `t` toward 1 with tuning (0.42, 0.72) when opening (overshoots), toward 0 with (0.28, 1.0) when closing; motion-mapped. Nothing is drawn when closed and t < 0.004. With `k = clamp(t, 0, 1)`:

- dim: black at alpha `0.28 k` over the whole window (extended 64 beyond every edge);
- panel: theme thick glass with blur × 1.4, presence k, scaled about the window centre by blend(1.16 → 1.0, t) — it settles inward from slightly large;
- content: laid out at final size and position (not scaled), opacity `smoothstep(0.35, 1.0, k)`;
- content blur: radius `10 × (1 − smoothstep(0.35, 1.0, k))` over the panel inset by 2 (corner 28), mixed at k.

**Input.** A full-window click-sensing blocker on the modal layer makes everything beneath unreachable. Clicking the dim does *not* close a modal. Escape sets the flag to false. While closing, the content is disabled.

### Alert

**Inputs.** Identifier, open flag, title, message, button labels. Returns the index of the clicked button and closes itself when one is clicked.

**Layout.** A modal 300 wide, content centred: the title as a subheading (17 semibold); the message in body size, centre-aligned, secondary colour; 8 of extra space; then all buttons in one row with a gap of 10, each `(available width − 10 × (n − 1)) / n` wide. The last button is prominent, the others plain glass buttons (drawn as fills, since they sit on glass).

## A22. Sheet

**Purpose.** A panel that rises from the bottom edge and can be flicked away.

**Inputs.** Identifier, open flag, width, height, content.

**Geometry.** Horizontally centred; its bottom edge rests 14 above the window bottom. Corner radius 34. Travel distance = height + 40. A grabber (40 × 5 capsule, tertiary colour) is centred 12 below the top edge. Content area: 24 from the sides, 34 from the top, 20 from the bottom, clipped to the sheet body.

**Sequence.** Offset `y` (1 = fully below the edge, 0 = open) follows its target with tuning (0.42, 0.82), or (0.08, 1.0) while being dragged; motion-mapped. Target: 1 when closed; when open, drag distance ÷ travel. Top edge = `window bottom − height − 14 + y × travel`. Nothing is drawn when closed and y > 0.998. With `k = clamp(1 − y, 0, 1)`:

- dim: black at alpha `0.22 k`;
- body: theme thick glass with presence `max(k, 0.4)`; when pulled above its resting place (y < 0) the body's bottom edge extends downward by the same amount, so the sheet stretches instead of leaving a gap;
- content blur: radius `10 × (1 − smoothstep(0.5, 1.0, k))`, mixed at k, over the body inset by 2 (corner 32) — only while not dragged, so the content stays sharp under the finger.

**Input.**

- Grab strip: the top 34 of the sheet senses drags. While held, drag distance = pointer y − press y; downward 1:1, upward through `rubber(d, 24)`.
- On release: if the drag distance exceeds 28 % of the height the sheet closes; the drag distance resets to 0 either way.
- Clicking the dim (anywhere outside the sheet) closes it. The sheet body blocks input to what is under it.
- Escape closes it.

## A23. Window

**Purpose.** A draggable, foldable floating glass window.

**Options.** Title (also its identity — titles must be unique); initial position (80, 80); width (280); optional open flag — when given, a close button appears and the window shows only while the flag is true.

**Geometry.** Height follows the content: title bar 46 + content + 18 bottom padding (measured; changes above 0.5 re-run layout). Corner radius 26. Content inset 18 from each side, starting directly below the title bar. Title: 14 semibold, centred in the title bar. Buttons: 24 × 24 round hit areas centred vertically in the title bar — fold button 24 in from the right edge, close button (if any) 24 in from the left edge; icons 13.

**Sequence.** Open progress `k`: tuning (0.44, 0.70) opening, (0.26, 1.0) closing; hidden when closed and k < 0.005. The body scales about its centre by blend(0.82 → 1.0, k) (exactly unscaled once k is within 0.001 of 1); glass presence k; title, buttons and content opacity `smoothstep(0.3, 0.9, k)`. Fold progress: tuning (0.40, 0.80); height = blend(full → 46, fold); content opacity additionally × (1 − fold) and content is skipped entirely above fold 0.995; content is clipped to the current body. All motion-mapped.

**Interaction.**

- The title bar senses drags. On press the grab offset is remembered; while held the window's top-left follows the pointer 1:1 (no spring). The title-bar rectangle is clamped inside the screen every frame. The position is snapped to pixels.
- A double click on the title bar toggles folding. The fold button toggles folding (chevron up when open, down when folded). The close button sets the open flag false.
- The whole body blocks clicks to what is beneath, and clicking a window raises it above other windows.
- While closing, content is disabled.

**Rigidity.** The window is rigid: everything in it moves as one. Lifting only deepens the shadow: with a held value following "dragging" (smooth tuning), shadow strength × (1 + 0.35 held) and shadow y × (1 + 0.3 held). Controls inside keep their relative positions exactly while the window is dragged fast with direction changes (reference unit test: the horizontal offsets of a slider thumb, switch thumb and segmented thumb from the window body change by at most about 1 point over a 40-frame erratic drag).

**Buttons' look.** Capsule in the glass surface's fill colour with opacity × (1 + hover), press effect at strength 1, icon scaled with it.

**Material.** Theme thick, not adaptive. Window layer. **Accessibility.** None declared for the window, its title or its buttons.

## A24. Panel

**Purpose.** A glass panel at a fixed rectangle above the content — sidebars, toolbars.

| Option | Default |
|---|---|
| identifier, rectangle | required |
| corner | radius 28 |
| material | theme thick |
| padding | 14 |
| adaptive | off (enable for small panels) |
| layer order | bar |

The rectangle is snapped to pixels. The panel blocks pointer input beneath it (hover sensing). Content is laid out in the rectangle inset by the padding, on a glass surface whose darkness comes from the prepared glass. The closure's result is returned. Panel identifiers must be unique within the window.

## A25. Region

A plain part of the window with no surface of its own: a layout region on the content layer at a given rectangle with a given identifier. Its surface is content, light or dark per the theme. Returns the closure's result. It does not clip and does not block input.

## A26. Progress bar

**Purpose.** A bar that fills from left to right. Flat, one colour, not glass.

| Option | Default |
|---|---|
| value (0–1) | required; clamped |
| height | 6 |
| tint | accent |
| track colour | surface strong fill |

**Metrics.** Width = available width clamped to 60–460. Capsule track; capsule fill.

**Motion.** The displayed value follows the given one with tuning (0.5, 1.0).

**Small values.** Nothing is drawn for a displayed value at or below 0.0005. With `fw = width × value`: fill height = `min(height, max(fw, height / 2))`, fill width = `max(fw, fill height)`, vertically centred. So below the bar's height the fill shrinks into a dot rather than squashing its round ends.

**Accessibility.** Role progress indicator, numeric value in 0–1. Hover sensing only.

## A27. Gauge

**Purpose.** A ring that fills clockwise from the top, with a short label in the middle.

| Option | Default |
|---|---|
| value (0–1), label | required |
| diameter | 64 |
| tint | green |
| ring thickness | 11 % of the diameter, clamped to 1 … 60 % of the radius |
| largest label font size | 22 % of the diameter |
| label padding (label to inside of ring) | 9 % of the diameter, not below 0 |

**Look.** Full ring in the surface fill colour. Progress arc with round caps starting at 12 o'clock, clockwise, coloured along its length from the tint blended 20 % toward white to the tint. The arc is drawn only for a displayed value above 0.001 and its sweep is limited to `2π − 0.35 × thickness / (radius − thickness / 2)` so the two round caps never merge when nearly full.

**Label fitting.** The label is semibold in the surface text colour, centred. Room = `max(radius − thickness − padding, 1)`. The label's box is taken as (width, 0.74 × height) — glyphs fill about three quarters of the line — and its half-diagonal must not exceed the room. If it does, the font size is multiplied by room ÷ half-diagonal, rounded *down* to a half point, and never below 7.

**Motion.** Displayed value follows with tuning (0.6, 0.85).

**Accessibility.** Role meter, name = label, numeric value 0–1.

## A28. Spinner

**Purpose.** Activity indicator for work of unknown length.

**Options.** Diameter (default 24).

**Look.** Eight round-capped spokes at 45° steps starting at 12 o'clock, each from 46 % to 86 % of the radius, thickness 10 % of the diameter, in the surface text colour. A "head" moves around the spokes clockwise at 1.1 revolutions per second. Each spoke's alpha = `0.12 + 0.62 × (1 − age)^1.8`, where age (0–1) is how far behind the head the spoke is, going around. It requests a frame every frame while shown. No accessibility node.

## A29. Navigation list

**Purpose.** A vertical list of icon-and-label rows with a sliding highlight, for sidebars. Takes a selected index and a list of (icon, label); returns true when the selection changed.

**Metrics.** Rows are the full available width × 38 with a gap of 2 (pitch 40). Icon 18, centred 22 from the left; label starts 42 from the left; body size; semibold when selected, medium otherwise. Row and highlight shape: capsule.

**Selection on press.** Rows use *press* sensing: a row is selected the moment the button goes down, not on release. When the selection changes the list asks the engine to run the frame's layout again before it is shown, so content drawn *before* the list in the same frame already shows the new page.

**Highlight.** A single capsule in the surface strong fill, drawn behind the rows, whose top follows `selected index × 40` with tuning (0.34, 0.78) (motion-mapped, precision 0.01). It stretches along its way: with `s = min(0.9 × |velocity in rows per second|, 9)` it grows by 0.35 s above and below and narrows by 0.2 s on each side.

**Row look.** Hover fill: surface fill colour at opacity `0.7 × hover`, where hover (snap) applies only to unselected rows. The icon colour blends from the text colour to an accent by a selected progress (snap); that accent is the theme accent blended toward white by 35 % × surface darkness. The label stays in the text colour. Cursor pointer. Focus ring capsule per row.

**Keyboard.** Each row is focusable; Enter/Space on a keyboard-focused row selects it. There is no arrow-key navigation.

**Accessibility.** Each row: role tab, name = label, selected state.

**Edge cases.** An empty list draws only the highlight capsule at the top. An out-of-range index selects nothing and puts the highlight where that row would be.

## A30. Settings row

**Purpose.** A row of a settings list: optional coloured icon, a title, and controls at the trailing end.

**Options.** Title; optional icon with a background colour.

**Metrics.** Full available width × 40. Icon badge: 28 × 28, corner radius 8, starting at the row's left edge, filled with a vertical gradient from the colour blended 14 % toward white (top) to the colour (bottom), with a white 17 icon; the title then starts 40 from the left. Title: body size, surface text colour, vertically centred.

**Trailing controls.** Laid out as a horizontal row, vertically centred, right-aligned by remembering the width they used in the previous frame; the first frame (no remembered width) asks for a re-layout. They never start closer than 16 to the end of the title.

**Accessibility.** A label node for the title. Every accessibility node created by the trailing controls that has no name of its own receives the title as its name, so a switch, slider or stepper in a settings row needs no extra naming.

## A31. Section

A titled card: a card (A32) whose first item is the title in body size + 1 (15), semibold, surface text colour, followed by the caller's content. The title is inside the card so it stays readable over any wallpaper.

## A32. Card

**Purpose.** Groups content on a rounded, nearly opaque surface. Cards are content, not glass.

**Metrics.** Full available width; corner radius 20; padding 18 left and right, 16 top and bottom; height = content height + 32 (remembered from the previous frame; the first frame asks for a re-layout). Fill: white at 86 % alpha on light surfaces; grey 0.13 at 88 % alpha when the surface darkness exceeds 0.5. The content keeps the surrounding surface kind (controls on a card on a content page still draw real glass).

A related container, the *glass panel in the flow*, has the same metrics but a corner radius of 24 and draws non-adaptive glass in a material given by the caller; its content is on a glass surface, so controls inside draw as fills.

## A33. Scroll area

**Purpose.** Scrolling with smooth wheel steps, elastic ends and overlay scroll bars.

**Variants.** Vertical (default); horizontal (children placed side by side, vertically centred on the area's height); both axes (children stacked vertically in a column of the given content width, or as wide as they need).

| Option | Default | Meaning |
|---|---|---|
| id | "scroll" | needed when one layout region holds more than one area |
| height | remaining height of the layout | |
| width | remaining width | |
| content width | none | vertical: the content column is at most this wide and is centred, while the bar stays at the area's own edge; both-axes: the width of the content |
| bar inset | 4 | distance of the bars from the area's edges (not below 0) |
| fade (top, bottom) | 0, 0 | content dissolves over this distance at those edges |
| fade sides (left, right) | 0, 0 | same for the horizontal edges |
| insets (top, bottom) | 0, 0 | space kept free for floating bars; content can scroll under them |

**Wheel routing.** The engine delivers wheel movement to the innermost area under the pointer that scrolls on that axis. A horizontal row inside a vertical page therefore leaves the vertical wheel to the page and takes sideways movement itself. Holding Shift turns vertical wheel movement into horizontal. Only the part of the area inside the current clip takes the wheel. A disabled region takes none.

**Motion per axis.** A target offset and a displayed offset. Wheel movement is subtracted from the target (a wheel delta of −100 scrolls content 100 toward the start). The displayed offset follows the target with tuning (0.17, 1.0), precision 0.01 (not motion-mapped). The offset used for positioning content is snapped to whole pixels.

**Elastic ends.** When the target is past either end by `o`: it is first replaced by end + `rubber(o, L)` with L = 46 (0.5 under reduce motion), and then the remaining overshoot decays each frame by a factor `exp(−11 × dt)`, snapping to exactly the end once below 0.4. Frames are requested while past an end. Net effect: scrolling into an end gives a little and returns to exactly the end.

**Content size.** Measured each frame (content extent plus top and bottom insets on the vertical axis); a change above 0.5 requests a frame. Maximum offset = max(content − view, 0).

**Clipping.** Content is clipped to the view on the axes that scroll. On an axis that does not scroll, 30 points of extra room are left on each side so shadows and pressed glass that swells are not cut off.

**Edge fades.** If any fade is set, a feathered mask over that clip rectangle is applied. Each edge's feather is its configured distance multiplied by `clamp(distance scrolled away from that edge / 24, 0, 1)`, and is zero when that axis cannot scroll (maximum offset ≤ 0.5). So content at the very start is not faded at the top; the fade grows in over the first 24 points of scrolling. Masks created by widgets inside combine with it.

**Row virtualisation.** A second entry point takes a row height and a row count and calls the content closure with the range of rows to draw. Stride = row height + the region's spacing. First row = `floor(max(visible top − top inset, 0) / stride)` capped at the count; the range holds `ceil(view height / stride) + 2` rows, capped at the count. Space for the skipped rows is inserted before the closure runs, and the total height `count × stride − spacing` is reserved afterwards, so the scroll bar and extents behave as if every row existed. Each row must be exactly the stated height. Cost depends on the view height, not the list length.

**Reveal on focus.** When a widget inside receives focus from the keyboard or an assistive technology, each scrolling axis moves its target by the smallest amount that brings the widget's rectangle inside the view with a margin of 12 (the view is reduced by the top/bottom insets); if the widget is larger than the view its leading edge wins. The result is clamped to the valid range.

**Scroll bars** (overlay, per scrolling axis, only when the maximum offset exceeds 1).

- Track extent: vertical from `top + max(top inset, 6)` to `bottom − max(bottom inset, 6)`; horizontal from `left + 6` to `right − 6`, or `right − 14` when a vertical bar is also present. No bar is shown if the track is shorter than 8.
- Thumb length = `view / content × track`, at least `min(28, track)` and at most the track; while overscrolled it shrinks by 0.6 × overshoot, not below 12. Position proportional to offset ÷ maximum.
- Thickness 4, growing to 7 (snap tuning) while hovered or dragged; capsule; placed *bar inset* from the edge. Colour: black at 38 % blending to white at 45 % by surface darkness.
- Hit area: the thumb's length × (10 + bar inset) from the edge. Dragging it sets the offset directly and immediately (no spring), keeping the grab point.
- Visibility: opacity follows (tuning (0.3, 1.0)) whether the area moved within the last 0.9 s or a bar is hovered or dragged. A resting visible bar requests a single frame at the moment it is due to start fading instead of drawing every frame.

**Saving and restoring.** Two functions, given the layout region and the area's id: read the current target offset as a 2-D vector; jump to an offset (negative components become 0; target and displayed offset are both set, with no animation). The setter must be called before the area is shown in that frame.

**Edge cases.** An area shorter than its bar shows no bar and must not fail. Content shorter than the view does not scroll and shows no bar or fade. Scroll position is kept in widget state, so an area left for less than the engine's retention time returns to where it was.

## A34. Drag source

**Purpose.** Makes its content draggable, carrying a payload of any clonable type to a drop zone that accepts that type.

**Inputs.** An identifier (combined with the enclosing region's id; a second entry point takes a final id used as-is, so an item that can move between lists keeps one identity in all of them), the payload, and a closure that draws the content. The closure runs once for the item's place in the layout (the *slot*) and, while lifted, a second time for the lifted copy.

**State machine.**

| Phase | Entered when | Slot | Lifted copy |
|---|---|---|---|
| idle | — | fully visible | none |
| pressed | button down on the item | fades toward 28 % as lift rises | drawn exactly over the slot, offset by pointer movement since the press |
| dragging | pointer has moved more than 6 from the press point, and no other drag is running | same | follows the pointer, keeping the grab offset |
| landing | released (drop or not), or drag cancelled | hidden entirely | flies to the slot's current rectangle |
| arrived | copy's centre within 1 point of the slot's centre | hidden until the lift has sunk | sets down |
| idle | lift below 0.004 and nearly still | visible again, in a single frame | removed |

Because the copy sits exactly on the slot at the press point, the transition from press to drag shows no jump; because the slot stays hidden until the copy has set down, the item is never seen twice.

**Motion.**

- Lift: toward 1 while held, dragging, or landing-but-not-arrived; tuning (0.22, 0.74) going up, (0.24, 0.8) going down; motion-mapped.
- While carried the copy is placed directly (no spring) and its velocity is tracked as a running blend (35 % of each new sample).
- On release the copy's position spring starts with that velocity, capped at 2600 points per second, and flies to the slot with tuning (0.36, 0.84) for position and (0.3, 0.9) for size, precision 0.01 — it keeps the speed it had and curves into place.
- Once arrived and with lift below 0.3 the copy is drawn exactly on the slot rectangle (whole pixels).

**Lifted copy look.** Drawn on a shared layer in the tooltip order (above everything). A glass plate (theme regular, adaptive) extends `10 × clamp(lift, 0, 1.2)` beyond the item on every side, corner radius `12 + 6 × lift`, shadow strength × (1 + 0.6 lift), presence = lift. The content is drawn over it with opacity `smoothstep(0, 0.5, lift)` (full opacity while landing). The content uses the plate's surface colours when lift > 0.35 and the slot's own surface colours below that, so handing over to the slot shows no colour change.

**Response.** The slot's response with drag sensing; `changed` is true while this item is the one being dragged. Cursor: grab while hovered and not dragging.

**Cancel.** Escape during a drag cancels it; the item lands back in its slot.

## A35. Drop zone

**Purpose.** A region that accepts dropped payloads of one type.

**Inputs.** Identifier, minimum size, content closure, and the payload type. Returns the closure's result and, in the frame a matching payload is released over it, the payload.

**Behaviour.** The zone is as large as its content but at least the minimum size. While a payload *of its type* is dragged over it, it lights up: a rounded rectangle (radius 14) 4 larger than the zone on every side, filled with the accent at 10 % and stroked 2 wide at 65 %, both multiplied by a progress that follows "over" with snap tuning (drawn above progress 0.005). Zones react only to their own payload type, so different kinds of draggable things on one screen do not mix. Only the first zone to ask receives a given drop.

## A36. Reorderable list

**Purpose.** A vertical list whose items can be dragged into a new order; the other items move apart to show where the dragged one will land.

**Inputs.** Identifier, a mutable list of hashable items, a closure drawing one item. Returns true in the frame the order changed. Item identity is derived from the item's hash, so equal items need something that tells them apart.

**Behaviour.**

- Every item is a drag source whose payload names the list and the item's index.
- When a drag from this list starts, a gap exactly as tall as the dragged item plus one spacing opens *instantly* at the item's own position, so nothing moves at first. The dragged item itself takes no space in the layout while dragged (it is still processed, invisibly, because its drag source draws the lifted copy).
- Between the remaining items there are `n` possible slots, each with an animated gap (smooth tuning) that is open (full height) at the current target slot and 0 elsewhere. Gaps below 0.25 take no space.
- Target slot = the number of other items whose *original* centre (their position with the gaps removed) lies above the lifted copy's centre. If the pointer is outside the list's reach — the union of the items' rectangles grown by 48 horizontally and by 28 + gap height vertically — the target is the item's original place.
- Releasing inside the reach moves the item to the target slot, closes all gaps instantly (the item now fills the open one) and returns true. A drag that ends without a drop (released outside, or Escape) also resets the gaps instantly; the item returns to its place.

## A37. Collapsing section

**Purpose.** A title row that shows or hides the content below it.

**Options.** Title (also part of its identity); default-open (false) — only consulted the first time the section is seen.

**Metrics.** Header: full available width × 30. Chevron: two strokes 2.1 thick in the secondary colour forming a ">" about 5 wide and 10 tall, centred 8 from the left; it rotates by `90° × t` to point down. Title: body size, semibold, starting 22 from the left. Body: indented 22, starting 4 below the header.

**Interaction.** Click sensing on the header toggles; focusable (Enter/Space); cursor pointer; focus ring radius 8.

**Motion.** Progress `t` follows the open state with tuning (0.40, 0.84). The body is laid out at full height whenever t > 0.002 (and once initially to measure it), clipped to the revealed height `measured height × max(t, 0)` — with 40 points of extra clip room once t > 0.98 so shadows are not cut — and drawn at opacity `clamp((t − 0.15) / 0.85, 0, 1)`. The layout advances by exactly the revealed height with no extra spacing, so the section shrinks all the way to the header without stalling one spacing short or jumping. The first measurement asks for a re-layout so opening starts without a jump.

**Accessibility.** Role button, name = title, expanded state.

## A38. Table

**Purpose.** A simple table with a header row; columns share the width equally.

**Inputs.** Header labels and rows of strings.

**Metrics.** Column width = available width ÷ number of header labels (at least 1). Header row 28 high, 12 semibold, secondary colour. Body rows 34 high, body size, text colour. No gap between rows. Cell text is left-aligned at its column's left edge and vertically centred. Under every row (header included) a separator 1 thick in the separator colour. Body rows show a hover highlight: surface fill at opacity `0.8 × hover` (snap), radius 8, extending 8 beyond the row on both sides.

**Edge cases.** Cells beyond the header's column count are still drawn at further column offsets; long text is not clipped or wrapped. No accessibility nodes; rows are hover-only.

## A39. Image

**Purpose.** Shows an image previously uploaded to the engine.

**Options.** Image id, size in points, corner (default square). The whole image is stretched to the rectangle with no tint. Hover sensing only. No accessibility node. The layout shorthand takes id, size and corner.

## A40. Labels and text helpers

All place text at the layout cursor, allocate exactly the laid-out size, and return a response whose only live field is `hovered`. In a vertical layout, text without an explicit wrap width wraps at the region's width (at least 10); in a horizontal layout it does not wrap.

| Helper | Size | Weight | Colour | Accessibility role |
|---|---|---|---|---|
| label | body (14) | regular | text | label |
| secondary | body | regular | secondary | label |
| caption | caption (12) | regular | secondary | label |
| strong | body | semibold | text | label |
| heading | title (24) | bold | text | heading |
| subheading | 17 | semibold | text | label |
| styled text | caller's style and colour | | | label |

The accessibility name is the text.

## A41. Separator

A thin line across the layout direction in the surface separator colour. In a vertical layout: full available width × 1. In a horizontal layout: 1 wide and 60 % of the row height (the row height taken as at least 20) tall, vertically centred.

## A42. Layout helpers that widgets rely on

Not widgets, but part of what the showcase and tests exercise: horizontal row (start, centred, right-aligned; children vertically centred; alignment uses the row's size remembered from the previous frame); fixed-width vertical column; centred column of a maximum width; scope (a group placed like one widget, returning its rectangle; a variant takes an explicit id); equal-width grid of n columns with a gap; padded block; layout in an explicit rectangle; row in an explicit rectangle; explicit space; reserve (minimum used size); enabled/disabled block; hidden block. Exact layout rules are in the engine document.

---

# Part B — Test inventory

## B1. Interaction tests (no GPU)

These drive widgets through the context only: begin a frame with a window size, a scale, a time and a list of input events; run the UI code; end the frame. No renderer is involved.

**Harness.** Window 800 × 600, 1 pixel per point, 1/60 s per frame. After each frame, while the context reports that it wants a re-layout, the same frame is run again with no events (at most 3 extra times). Helpers: *idle n* (n empty frames); *click p* (move to p; button down; button up; one empty frame — four frames); *drag a→b* (move to a; down; 20 frames of linear movement to b; 30 idle frames; up; one empty frame). Unless noted, widgets are in a region at (50, 50) sized 600 × 500, so the first widget's top-left is (50, 50).

**Button**

1. A glass button clicked once and then pressed inside but released far outside reports exactly one click; its width exceeds 40.
2. A bare click-sensing rectangle that changes application state when clicked leaves the context wanting another frame right after the release, so content that changes without any animation is drawn at once.
3. A button inside a disabled block reports no click when clicked.

**Slider**

4. A 300-wide slider over 0–1 starting at 0.5: dragging from x = 200 to far beyond the right end gives exactly 1.0; then dragging from near the right end to x = 0 gives exactly 0.0 (clamping at both ends, thumb grab included).
5. A 300-wide slider over 0–10 with step 2.5: dragging from x = 68 to x = 210 yields exactly 5.0 (snapping).

**Toggle**

6. An unlabelled toggle in a horizontal row: a click at its position turns it on; then a drag from its right part leftward by about 52 turns it off.

**Segmented control**

7. A 300-wide control with three segments starting at index 0: a click at x = 300 selects index 2; a drag from x = 300 to x = 200 selects index 1; then Tab (focus arrives) followed by Left selects index 0.

**Tab bar**

8. A four-tab bar centred at (400, 500): pressing on the first tab (x = 285) and dragging 154 to the right selects index 2.

**Text edit**

9. Click a 300-wide field; type "Hello glass"; with the command modifier press A then C — a clipboard-copy host command containing "Hello glass" is issued; release the modifier and type "X" (replaces the selection); type "YZ"; press Left then Backspace. The text is "XZ".
10. Click a field; type "o", "n", "e", " ", "t", "w", "o", "o" one frame each; press Backspace; then undo four times and redo twice. The values after each step are: "one twoo", "one ", "", "", "one ", "one twoo" — the Backspace is a step of its own, typing undoes a word at a time, an undo with nothing left changes nothing, redo restores in order. (The value is read through the field's accessibility node.)
11. A field holding "ab": click at its end; send a composition "にほ" with a cursor; press Backspace (ignored, the key belongs to the input method); the context has an input-method caret area; then end the composition and commit "日本". The text is "ab日本" and `changed` was reported exactly once.
12. A focused field with text, left idle for 60 frames, does not want a repaint; a repaint deadline exists, lies in the future and is at most 0.56 s away.

**Menus and popups**

13. A 160-wide combo box with three options: click it; wait 60 frames; click the second row of the open menu (at y = region top + 8 + 38 + 18, i.e. 8 padding, one 36 row plus 2 spacing, half a row); wait; click where the third row was. The selection is index 1 — the menu closed after the pick and the last click picked nothing.
14. A menu button with one item: click to open, wait, click far outside → closed; open again, wait, press Escape → closed.

**Scroll area**

15. A 200-high area with 30 labels: with the pointer over it, a wheel event of −100 moves the first row up by 100 (±1) after 60 frames; then ten wheel events of +500 followed by 120 idle frames bring the first row back to exactly its starting y (±0.6) — overscroll returns to the end.
16. A vertical area containing a 60-high horizontal area of 40 buttons followed by rows: with the pointer over the row, a horizontal wheel of −150 moves the row's first button 150 left (±1) and leaves the page still (±0.5); with Shift held a vertical wheel of −100 moves the row a further 100 left; without Shift a vertical wheel of −80 moves the page 80 up and leaves the row where it was.
17. A 300-high virtualised list of 100 000 rows of height 24: initially the drawn range starts at 0 and has fewer than 20 rows; after 50 wheel events of −2000 the range starts at or beyond row 90 000 ÷ (24 + default spacing) and still has fewer than 20 rows.
18. Twenty buttons in a 200-high area: button 14 starts below the view; after pressing Tab 15 times (60 idle frames after each), button 14 lies entirely inside the view.
19. Same layout with accessibility on: a focus request from an assistive technology on the node named "Button 17" brings button 17 entirely inside the view.

**Modal**

20. With an alert open over a page, clicking where a button on the page is reports no click on that button.

**Idle**

21. A page with a button, a slider, a labelled toggle, a segmented control and a progress bar, plus a tab bar: after dragging the slider and moving the pointer to a far corner, 240 idle frames later the context does not want a repaint — an idle window stops drawing.

**Window**

22. A 240-wide window at (100, 100) with a close button: drag its title bar by (100, 100); then a click 24 in from its new left edge at title-bar height closes it (the close button moved with the window).

**Accessibility**

23. With accessibility on, a page with a button "Save", a slider (step 0.1, named "Volume" by the application), a toggle "Wi-Fi" and a text field with hint "Name": the tree has a button named "Save", a slider named "Volume", a switch with toggled = false and a focusable text input. Then: a click request on the button → one click; an increment request on the slider → value 0.5 becomes 0.6; a click request on the switch → on; a set-value request "Ada" on the field → text "Ada". The exported tree has at least 5 nodes.
24. With accessibility off, no nodes are recorded.

**Drag and drop**

25. Two buttons "a" and "b" as drag sources (payload = index) in a 200-wide column, next to a 200 × 200 drop zone for that payload type: dragging the second item onto the zone delivers its index once; the application moves it; the lists end as ["a"] and ["b"].
26. A reorderable list [1, 2, 3, 4] of buttons: dragging item 1 from its centre down to 4 above the bottom of the third item and releasing gives [2, 3, 1, 4].
27. Same list: pressing item 1 and dragging it down to 30 below the top of item 3, then holding for 40 frames: item 2 sits where item 1 was, item 3 where item 2 was, and item 4 has not moved (each ±1) — the others make room.

**Navigation list**

28. A page region drawn *before* a sidebar region containing a two-row navigation list: in the very frame the button goes down on the second row, the selection is 1 and the page (drawn earlier in that frame) already shows 1.

**Hidden content**

29. A region with a button and a scroll area of 20 labels, all inside a hidden block: a click on the button's place and Tab + Enter do not click it; the context does not want a repaint; more than 10 text layouts are cached (the text was shaped).

**State retention**

30. A value stored under an id is still retrievable after 2000 further frames (about 33 s at 60 Hz) in which it was not touched — beyond the frame limit but within the time limit.

## B2. Unit tests located with the widgets

**Split button.** 31. The fuse radius of a two-drop split button is 0 before opening, exceeds 10 at some frame while the drops part, and is exactly 0 by frame 120 after a click.

**Thumb.** 32. Area conserved once lifted (see A2). 33. Turning around stretches and squeezes within bounds (see A2). 34. The blob stretches, keeps its area and settles within 24 frames without a wobble (see A2). 35. The rubber-band function never exceeds its limit.

**Text edit.** 36. Grapheme stepping treats a multi-code-point emoji as one unit in both directions, and the previous-word step from the end lands on the start of the last word. 37. Replacing a selection (0–5 of "hello world" with "bye") gives "bye world" with the caret at 3. 38. Clamping a caret beyond the end moves it to the end; clamping one inside a multi-byte character moves it back to the character's start. 39. Two characters typed 0.1 s apart merge into one undo step, a third typed after 5 s is a separate step; undo, undo restores "ab" then ""; a third undo reports nothing to do; two redos restore "abc".

**Window.** 40. Controls stay put inside a dragged window (see A23); the frame contains exactly four glass elements: window, slider thumb, switch thumb, segmented lens.

**Scroll area.** 41. An area 20 high holding 20 labels runs three frames without failing. 42. In a 1000-wide region, a vertical area with content width 400 places its first label at x = 300 (centred column). 43. Ten segmented controls inside an area with top and bottom fades: the first mask recorded is the area's fade with no parent, and every later mask has that mask as its parent.

---

# Part C — Showcase application

## C1. Shell

A single window titled "<product name> showcase", 1180 × 800 points, opening on the Player page.

- **Wallpaper** behind everything, covering the window while keeping the image's proportions (centre crop). The scene is extended 64 points past the right and bottom edges so glass at the border has something to bend, and the image is stretched into that border.
- **Sidebar**: a glass panel 232 wide, 14 from the left, top and bottom edges, corner radius 26, padding 12. Contents top to bottom: the product name as a subheading (padded 8 × 4); a navigation list of the eleven pages; and a footer occupying the bottom 190 points with spacing 6: a separator; caption "Glass: clear to tinted" and a slider over 0–1 bound to the theme's glass tint; caption "Appearance" and a full-width segmented control Auto / Light / Dark; caption "Wallpaper" and a full-width combo box of wallpaper names (plus "Dropped image" when one is in use).
- **Page area**: everything right of the sidebar plus a 14 gap, full window height. The page is drawn *before* the sidebar each frame.
- **Appearance**: Auto makes the theme dark exactly when the current wallpaper is marked dark; Light and Dark force it.
- **Dropped files**: an image file dropped on the window is decoded (JPEG or PNG), scaled to fit within 2400 × 2400, and becomes the wallpaper; a file that cannot be opened produces a toast with a warning icon and the error text.
- **Cover art**: twelve 280 × 280 generated images are uploaded at start-up.

**Standard page frame** (all pages except Player and Material Lab). The page region is inset 14 on the left and 10 on the right. It holds one vertical scroll area with fades of 36 at top and bottom and insets of 34 (top) and 40 (bottom); content is narrowed by 18 on the right for the bar, and item spacing is 14. First comes the page title: title size + 4 (28), bold, on a soft blurred shade (white at 55 % on light, black at 32 % on dark; a shadow of radius 18 behind the text grown by 10 × 2) so it reads over any wallpaper. Then a column of *sections*: titled cards, most with a one-line hint in body size − 1 and the secondary colour.

**Page transition.** When a different standard page is shown, an appear value restarts at 0 and runs to 1 with tuning (0.42, 1.0) (motion-mapped). The page is shifted down by `12 × (1 − appear)`, drawn at opacity = appear, and every section card is blurred by `8 × (1 − appear)` (corner 20) — the page slides up a little, fades in and comes into focus.

**Marks.** Pages record the rectangles of certain widgets under fixed names ("regular button", "split button", "volume slider", "wifi switch", "segmented control", "tab bar", "options menu", "toast button", "alert button", "sheet button", "long list", "task list", "todo list", "done list", "player content", "first album", "album back", "player tab bar"). The capture and bench scripts find widgets through these marks, so scripts survive layout changes.

## C2. Pages (in sidebar order, with their sidebar icon)

**1. Player (music note).** A music app: content scrolls below a floating mini player and tab bar. The page is an opaque sheet in the theme's window background colour (inset 14 at the top, right and bottom; corner radius 26) to which all content is clipped and masked.

- *Song view*: heading "New Releases"; a grid of 12 albums in `clamp(floor(width / 190), 2, 5)` columns with a 20 gap — square cover (corner 14) as wide as its column, bold title, secondary artist; heading "Made for You"; eight rows each with a 48 × 48 cover (corner 9), bold title and secondary artist in a 260-wide column, followed by a separator. Scroll area insets 24 top and 170 bottom, spacing 14, horizontal padding 26.
- *Album view*: opened by clicking a cover. A plain "New Releases" back button with a left chevron (Escape also goes back); a row with the 260 × 260 cover (corner 22) beside a 320-wide column: heading (song title), subheading (artist), secondary "Album, 2026", 8 of space, a prominent "Play" button with a play icon and a "Shuffle" button; then six numbered track rows (number in a 32-wide column, then the title) with separators.
- *Morph*: the cover travels between its grid cell and its place in the detail view using the engine's morph facility (same key, two views). While travelling it is drawn on a separate layer above the page with a shadow whose offset (up to 8) and opacity (up to 25 %) scale with how far it still is from its place (distance + size difference, ÷ 60, capped at 1), so landing has no visible step. Everything else in the view fades in (opacity = appear) and comes into focus (blur `8 × (1 − appear)`), appear running 0 → 1 with tuning (0.34, 1.0) each time the view changes; the covers themselves stay at full opacity.
- *Mini player*: an adaptive capsule panel of theme regular glass, 452 × 60, centred horizontally, its centre 134 above the window bottom. 38 × 38 cover (corner 9) at the left; bold title over caption artist; at the right three 42 × 42 round buttons (previous, play/pause, next; icons 22) with the press effect and a hover fill. Play/pause toggles; while playing a position value advances so that a full cycle takes 210 s (it is not displayed).
- *Tab bar*: five tabs (Home, New, Radio, Library, Search), centred horizontally, centre 61 above the window bottom.

**2. Buttons (drop).** Sections: *Styles* — regular with an icon, prominent, clear, plain, and a disabled button; *Sizes* — small, regular, large with an icon; *Tinted* — red, orange, green, teal, indigo, pink; *Icon buttons* — four icon-only buttons with tooltips showing the icon names, a large green tinted phone button, and a large heart that toggles its selected state (initially on); *Button groups* — a two-item (back/forward) and a four-item (share, copy, edit, more) group; *Split button* — a plus that splits into camera (orange), photo (green), music (pink) and mail (blue), each producing a toast with a check icon and its name; *Links* — one hyperlink to the project's home page.

**3. Sliders & Switches (sliders).** *Sliders* — each preceded by a 110-wide label, width `clamp(available − 200, 160, 360)`: Volume (0–1, initial 0.6), Brightness (orange, 0.35), "Rating: n" (0–8, step 1, purple, initial 3), Large (scale 1.8, pink, 0.5). *Switches* — Wi-Fi (on), Bluetooth (blue, off), Low Power Mode (orange, on), Large (scale 1.6, on). *Numbers* — a settings row "Copies" with the number and a stepper 1–10 (initial 3); a separator; a settings row "Line height (drag sideways)" with a drag value (speed 0.5, range 0–100, suffix " pt", initial 42).

**4. Segments & Tabs (layers).** *Segmented controls* — "For You / Library"; "Day / Week / Month / Year"; a fit-width control "All / Invitations / Photos / Files / Links". *Tab bar* — a 96-high space with a five-tab bar centred 230 from the section's left edge; it is only shown while its centre is inside the scroll clip. *On a glass panel* — a flow glass panel of theme thick material holding a segmented control, a slider and a labelled switch, demonstrating that controls take their colours from the glass below.

**5. Text Fields (keyboard).** *Search* — a search field. *One line* — a name field with a user icon (initial "Liquid") and a password field with an eye icon. *Several lines* — a five-row notes field with two lines of initial text. *Text styles* — heading, subheading, strong, a body paragraph that includes Arabic, Chinese, Devanagari and an emoji with a skin-tone modifier, secondary, caption.

**6. Menus & Pickers (ellipsis).** *Menus* — an "Options" menu button with a sliders icon: New Folder (folder icon, shortcut "Ctrl N"), Duplicate (copy icon, "Ctrl D"), Share (share icon), separator, "Sort by Name" / "Sort by Date" with a check on the active one, separator, destructive "Delete" with a trash icon; every item closes the menu. Beside it an icon-only ellipsis menu button with a 180-wide menu: Favorite, Download, Copy Link. *Combo box* — Small / Medium / Large / Extra Large, width 190, initial Medium. *Color picker* — the swatch (initial indigo), its hex value as a label, and a button tinted with the chosen colour. *Context menu* — a card up to 420 wide and 120 high with a diagonal gradient from the chosen colour to a hue-shifted companion (hue + 0.12, saturation 0.7, value 0.9); right-clicking it opens a 200-wide menu: Open, Rename, destructive Move to Trash.

**7. Feedback (bell).** *Checkboxes and radio buttons* — three checkboxes in a row (Notifications on, Sounds off, Badges on) and three radio buttons (Automatic, High, Low). *Progress* — a progress bar (0.62); a row with three 76-point gauges (the progress as a percentage; "Battery" 0.8 orange; "Disk" 0.35 blue), a spinner, and a "Change values" button that adds 0.37, 0.53 and 0.29 to the three values, wrapping past 1. *Toasts and alerts* — "Show Toast" (toast "Saved to Library" with a check icon) and "Show Alert" (alert "Delete Album?" / "The photos stay in your library." with Cancel and Delete; Delete produces a toast "Album deleted" with a trash icon). *Collapsing sections* — "Playback" (a sentence and a checkbox) and "About" (one secondary line). *Table* — three columns (Layer, Source, Samples per pixel) and three rows.

**8. Windows & Sheets (window).** One section with three buttons: "Inspector" and "Palette" toggle two floating windows; a prominent "Open Sheet" opens a sheet. The windows exist only while this page is shown: *Inspector* (300 wide, initially open) with a label, a slider, a labelled switch, a three-segment control and a Cancel / prominent Apply row; *Palette* (260 wide, initially open) with a four-column grid of tinted icon buttons (red, orange, green, blue), a sentence and a progress bar. The sheet (width min(520, window width − 28), height 330) holds a subheading, a secondary sentence, a slider and a switch; it is processed on every page so it can animate out.

**9. Lists & Drag (grid).** *Horizontal* — a 140-high horizontal scroll area with 28-point side fades holding 24 gradient tiles of 170 × 118 (corner 22, soft shadow, white name at the bottom left) cycling through eight named colour pairs. *Both directions* — a 200-high two-axis area with content width 1290: a 40 × 15 grid of 86 × 30 cells labelled A1 … O40 with hairlines. *100 000 rows* — a 220-high virtualised list of 100 000 rows of height 32: "Row n" at the left, a five-digit hexadecimal code at the right, every other row on a fill. *Reorder* — five task cards (40 high, corner 12, fill, three short grip lines at the right) in a reorderable list with spacing 6. *Drag between lists* — two equal columns "To do" (three cards) and "Done" (one card), each a drop zone of at least 150 height; cards are drag sources with an identity derived from the card's text (the same in both columns) and a payload of (column, index); a card dropped on the other column is appended there.

**10. Settings (gear).** *General* — settings rows with coloured icon badges, separated by separators: Airplane Mode (switch), Wi-Fi (switch), Bluetooth (switch), Volume (180-wide pink slider), Text Size (stepper 0–10). *Accessibility* — four rows whose switches edit the live theme: Reduce Transparency, Reduce Motion, Increase Contrast, Adapt Glass to Background.

**11. Material Lab (palette).** See C4.

## C3. Generated art

The showcase ships no image files. Wallpapers are computed per pixel at 1800 × 1200 (3:2), using all processor cores in horizontal bands, from coordinates normalised by the image height (x runs 0–1.5, y runs 0–1). Six are offered, in this order:

| Name | Marked dark | Description |
|---|---|---|
| Dunes | no | A sky gradient from blue through pale blue and peach to orange; a pale sun disc with a soft halo near the right; four overlapping layers of sine-shaped dune ridges from orange in the distance to deep plum in front, each darkening downward, with a thin bright highlight along the ridge line and faint ripple lines |
| Petals | no | A pastel diagonal gradient (pink-white through pink and lavender to light blue) with seven large flowers at fixed positions: scalloped petal outlines, a colour gradient from a saturated centre hue to a pale rim, faint radial veins and a yellow-to-amber centre disc |
| Aurora | yes | A night sky gradient; four wavy horizontal curtains (green, cyan, violet, pink) that glow softly downward and fall off sharply upward, with fine vertical streaks; sparse small stars from a hashed grid in the upper 62 %; a dark wavy hill silhouette along the bottom |
| Ribbons | yes | A warm grey vertical gradient crossed by seven black glossy tubes following sine paths, each with two bright specular stripes and a soft shadow below |
| Grid | no | A 16-per-height checkerboard of two light greys; every other cell holds a coloured dot whose hue is derived from the cell's coordinates; thin dark lines on the cell borders. A test pattern for refraction |
| Plain | no | A single light grey (`#D9D9D9`) |

Cover art: twelve square images. Each takes three colours from its index by stepping the hue 0.137 per index (offsets 0.92, 0.08 and 0.45), has a diagonal two-colour gradient, and one of four motifs chosen by index modulo 4: a sun disc with horizontal stripes in its lower half; wavy horizontal bands; concentric arcs centred near the bottom left; a broad diagonal band crossed by a thin white diagonal.

## C4. Material Lab

A lens to drag over the wallpaper, with a slider for every parameter of its material.

- **Lens**: a glass rectangle of height *size* and width 1.7 × size, corner radius 0.36 × size, adaptive, labelled "Drag me" (17 semibold, in the colour that suits its backdrop). Initial material: the clear preset; initial centre (620, 190); initial size 170. Dragging moves its target by the pointer delta, clamped to the page area. The drawn lens follows the target on a 2-D spring whose tuning depends on the material's liquidity `l`: response = blend(0.14 → 0.30, l), damping = blend(1.0 → 0.38, l). It stretches with its **speed** (unlike thumbs): per axis `min(|velocity| / 5000 × 2 l, 0.1 + 0.2 l)`; width × (1 + sx − 0.6 sy), height × (1 + sy − 0.6 sx). Highlight rotation = clamp(horizontal velocity / 2500, −0.5, 0.5). At liquidity 0 it follows like a rigid piece.
- **Panel**: a glass panel 374 high along the bottom of the page area (14 above the bottom edge, 14 short of the right edge), padding 18. First row: subheading "Material" and four small buttons — Regular, Clear, Thick, Lens — that replace the lens material with that preset. Then three columns (gap 26, row spacing 4) of captioned sliders (caption column 90 wide), 19 in all, in this order with these ranges:

| Parameter | Range | | Parameter | Range |
|---|---|---|---|---|
| Refraction | 0–80 | | Dark edge | 0–1 |
| Depth | 1–60 | | Light spill | 0–1 |
| Outer ring | 0–20 | | Inner glow | 0–1 |
| Dispersion | 0–0.5 | | Inner shade | 0–0.5 |
| Blur | 0–24 | | Shadow | 0–0.6 |
| Magnify | 0.6–2 | | Shadow color | 0–1 |
| Saturation | 0–2.5 | | Shadow size | 2–60 |
| Light floor | 0–0.95 | | Liquidity | 0–1 |
| Rim | 0–1 | | Lens size | 60–260 |
| Rim width | 0.3–4 | | | |

  (Read down the left pair first, then the right pair; the three on-screen columns hold 7, 7 and 5 sliders.) Last, a caption: "Last frame: UI x ms, GPU y ms, n render passes, m glass elements", with "GPU not measured" where the GPU cannot time frames and a suffix ", reduced quality" or ", low quality" when the frame was drawn below full quality.

## C5. Command-line flags

With no flag the showcase opens its window. Flags that take a folder default to `captures` when the value is missing. Any error is printed and the process exits with status 1. Precedence when several are given: compare, then bench, then capture, preview, motion.

| Flag | Effect |
|---|---|
| `--capture DIR` | Headless render of every page and a set of interaction stills, plus a timing report |
| `--preview DIR` | Headless render of the pictures and clip frames used for the project's preview folder |
| `--motion DIR` | Headless frame-by-frame recordings of selected motions at 60 frames per second |
| `--quality full\|reduced\|low` | Quality step used by the headless renders (any other value means automatic) |
| `--bench FILE` | Writes the frame budget of the showcase to FILE |
| `--compare BASE HEAD` | Compares two budgets (each a file or a comma-separated list of files); fails when HEAD is more than 15 % worse |

All headless modes step the application at a fixed 1/60 s. "Open page P on wallpaper W" means: set both, send a button-up and an Escape, move the pointer off-window, and settle for up to 1.5 s. Each page has a fixed capture wallpaper: Player and Text Fields on Dunes; Buttons, Menus, Feedback and Lists on Petals; Sliders and Windows on Aurora; Segments, Settings and Material Lab on Ribbons.

### `--capture`

Surface 1770 × 1170 pixels at 1.5 pixels per point (1180 × 780 points). Output:

- `page_00.png` … `page_10.png`: each page at rest.
- `report.txt` (also printed): a first line describing the graphics adapter and the size; then one line per page with UI time and encode time averaged over 30 steady frames, GPU time ("n/a" where unmeasurable), render passes, glass elements, shapes, thousands of pixels captured and thousands of pixels redrawn.
- Stills named `shot_NAME.png`:

| Name | What it shows |
|---|---|
| page_appear | 6 frames after switching from Buttons to Feedback |
| press | the regular button held for 30 frames |
| split, split_open | the split button 7 frames and a further 60 frames after a click |
| menu, menu_open | the Options menu 8 and a further 60 frames after a click |
| scroll | the Player page scrolled by 260 |
| album_morph, album | 8 and a further 60 frames after clicking the first album |
| tabs | the demo tab bar held on the first tab 16 frames, then dragged 124 right over 14 eased frames |
| switch | the Wi-Fi switch thumb pressed 16 frames, then dragged 16 left |
| alert_forming, alert | 9 and a further 51 frames after "Show Alert" |
| toast | 50 frames after "Show Toast" |
| sheet_forming, sheet | 10 and a further 60 frames after "Open Sheet" |
| lists | the Lists page scrolled down by 720 |
| reorder | the first task pressed 16 frames, dragged (10, 140), held 20 frames |
| drop | a "To do" card dragged over the "Done" list and held |
| adapt | Buttons with light appearance forced over the dark Aurora wallpaper (small glass turns dark) |
| tinted | Player with glass tint 1.0 |
| accessibility | Player with reduce transparency and increase contrast on |

### `--preview`

Surface 2360 × 1560 pixels at 2 pixels per point. Stills (`NAME.png`): five Material Lab shots (`lab-clear`, `lab-lens` — the lens preset scaled 3.2 —, `lab-thick`, `lab-regular`, each on Ribbons, and `lab-grid` — clear on Grid) with set lens positions and sizes; `player`; `player-blob` (the blob dragged from the first to the third tab and held); `player-dark` (on Aurora, scrolled 90); `buttons`, `segments`, `fields`, `feedback`, `windows`, `lists`, `settings`; `buttons-split` (split button open); `sliders` (volume slider held at 0.6); `menu` (Options open); `player-album` (album view).

Clips are written as numbered PNG frames `frames-NAME/0000.png …`, every second simulated frame (30 per second):

| Clip | Simulated frames | Gesture |
|---|---|---|
| tabs | 210 | press on tab 0 at frame 4; from frame 20 glide through tabs 0 → 3 → 1 → 4 → 2, 34 frames per leg, eased; release at frame 176 |
| split | 210 | click the plus four times (down at 12, 86, 140, 158; up 6, 6, 4 and 4 frames later): open, close, open, close |
| slider | 270 | press at frame 10 at value 0.6; from frame 36 glide through 0.6 → 0.95 → 0.15 → 0.8 → 0.4 → 0.6, 32 frames per leg; release at 222 |

`crops.txt` holds one line per clip — name, x, y, width, height in pixels, each rounded to an even number — giving the rectangle to crop the clip to (the widget's mark grown by a margin).

### `--motion`

Surface 1770 × 1170 at 1.5. Every simulated frame is saved as `NAME/0000.png …`:

| Recording | Frames | Gesture |
|---|---|---|
| reorder | 90 | first task pressed; from frame 11 to 24 moved (14, 100); released at 40 |
| between | 90 | a "To do" card pressed; frames 11–30 moved over the lower part of "Done", away from where it will land; released at 40 |
| press_light, press_dark | 70 each | the regular button pressed off-centre for 30 frames, in forced light and forced dark |
| tabs_light, tabs_dark | 100 each | the demo tab bar pressed on the first tab; frames 21–40 dragged two tabs right; released at 60 |

Then the album view is opened and closed three times; for each of the 40 frames after each opening click a line goes to `album.txt`: wall-clock time, UI time, GPU time (or "n/a"), passes and thousands of pixels captured.

### `--bench`

Surface 1770 × 1170 at 1.5. The file starts with a comment line (`#` + adapter description); every other line is `kind<TAB>name<TAB>value`.

Per page (name = page title):

| Kind | Meaning |
|---|---|
| `still_kpx` | thousands of pixels redrawn by one more frame of the page at rest |
| `page_ms` | time of a frame drawn in full: 3 rounds of 15 frames each (after 4 warm-up frames with full redraw forced); the median of each round, then the fastest round. GPU time where measurable, otherwise wall-clock time of the step |
| `allocs` | heap allocations (and reallocations) during one frame that runs the UI and draws the page in full, counted by a counting global allocator |
| `passes` | render passes of a full frame |
| `captured_kpx` | thousands of backdrop pixels captured for glass |
| `shapes` | shapes drawn |

Then **nine interactions**. Each is triggered by one frame and followed until the window would sleep; two values are recorded, `frames` (frames a real window would draw: the trigger frame plus every later frame that the preceding frame asked for or whose deferred-repaint deadline had come) and `motion_ms` (their summed time). Following stops after 6 consecutive undrawn frames or 6 simulated seconds.

| # | Name | Trigger |
|---|---|---|
| 1 | page switch | from Buttons, switch to Menus |
| 2 | button click | release on the regular button |
| 3 | switch | release on the Wi-Fi switch |
| 4 | tab tap | release one tab right of the demo tab bar's centre |
| 5 | menu open | release on the Options menu button |
| 6 | menu close | Escape |
| 7 | sheet open | release on "Open Sheet" |
| 8 | album open | release on the first album (Player scrolled to the top) |
| 9 | album close | release on the back button |

### `--compare`

Each side is read as one or more files; for every (kind, name) the **lowest** value across that side's files is kept. Every value in HEAD is printed next to BASE with its percentage change. A value is over budget when

`head > base × (1 + allowed) + slack`

| Kind | allowed | slack |
|---|---|---|
| `page_ms` | 30 % (twice the general allowance) | 0.15 |
| `motion_ms` | never fails (shown only) | — |
| `frames` | 15 % | 2 |
| `still_kpx`, `captured_kpx` | 15 % | 32 |
| `shapes` | 15 % | 8 |
| `allocs` | 15 % | 16 |
| `passes` | 15 % | 0 |

In addition the **sum of `page_ms` over all pages** fails when it grows by more than 15 % (no slack). Values present only in HEAD are listed as new and never fail. On success it prints that the run is within the frame budget; otherwise it lists every offending value and exits with status 1.

## C6. Reference-gesture tool

A second executable in the showcase package replays fixed gestures on isolated controls at the scale of video footage the motion was fitted to, writing PNG stills to a folder (default `captures`). Default mode: a 953-pixel-wide slider (blue fill, grey track and thumb on light grey) at 3.33 pixels per point — at rest, shortly after a press, lifted, mid fast drag, just after stopping; a two-segment fit-width segmented control scaled to 150 pixels high — at rest, lifted, dragged, fast, done (and it prints the final selection); and a five-tab bar over a synthetic backdrop at 2.135 pixels per point for three glass-tint settings (0, the default, 1) — at rest, lifted, between tabs, on a tab. With a second argument `store`, it instead records a five-tab bar over simple store-like content at 2.6 pixels per point, in light and in dark, with adaptive glass off: press, hold 23 frames, drag two tabs left in 32 frames, pause, drag one tab right in 16 frames, release, then a tap on another tab; every second frame is saved.

---

# Part D — Build, CI and release process

**Toolchain.** Rust 1.90 or newer; a GPU with Vulkan, DirectX 12 or Metal. The workspace holds the library crate and the showcase example package (not published). Licence: MIT or Apache-2.0. Debug builds are expected to optimise dependencies (`opt-level = 3` for all dependency packages), since font loading and shaping are slow otherwise.

**Branches.** Work happens on a development branch; merging it into the main branch makes a release.

**On every push to the development branch** (a newer push cancels the run in progress):

- *Windows job*: formatting check for the whole workspace; lints for the whole workspace and all targets with warnings as errors; all tests with the lock file enforced (this also compiles every code block of the guide); API documentation build for the library with warnings as errors; a packaging dry run of the library.
- *Linux and macOS jobs* (neither cancels the other on failure): on Linux, install the xkbcommon and Wayland development packages and Mesa's software Vulkan driver; run all tests; run the showcase's `--capture` and upload the folder as a build artifact named per platform, kept 14 days, for comparison across platforms.
- *Frame budget* (macOS only, skipped for the first push of a branch and when the previous commit has no bench mode): check out the commit before the push, build both showcases in release mode, run `--bench` twice for each, alternating base and head, then `--compare` with both base files against both head files. The job fails when the push is more than 15 % worse. Linux is excluded because software rendering is too slow to time every page four times.

**On every push to the main branch, or on manual dispatch** (runs are queued, never cancelled):

1. *Test job* (Windows) on the newest main commit: compute the *plan* — **none** (nothing to do, or the crate has never been published: the very first version is published by hand), **release** (the current version is not on the registry or has no tag), or **bump** (files that end up in the package — the library folder, the top-level readme, the workspace manifest — changed since the last version tag). Then formatting, lints, tests and the packaging dry run. For a bump, an API compatibility check decides the *kind*: patch if the public API is compatible with a patch release, otherwise minor. The major version is never raised automatically.
2. *Release job* (Linux; only when the plan is not none; skipped if main has moved on since the test job, in which case the newer run releases): for a bump, write the next version into the workspace manifest and the lock file (library and showcase entries) and into the changelog, commit as "Release vX.Y.Z" under the last committer's identity, and push to main; publish the library to the registry through short-lived trusted-publishing credentials if that version is not there yet (without re-verifying the build); create a hosted release tagged `vX.Y.Z` whose notes are that version's changelog section, if it does not exist; finally bring the development branch up to date — fast-forward when possible, otherwise a merge commit, and only a warning when the merge conflicts.

**Changelog handling.** The changelog follows the "Keep a Changelog" layout with an Unreleased section and compare links at the bottom. A bump moves the Unreleased body under a new heading `[version] - date` (today, ISO format), leaves Unreleased empty, and rewrites the compare links. If Unreleased was empty, the body becomes a "Changed" list of the commit subjects since the last tag.

**Release helper commands** (one script): *plan*, *bump patch|minor*, *version*, *notes* (the current version's changelog section, or a pointer to the changelog), *published* (exit status 0 when the current version is on the registry).

**Diagnostics switches.** The reference system reads environment variables named with its own prefix for diagnostics (frame-timing output and rendering overrides). Their exact names and effects are for the engine document; the new library needs equivalents under its own names.

---

# Part E — Public API inventory (widgets module)

Names are those of the reference system's public surface. "Region" means the layout region type on which shorthands are methods. Builders consume and return themselves.

## E1. Buttons

| Item | Kind | Meaning |
|---|---|---|
| `ButtonKind` | enum | `Glass`, `Prominent`, `Clear`, `Tinted(colour)`, `Plain` |
| `ButtonSize` | enum | `Small` (80 % of control height), `Regular`, `Large` (136 %) |
| `Button` | widget | push button |
| `Button::new(label)` | constructor | glass button with a text label |
| `Button::icon_only(icon)` | constructor | round icon button |
| `.icon(icon)` | builder | icon before the label |
| `.kind(kind)` | builder | surface kind |
| `.prominent()` / `.clear()` / `.plain()` / `.tinted(colour)` | builder | kind shorthands |
| `.size(size)` / `.small()` / `.large()` | builder | size |
| `.corner(corner)` | builder | corner shape (default capsule) |
| `.min_width(w)` / `.width(w)` | builder | minimum / exact width |
| `.selected(on)` | builder | draw as switched on |
| `.id(id)` | builder | explicit identifier |
| `tinted(material, colour)` | function | returns the material as coloured glass |
| `ButtonGroup::new(items)` | constructor | row of icon buttons on one glass; items are (icon, tooltip) |
| `ButtonGroup::show(region)` | method | returns the clicked index, if any |
| `SplitButton::new(icon, items)` | constructor | splitting action button; items are (icon, colour) |
| `SplitButton::show(region)` | method | returns the clicked drop's index, if any |
| region `.button(label)` | shorthand | glass button |
| region `.prominent_button(label)` | shorthand | accent button |
| region `.icon_button(icon)` | shorthand | round icon button |
| region `.link(label)` | shorthand | link-styled text, returns a response |
| region `.hyperlink(label, url)` | shorthand | link that opens the URL when clicked |

## E2. Press effect

| Item | Kind | Meaning |
|---|---|---|
| `rubber_band(distance, limit)` | function | elastic give that approaches but never reaches the limit |
| `PressEffect` | struct | public fields `rect`, `scale`, `amount`, `hover`, `bend`, `glow` |
| `PressEffect::update(context, response, strength)` | function | advances and returns the press state of the widget behind the response |
| `.apply(glass)` | method | applies brightness, glow, highlight rotation, refraction and shadow boost to a glass element |

## E3. Values

| Item | Kind | Meaning |
|---|---|---|
| `Slider::new(value, range)` | constructor | slider over an inclusive range of floats |
| `.step(s)` | builder | snap to multiples of s from the lower bound |
| `.width(w)` | builder | width (default: available, 80–420) |
| `.scale(k)` | builder | enlarge track and thumb |
| `.tint(colour)` | builder | filled-part colour |
| `.thumb_color(colour)` / `.track_color(colour)` | builder | resting thumb / empty track colour |
| `DragValue::new(value)` | constructor | drag-to-change number field |
| `.speed(v)` / `.range(r)` / `.decimals(n)` / `.suffix(text)` | builder | change per point / limits / digits shown / unit text |
| `Stepper::new(value, range)` | constructor | minus/plus pair for an integer |
| region `.slider(value, range)` | shorthand | default slider |

## E4. Choices

| Item | Kind | Meaning |
|---|---|---|
| `Toggle::new(on)` | constructor | switch |
| `.label(text)` / `.tint(colour)` / `.scale(k)` | builder | label / on-colour / size factor |
| region `.toggle(on, label)` | shorthand | labelled switch |
| `Checkbox::new(on, label)` | constructor | checkbox |
| `Radio::new(selected, label)` | constructor | radio button that only displays its state |
| region `.checkbox(on, label)` | shorthand | checkbox |
| region `.radio(value, this, label)` | shorthand | radio button that assigns `this` to `value` on click |
| `Segmented::new(selected, labels)` | constructor | segmented control |
| `.width(w)` / `.scale(k)` / `.thumb_color(c)` / `.track_color(c)` / `.fit()` | builder | width / size factor / colours / label-width segments |
| region `.segmented(selected, labels)` | shorthand | default segmented control |
| `TabBar::new(selected, tabs)` | constructor | floating tab bar; tabs are (icon, label) |
| `TabBar::show_at(context, id, centre)` | method | shows it; returns whether the selection changed |

## E5. Text input

| Item | Kind | Meaning |
|---|---|---|
| `TextEdit::new(text)` | constructor | one-line field |
| `.hint(text)` / `.icon(icon)` / `.password()` / `.rows(n)` / `.width(w)` / `.search()` | builder | placeholder / leading icon / bullets / multi-line / width / magnifier and clear button |
| region `.text_edit(text, hint)` | shorthand | one-line field |
| region `.search_field(text, hint)` | shorthand | search field |

## E6. Menus and popups

| Item | Kind | Meaning |
|---|---|---|
| `MenuItem::new(label)` | constructor | menu row |
| `.icon(icon)` / `.shortcut(text)` / `.checked(on)` / `.destructive()` | builder | leading icon / trailing hint text / check mark / red |
| `MenuButton::new(label)` | constructor | button that turns into a menu |
| `.icon(icon)` / `.chevron()` / `.menu_width(w)` / `.min_width(w)` | builder | icon / combo chevron / menu width (230) / minimum button width |
| `MenuButton::show(region, content)` | method | shows button and menu; returns the button's response (its id closes the popup) |
| `ComboBox::new(selected, options)` | constructor | pick-one menu |
| `.width(w)` | builder | button and menu width (180) |
| `ComboBox::show(region)` | method | returns whether the selection changed |
| `context_menu(context, target response, width, content)` | function | menu on secondary click, forming at the pointer |
| `popup(context, id, anchor, width, content)` | function | glass bubble bound to the popup-open flag of the id |
| `popup_progress(context, id)` | function | 0–1 formation progress of a live popup |
| `tooltip(context, id, anchor, text)` | function | delayed bubble above the anchor |
| response `.on_hover_text(region, text)` | method | tooltip while hovered; returns the response |
| `ColorPicker::new(colour)` | constructor | swatch with picker popup |
| region `.color_picker(colour)` | shorthand | same |

Engine entry points these rely on: set, query and toggle a popup-open flag by id.

## E7. Dialogs and containers

| Item | Kind | Meaning |
|---|---|---|
| `alert(context, id, open, title, message, buttons)` | function | centred alert; returns the clicked index and closes |
| `modal(context, id, open, width, content)` | function | centred panel over a dimmed window |
| `sheet(context, id, open, width, height, content)` | function | bottom sheet that can be dragged away |
| `Window::new(title)` | constructor | floating window identified by its title |
| `.pos(point)` / `.width(w)` / `.open(flag)` | builder | initial position (80, 80) / width (280) / close button bound to a flag |
| `Window::show(context, content)` | method | shows it |
| `Panel::new(id, rect)` | constructor | fixed glass panel |
| `.corner(c)` / `.material(m)` / `.padding(p)` / `.adaptive()` / `.order(o)` | builder | radius 28 / theme thick / 14 / off / bar |
| `Panel::show(context, content)` | method | shows it; returns the content's result |
| `region(context, id, rect, content)` | function | surface-less layout region on the content layer |
| `Collapsing::new(title)` | constructor | collapsing section, closed |
| `.default_open(on)` | builder | initial state |
| `Collapsing::show(region, content)` | method | shows it |
| region `.collapsing(title, content)` | shorthand | closed collapsing section |

The toast has no widget type: it is queued through a context method taking an optional icon and a text.

## E8. Status

| Item | Kind | Meaning |
|---|---|---|
| `ProgressBar::new(value)` | constructor | flat progress bar |
| `.height(h)` / `.tint(c)` / `.track(c)` | builder | 6 / accent / strong fill |
| `Gauge::new(value, label)` | constructor | progress ring with a label |
| `.size(d)` / `.tint(c)` / `.thickness(t)` / `.label_size(s)` / `.label_padding(p)` | builder | 64 / green / 11 % / 22 % / 9 % |
| `Spinner::new()` | constructor | 24-point activity indicator |
| `.size(d)` | builder | diameter |
| region `.progress(value)` / `.spinner()` | shorthand | defaults |

## E9. Lists

| Item | Kind | Meaning |
|---|---|---|
| `nav_list(region, selected, items)` | function | navigation list; items are (icon, label); returns whether the selection changed |
| `section(region, title, content)` | function | titled card |
| `table(region, header, rows)` | function | equal-column table |
| `SettingsRow::new(title)` | constructor | settings row |
| `.icon(icon, colour)` | builder | white icon on a coloured badge |
| `SettingsRow::show(region, trailing)` | method | shows it with trailing controls |

## E10. Scrolling

| Item | Kind | Meaning |
|---|---|---|
| `ScrollArea::new()` | constructor | vertical |
| `ScrollArea::horizontal()` / `ScrollArea::both()` | constructor | horizontal / two axes |
| `.id(name)` | builder | name distinguishing several areas in one region |
| `.height(h)` / `.width(w)` / `.content_width(w)` / `.bar_inset(d)` | builder | sizes and bar distance (4) |
| `.fade(top, bottom)` / `.fade_sides(left, right)` / `.insets(top, bottom)` | builder | edge dissolves / space for floating bars |
| `ScrollArea::show(region, content)` | method | shows it; returns the content's result |
| `ScrollArea::show_rows(region, row height, count, content)` | method | virtualised rows; the content receives the row range |
| `scroll_offset(region, name)` | function | current target offset |
| `set_scroll_offset(region, name, offset)` | function | jump to an offset before the area is shown |

## E11. Drag and drop (methods of the region)

| Item | Meaning |
|---|---|
| `.drag_source(id, payload, content)` | draggable content; id is combined with the region's |
| `.drag_source_id(id, payload, content)` | same with a final id, for items that move between lists |
| `.drop_zone::<P>(id, minimum size, content)` | accepts payloads of type P; returns (content result, optional payload) |
| `.reorder(id, items, draw item)` | reorderable list; returns whether the order changed |

Engine entry points these rely on: start a drag, query the dragged payload by type, test "payload of type P is over this rectangle", take a drop over a rectangle.

## E12. Image

| Item | Kind | Meaning |
|---|---|---|
| `Image::new(image id, size)` | constructor | image widget |
| `.corner(c)` | builder | rounded corners |
| region `.image(image id, size, corner)` | shorthand | same |

## E13. Text helpers and containers on the region

| Item | Meaning |
|---|---|
| `.label(text)` / `.secondary(text)` / `.caption(text)` / `.strong(text)` / `.heading(text)` / `.subheading(text)` / `.styled_text(…)` | text helpers of A40 |
| `.separator()` | separator of A41 |
| `.card(content)` | card of A32 |
| `.glass_panel(material, content)` | glass panel in the flow (A32) |

## E14. Module layout and constants

One public module per component file: button, checkbox, collapsing, colour picker, dialog, drag and drop, image, list, menu, panel, popup, press, progress, scroll, segmented, slider, tab bar, text edit, toast, toggle, window. The thumb module is internal. Which of the items above are additionally re-exported through a prelude is listed in Part F as unverified.

The widgets module exports **no public constants**. All numeric values in Part A are internal to the reference system; the only named values a widget author touches are the theme's fields and the four named spring tunings.

---

# Part F — Open questions

1. **Material numbers.** The parameter values of the six theme materials (and of scaled materials) are engine facts not recorded here; every "× factor" in Part A applies to those values. In particular the lens blur that the thumb blends toward, and the thick material's darkness that popup, modal, sheet and window content inherits, must come from the engine document.
2. **Icon set.** Widgets refer to icons by meaning (plus, minus, close, check, search, chevron up/down, up-down chevrons, …). The full icon list, their shapes, and the exact strings used as accessibility names for icon-only buttons belong to the engine document.
3. **Text measurement.** Many widths depend on shaped text ("text width + 30"); exact pixel parity therefore depends on the font and shaper. How line height and baseline are derived for labels is not specified here.
4. **Colour picker caption format.** The caption prints the colour's packed value with at least six hexadecimal digits, while the accessibility value drops the lowest eight bits first. This suggests the packed value includes alpha, so the visible caption is probably eight digits. Not confirmed by running it.
5. **Controls that always draw glass.** The split button, button group and colour swatch draw glass even on a glass surface, unlike other controls. Whether that is intended is unknown.
6. **Missing focus rings and nodes.** Button-group cells and the colour swatch are focusable without drawing a focus ring; stepper halves, window buttons, split-button pieces and scroll bars are clickable without being focusable. Windows, toasts, tooltips, spinners, images and tables declare no accessibility nodes. Whether to reproduce these gaps or close them is a product decision.
7. **Drag value keyboard.** Whether an arrow key held down repeats (and at what rate) depends on how the engine delivers key repeats; whether the keys are consumed was not confirmed.
8. **Slider out-of-range values.** A value outside the range is displayed clamped but left untouched until the user interacts. Whether silent clamping is preferable is open.
9. **Segmented `changed` on clamp.** If the application passes an index beyond the last segment, the control clamps it; whether that frame reports `changed` depends on whether the comparison is made before or after the clamp — treated as "after user input only" is the safer reading, but unverified.
10. **Menu button does not toggle.** A second click where an open menu button was lands on the popup (which covers the anchor) rather than closing it; the colour swatch, by contrast, toggles. Confirm which is wanted.
11. **First-frame sizes.** A modal assumes a height of 80 and a popup 60 before measuring; a re-layout hides this. Whether a first-frame flash is ever visible was not verified.
12. **Sheet dismissal by velocity.** The sheet closes on release only by distance (more than 28 % of its height); no velocity criterion was found although it is described as something to flick away.
13. **Split button dismissal.** No outside-press or Escape dismissal was found for an open split button; it stays open until the main button or a drop is clicked.
14. **Toast limit.** "At most three shown" is derived from an index comparison, not from a stated constant; the behaviour with exactly four queued toasts should be confirmed by test.
15. **Tooltip sharing.** The tooltip's timer is keyed by the id passed; what happens when two anchors request tooltips in the same frame (shared layer) was not determined.
16. **Reduce motion coverage.** The tooltip fade, the scroll offset spring, hover springs and the press glow are not shortened under reduce motion; only the scroll elastic limit changes (46 → 0.5). No explicit requirement was found for these.
17. **Navigation list semantics.** There is no arrow-key movement between rows (only Tab and Enter/Space), and the role is "tab" rather than a list role.
18. **Table overflow.** Rows with more cells than headers, and long cell text, are not clipped. Intended behaviour is undefined.
19. **Combo box with no options.** It shows an empty label and an empty menu; no guard was seen beyond index clamping.
20. **Hover during drags.** How the engine suppresses hover on other widgets while one is held or a payload is dragged is an engine matter; Part A assumes "hovered" is false for everything but the holder.
21. **Glass renderer terms.** "Presence", "fuse radius", "pinch", "feathered mask" and "highlight rotation" are used here as the widget sees them; their exact visual definition is in the engine document.
22. **Prelude contents.** Exactly which widget items are re-exported in the prelude was not recorded item by item.
23. **Diagnostics variables.** The exact set and meaning of the reference system's diagnostic environment variables was not recorded by this reader.
24. **Platform coverage of accessibility.** Which screen readers the reference system has actually been exercised with was not established from the material read.
25. **Capture comparison.** Captures are uploaded for manual comparison across platforms; no automatic image diff or tolerance exists.
26. **Preview clips.** The tool writes numbered frames and crop rectangles; the step that encodes them into the preview folder's clips is outside the material read.
27. **Fitted constants.** Several motion constants appear to have been fitted to reference footage (the reference-gesture tool replays at footage scale); the footage was not available, so the numbers in Part A are the only record.

