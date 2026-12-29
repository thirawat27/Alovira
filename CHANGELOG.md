# Changelog

## Unreleased

Fixed:

- On macOS, Control with Left or Right goes to the ends of the line that is shown, and
  Control+Backspace takes the letter before the caret apart. Control with Option and B or F
  moves by words.
- On macOS, Page Up, Page Down, and Control with Up or Down scroll a field and leave the caret.
  Shift, Option, and Control+V still move the caret by a page.
- On macOS, Command+Delete at the end of a line removes the line break, as in other programs there.
- On macOS, Command with Left, Right, Backspace and Delete, and Home and End, stop at the ends of
  the line that is shown, including a line that wraps.
- Words of Thai, Japanese, Lao and the other scripts that have no spaces follow a dictionary, so
  Option, a double click and a step of a word keep those words whole.
- On macOS, Command with the arrow keys, Backspace and Delete goes to the ends of the line or of
  the text, as in other programs there.
- On macOS, Control with A, E, B, F, P, N, H, D and K edits a field as other programs there do, and
  Option moves and deletes by words.
- On macOS, Command with Up or Down goes to the ends of a number, a suggestion, a search and a
  command palette, and leaves the list or the number where it is.
- Command with an arrow goes to the first or last row or column of a table.
- Command with Home or End goes to the start or the end of the text. On macOS, Option with Up or
  Down goes to the ends of the paragraph, and Control with a letter still edits a field on a Thai
  keyboard.
- Page Up and Page Down move the caret by a page in a field with several rows.
- Command with Left or Right in a nested table goes to the first or last column, and leaves an
  open row open.
- Command with Up or Down goes to the first or last row of a tree, and to the first or last stop of
  a wheel. Command with Left or Right goes to the first or last segment or tab. Command with
  Backspace clears a code.
- Command with Left or Right goes to the first or last tab of a row of tabs, and to the first or
  last page of a carousel.
- On macOS, Control+T swaps the letters around the caret. Control+H also takes back the last digit
  of a code and the last tag.
- On macOS, Control+O opens a line after the caret. Control+H and Control+D also remove a chip and
  clear a cell of a table.
- On macOS, Control+Y puts back the text that Control+K removed.
- On macOS, Control+K at the end of a line removes the line break. Control+Y also puts back what
  Command with Backspace or Delete removed, and two kills in a row stay together.
- On macOS, Control+Y can put killed text into another field. Control+V goes a page down.
- On macOS, what Control+K removes from a password stays in that field.
- On macOS, Control+Y keeps the length and the letters of the field. Command+Backspace on a
  password can still be put back with Control+Y.
- On macOS, Control+Y does not put a line break into a field of one line.
- On macOS, Control+Y puts back a code that Command+Backspace removed, and can put digits into a
  code. A password code keeps what it lost to itself.
- A drag after a double click selects by words, and a triple click selects the line.
- On macOS, Option with Up or Down goes to the ends of a number, a suggestion, a combo box query
  and a command palette, and leaves the number or the list where it is.
- On macOS, Option with Left or Right still moves by words when some of the text is selected.
- A minimized window on Linux rests, and draws again when it comes back.
- On Linux without a compositor, what passed over a window no longer stays in its picture.
- On Linux and Windows, a key that is already down when a window gets the focus does nothing in it.
  Before, Backspace could delete a letter and Enter could confirm.
- On Linux and Windows, Alt with a letter no longer writes the letter into a field.
- On Linux with X11, `App::position`, `App::top_center`, `App::always_on_top` and the place and the maximized window
  of `App::remember` work. Before, window managers ignored them. Without a place, the window opens in the middle.
- `App::remember` keeps the size from before a window was maximized where it grows step by step, as with Fluxbox.
- On Linux with X11, a window that was hidden is still maximized and above all others when it is shown again.
- `Markdown` reads code within marked words, such as ``**`**kwargs`**``, and a table right below a line of text. A
  point of a list whose text begins on the next line no longer starts with a space.
- On Linux with X11, a hidden window in which something moves no longer draws as fast as the processor can.
- A speed of `DragValue`, and a step of `Slider`, `RangeSlider`, `Stepper` and `NumberField`, that is endless or no
  number leaves the value as it is. Before, the value could become `NaN`.
- `Segmented` and `Toggle` with a scale beyond all reason, and `FileDrop` with such a height, no longer end or stop
  the program.
- On Linux with X11, a window follows a scale that changes while it is open, and keeps its size in points. Before, its
  content stayed small, or the window became twice as large.
- Glass that stays the same keeps its backdrop when other glass of the same pass needs a new one. Before, it could
  show black where the window was drawn again in full.
- Glass at the edge of a part that is drawn again matches a full redraw. Before, the blur could read a pixel that
  still showed the last frame.

## 0.10.0

Programs look and work as before. This version puts right what cannot change any more after 1.0.
[Upgrading](docs/upgrading.md) shows the code before and after.

Added:

- `TextField::accept` takes closures that use what is around them, such as a list of allowed letters.
- `ComboBox`, `MultiSelect`, `DatePicker`, `DateRangePicker`, `TimePicker`, `TabBar` and `Banner` can be shown
  with `ui.add` as well.
- `Nesting::leaf`, `Nesting::branch`, `Sort::new`, `Mask::inside`, `Mask::outside`, `Mask::feather`,
  `Outline::turned`, `Surface::solid`, `Viewport::new` and `NumericValue::new`.

Changed:

- Every widget with a value returns a `Response`. `ui.combo`, `ui.item`, `ui.tab_bar`, `ui.nav_list`,
  `ui.pagination`, `ui.reorder`, `ComboBox`, `MultiSelect`, `Accordion`, `Carousel`, `Split`, `Banner` and the
  pickers of dates and times returned a `bool`.
- `CommandPalette::new` and `Island::new` take `open`, as `Drawer::new` does, and not `show`.
- More structs and enums that may grow are `#[non_exhaustive]`: `Nesting`, `Sort`, `Surface`, `Mask`, `Outline`,
  `Transform`, `Viewport`, `NumericValue`, `Limits`, `Placed`, `Picture`, `Stage` and `Dock`.
- Only Alovira can implement `Widgets`, `ResponseExt` and `Number`, so that new versions can add widgets.

Deprecated:

- `Button::tinted`, `Bubble::tinted`, `Chart::color`, `Breakdown::color` and `Island::color` are `tint`.
- `ui.link` is `ui.text_button`, and `Context::reveal` is `Context::scroll_target`.

## 0.9.0

Programs look and work as before. This version changes how some code is written, so that later ones can add
things without breaking it. [Upgrading](docs/upgrading.md) shows the code before and after.

Added:

- `Error::kind` tells the program what went wrong: the window system, the window or the graphics card.
- `AccessNode::disabled` describes a widget that cannot be used now.
- The README says what stays the same between versions.

Changed:

- What belongs to wgpu and winit needs the feature `unstable`: `Embedded`, `Painted`, `cursor_icon`,
  `Program::window_created`, `alovira::wgpu` and `alovira::winit`.
- Structs and enums that may grow are `#[non_exhaustive]`, such as `Words`, `Theme`, `Material`, `Response`,
  `Key` and `GridEvent`. Change the fields of a preset instead of writing `..Words::ENGLISH`, and end a
  `match` with `_`.
- `alovira` names only what programs need. `DrawList`, `Op`, glyphs and other insides are in
  `alovira::internals` with the feature `unstable`.
- `Headless::new` returns `Error` instead of `GpuError`, and `Headless::renderer` is a method that needs the
  feature `unstable`.
- The crates of Alovira ask for each other in the very same version.

## 0.8.0

Added:

- 21 pieces that pages are put together from. For the page: `PageHeader`, `Tabs`, `Accordion`, `Carousel`,
  `Drawer` and `ui.divider`. To choose: `ChoiceCards` and `ToggleGroup`. For numbers: `Stat`, `Breakdown` and
  `Heatmap`. For people and things: `ListRow`, `AvatarGroup`, `ChatBubble`, `Timeline`, `PriceCard`,
  `EmptyState` and `ui.facts`. For other programs: `FileDrop`, `ui.copyable` and `ui.keys`.
- The showcase has a tenth app, a club, which is made of them.

Changed:

- Rust 1.92 or newer is needed, as `rfd` 0.18, `tray-icon` 0.29 and `muda` 0.22 ask for it. All other
  libraries are the newest that fit as well.
- A frame costs less. What is drawn like in the last frame keeps its data, one drawing at a time, so a list
  that scrolls below a bar that stands still only pays for the list. A pointer that moves over a still window
  costs about half of what it did. Regions borrow the limits of what they lie in instead of copying them, and
  names, springs at rest and long lists of drawings take less work, so a page is described faster too.
- `Words` has `copy` and `copied`. A language of your own needs them too, unless it ends in
  `..Words::ENGLISH`.
- The steps of a `Slider` and a `RangeSlider` hold for every way to change them. Where the range is no whole
  number of steps, its end is out of reach: from 0 to 10 by 3, the last value is 9.
- A `Gauge` is known by its place instead of its label, so its ring moves when the label shows the value.
- A popup closes when its page is gone for a frame. It used to be open when the page came back.

Fixed:

- Some texts ended the program: letters of both directions with a sign between them that ends a paragraph,
  such as U+2029 in something that was pasted, and any text on a computer without fonts.
- So did windows and pictures that are larger than the graphics card can draw, a `Headless` without a size,
  a million shapes in a frame, a next frame at the end of time, a chart or a number with tens of thousands of
  decimals, and lists that are as long as a number can say.
- A window that was covered or minimized while something moved in it filled the memory.
- A list or a table with a million rows, a spring with an endless response time, and light or damping that is
  no number kept the window awake.
- Sizes without an end, and places that are no numbers, no longer push away or cover what is around them. A
  `Window` whose kept place is broken starts anew.
- Keys, texts and clicks that come in the same frame act in their order. Tab and Enter from a fast hand
  pressed the button before, a second Space was lost, and a text that was typed right before a click went
  into the other field.
- A cell of a `DataGrid` that is left as soon as it opened no longer sends a key to the widget after it.
- A quick drag counts up to where it was let go, and not what the pointer did before the press.
- A double click selects the word when it hits above or below its letters, and keeps it when the hand shakes.
  On the edge of a column it fits the column, also with a hand that shakes.
- `ui.reorder` moves the right item when the list changes meanwhile.
- What is hidden no longer pulls a `morph`, plays a `Track` or catches what is dropped.
- Ctrl+Alt with a letter types nothing on Linux and macOS. On Windows it is AltGr, and only types.
- `Command::ClickThrough` lasts until it is taken back, with `App::click_through_gaps` too.
- A new value is shown above its field, number or table at once, and a table shows at once what was deleted,
  pasted or turned.
- Glass that makes things smaller or bends its edge outward shows what lies beside it, and glass without a
  shadow and a soft edge has no black rim. Wide panes had dark ends.
- A pane of a finish that is fading in or out shows what is behind it now, and not what was there before.
- Numbers never show `-0`, and a `NumberField` of `f32` never becomes endless.
- A chart with more bars than pixels draws one for each pixel.
- Markdown keeps the last sign of a heading such as `# Learning C#`, and brackets in the address of a link.
- Marked text with the line ends of Windows is marked, and its links are clicked, in the right place.
- Hebrew and Arabic stay in their place when they are aligned.
- Pasted lines keep their words apart in a field of one line.
- `padded`, `columns`, `rows`, `grid` and cards tell where they really are in a row.
- A tip in a transformed part does not cover what it belongs to.
- `ColorPicker` leaves a color alone that nobody changed. `ui.segmented` and `TabBar` keep the choice while
  their list is still empty.
- A window that opens shows the newest picture of a film.
- Screen readers hear which days of a calendar and which end of a `pagination` cannot be chosen, know the
  rows of a `Swipe`, and can click a `Wheel` without turning it.
- Links open with the program that comes with Windows, and never with one of the same name that somebody put
  next to yours.

## 0.7.1

Changed:

- A program on Windows starts sooner. The fonts of the system are read on several threads, which takes
  about a third of the time on a computer with a thousand of them.
- Text in a weight or a style that a program did not use before no longer costs a frame. The usual fonts
  are opened once, on the thread that looks for them, which takes less than a megabyte.
- The processor needs about half as long to prepare a frame. Large windows gain the most.

## 0.7.0

Added:

- `NumberField` takes a number that is typed, with arrows and a step. `CodeField` has a box for each digit
  of a code. `MultiSelect` picks any number of options and is searched by typing.
- `ColorPicker` is `color_picker` with options: `palette`, `hex_field`, `alpha`, `inline` and `width`. It can
  be used with the keyboard and with a screen reader now.
- `TextField` has `max_length`, `accept` for some characters only, `read_only`, `error`, `prefix`, `suffix`
  and `name`.
- `Stepper` and `Spinner` are `stepper` and `spinner` with options: a step, and a size and a color.
- More options for what was there: `RangeSlider::scale`, `thumb` and `track`, `DragValue::prefix` and `width`,
  `Rating::read_only`, `TagField::most` and `width`, `Chip::tint`, `Avatar::corners`, `Banner::icon`,
  `Progress::width`, `Autocomplete::icon`, `DatePicker::width`, `DateRangePicker::width` and `Window::id`.
- Page Up and Page Down move a slider by ten steps, Home and End to its ends.
- 587 more icons, 1,865 in all: animals, food, plants, vehicles, tools, buildings, things at home, clothes,
  sports, currencies, and signs for arranging and drawing.
- `Icon::weight` makes the lines of any icon thinner or thicker.
- `Ui::endless_row` is a row whose content may be wider than the region, for what scrolls sideways.
- `Context::has_keyboard`, `take_escape`, `has_focus_here` and `move_focus` tell a layer of your own whether
  the keys are meant for it, and move the focus.

Changed:

- The icons with a small mark, such as `DOCUMENT_PLUS`, show their whole subject. The mark used to hide
  almost a quarter of it.
- `Words` has names for the parts of a color. If you list all fields of it without `..Words::ENGLISH`, add
  the new ones.
- What stands on the accent color or a tint is black or white, whichever is easier to read.

Fixed:

- Menus, dialogs, sheets and windows that are higher than the window scroll. Their end was out of reach.
- Long names end in dots or take more lines, instead of running out of their button, menu, tab or row.
- Escape, Enter and typing only reach what lies on top. With two dialogs open, Escape closed the lower one.
- Tips no longer show through a dialog or a menu that covers what they belong to.
- The arrow keys go through the items of a menu, and all four of them change a number.
- `split_button` closes with Escape and with a click elsewhere, like every menu.
- Screen readers can set the number of a `Wheel`, a `stepper`, a `DragValue`, a `RangeSlider` and a `Split`.
- Pasting works in a chosen cell of a `DataGrid`.
- A limit that is no number no longer ends the program.
- Shortcuts with Shift work on keyboards without Latin letters, such as a Thai one.
- Light that follows the pointer, a thrown `Wheel` and pulled cards move alike on every screen, however many
  pictures it shows in a second.
- Notifications on Linux show `<`, `>` and `&` as they were written.
- Hundreds of small things that move at once cost much less: 400 dots in a 4K window took 39 ms per frame,
  and take 0.2 ms now. Long lists that are searched are only searched again when something changes.

## 0.6.1

Changed:

- A program shows its first picture sooner when it runs for the first time on a computer, where the
  driver of the graphics card has to compile the shaders. They are compiled at the same time now.

Fixed:

- A program with several windows could end when the graphics card was lost just before one of them
  was opened or drawn again.

## 0.6.0

Added:

- `Context::hold_focus` keeps the keyboard in a layer and what is above it, for dialogs of your own.
- `Renderer::needs_another_frame` tells a program with a window of its own that the graphics card was
  too busy to measure what lies below glass.
- The buttons of windows, title bars and calendars, the tabs of a `DockArea` and a `Bubble` can be used
  with the keyboard.
- `DataGrid::keys` tells rows apart, so that what is written into a cell goes to the right row when
  others are added, removed or sorted in the meantime.
- `App::menu_bar` adds menus with shortcuts: to the top of the screen on macOS, and as a bar at the top
  of the window on Windows and Linux. `Context::menu_item_clicked` tells when one of their items was
  chosen.

Changed:

- `Words` has names for what is done or not done, for sorted columns and for the ends of a range, which
  screen readers said in English before. If you list all fields of it without `..Words::ENGLISH`, add
  the new ones.
- The number on a `Bubble` follows the color `Theme::danger`.
- On Windows, `Context::open_url` hands addresses to the system instead of `explorer`, whose own options
  have commas between them.

Fixed:

- Quitting from the menu of the program or with Cmd+Q on macOS asks `Program::close_requested` first, and
  `App::run` returns after it. A program that makes menus of its own with `muda` can use
  `App::menu_bar` instead. Otherwise it has to handle their events with
  `MenuEvent::set_event_handler`, and to do so in `Program::window_created`.
- Thai and Lao words with ำ or ຳ, such as กำลัง, showed an empty box and a letter in the wrong place
  with the fonts of macOS.
- Rows of a table or a list lie at even distances and are clicked where they are, also behind the first
  half a million.
- Text that is pasted keeps its tabs in a field with several lines. In others they become spaces instead
  of joining the words.
- Keys went to the page below a dialog or a sheet, where Enter could press the same button again. Now
  Tab stays in the dialog, and the focus goes back when it closes.
- Images that change while the window is not drawn no longer fill the memory.
- Glass that is cut off, such as in a scroll area, bends its backdrop as it does when all of it can be
  seen, and takes its brightness only from the part that is seen. It no longer keeps a wrong one when
  the graphics card was busy.
- A frame with very many new letters and emoji is drawn to its end.
- When the wanted graphics card does not open, another one is used.
- A click into a long line, many marks in a text and Markdown with thousands of brackets took very long.
- Shortcuts work with every letter on keyboards with other scripts. Turning off an input method leaves
  no half written word behind.
- The place of the window is also remembered when a program on macOS ends from its menu, and one with an
  icon next to the clock can be closed before its first frame.
- A drag that the system takes away, such as when another window comes to the front, no longer switches
  a `Toggle` or a row of segments, or closes a sheet.
- A double click on the line of a `Split` brings the first size back at any speed.
- Command palettes, combo boxes and calendars that open again right away start anew, and a calendar that
  closes takes no more keys.
- A secondary click elsewhere closes a menu.
- An `Island` with `close_after` that the program opens no longer closes at once.
- A `DateRangePicker` no longer picks a day outside of its range with Enter.
- A tab that moves while it is dragged is still the one that is dropped. `Dock::from_text` keeps the
  right tab in front when others are gone.
- A sheet that closed while it was pulled opens in its place, and a screen reader can click a `Bubble`
  that was dragged.
- Sliders, `DragValue` and steppers replace what is no number once, and ranges narrower than a millionth
  use the whole track.
- `RangeSlider`, `Split`, `DataGrid` and `Island` no longer panic with no room, a range below zero, no
  columns or an endless time.
- A spinner out of sight lets the window sleep, and a scroll area whose content fits leaves the wheel to
  one around it that can scroll.
- A card in a row is as wide as its content, and `nav_list` shows no highlight for a page that is not in
  the list.

## 0.5.0

Added:

- `Icon::line` and `Icon::solid` make icons of your own from the path of an SVG file. They work
  everywhere the built in ones do. `Icon::layers` puts several `Layer`s on top of each other, which
  can also cut holes.
- The crate `alovira-icons` with 1,278 icons: filled forms, icons in a circle or a square, icons with
  a small mark, and crossed out ones. The feature `icons` puts them into `alovira::icons`. A program
  only holds those it uses.
- 36 more icons, among them `Save`, `Print`, `Undo`, `Filter`, `Sort`, `Table`, `Database` and
  `BarChart`.
- `Ui::list` shows items that make room when they are new, fade when they are gone and glide when they
  change places. `Ui::reveal` does it for a part of a page.
- `Scroll::show_items` shows hundreds of thousands of items of any height, and keeps in place what the
  user looks at while others come and go. `Scroll::scroll_to_item` goes to one of them.
- `Scroll::stick_to_end` starts at the end and follows what is added there, such as in a chat.
- `Context::play` plays a `Track`: values with a time and an `Easing` for each part, which can wait,
  repeat and turn around. `Context::replay` starts it again.
- `Context::animate_color` and `Context::animate_rect`.
- `Theme::motion_speed` and `Theme::motion_bounce` change the motion of all widgets.
  `Context::motion` applies them to motion of your own.
- `Op::translate` and `Outline::translate`.
- `Ui::columns` and `Ui::rows` divide the room: a `Length` is `Fixed`, as large as the contents with
  `Fit`, or a share of the rest with `Fill`.
- `Ui::transformed` turns, scales and moves widgets with a `Transform`. They are used as before, with the
  pointer, fingers and screen readers.
- `Theme::info`, `success`, `warning` and `danger` are the colors of messages, switches and what deletes
  something. `Theme::roundness` changes all corners, and `Theme::font` and `Theme::mono_font` the fonts.
- `Theme::words` holds everything that widgets say by themselves. There are `Words::ENGLISH` and
  `Words::THAI`.

Changed:

- Code that names every field of a `Theme` needs the new ones, or `..Theme::default()`.
- `Outline`, `Op::Icon` and `Op::Text` have an `angle`, which is 0 for what is upright.
- The icons are softer: tips and corners that were sharp are round now, such as those of `Star`,
  `Bolt`, `Moon` and `Play`. The cart has wheels that can be seen when it is small.
- `Icon` is `non_exhaustive`. Code that lists every icon in a `match` needs a `_` arm, and an icon
  cannot be turned into a number with `as` any more.

Fixed:

- Far down in a list of about a hundred thousand rows or more, a window kept drawing after scrolling
  and never slept.
- With a font that lacks a weight, such as Georgia without semibold, titles and buttons took another
  font. Now they take the closest weight of the same one.
- Something in a `Setting` that adapts to its space, such as segments, stayed too narrow.

## 0.4.0

Added:

- `App::follow_system_theme` makes the window light or dark like the system, and changes it when the
  system does. `Context::system_dark` tells what the system has. Both on Windows and macOS.
- `DataGrid::nested` shows rows that lie in others, which open and close with the pointer, the keys
  and screen readers.
- `Column::largest_first` sorts the largest to the top with the first click.
- `Chart::legend` names the colors of a `plain` chart too.
- The prelude has `Context`, which `Program::setup` needs.

Changed:

- `Headless` calls `Program::setup` before the first frame, as a window does. Code that called it by
  itself has to stop, or it happens twice.
- Code that lists every `GridEvent` in a `match` needs an arm for `GridEvent::Turned`.
- On Windows a program gives back the memory that only its start needed, once it rests a few seconds
  after its first picture, and again whenever none of its windows can be seen.
- Large programs need less memory. Texts that nobody shows any more have a limit, so a long table
  no longer fills the memory while it scrolls, and the history of a text field only keeps what an
  edit has changed, not the whole text.
- Typing into a long text, new texts and texts that stay the same take less time.

Fixed:

- With `TextStyle::max_lines` of two or more, the last line could start with a space. Text that fits
  was cut too early because of it.
- A long name of a series could reach beyond its chart.
- The title bar took the look of the system, and not that of the program, once the theme of the
  system changed on Windows.

## 0.3.0

Added:

- Touch screens. A finger scrolls what it is moved over, which glides on when it lets go. It opens
  menus by resting, and lifts what can be dragged the same way. Before, a finger was only taken for
  a mouse, so lists could not be scrolled with it.
- `Event::Touch` hands in what a finger does, for windows that are not made by winit.
- `Input::touch`, `Context::has_finger`, `Context::drag_sense` and `Context::may_lift` help own
  widgets that are dragged to work inside of what scrolls.
- `DataGrid`, a table for any number of rows, with sorting, columns to resize, and cells to select,
  copy and write into. `Tree` for things that lie in each other.
- `DockArea` shows panes with tabs that the user drags to other places.
- `ComboBox` finds one of many options by typing, and `Autocomplete` suggests how a text goes on.
- `DateRangePicker` and `RangeSlider` for a first and a last value.
- `Chip`, `TagField`, `Rating`, `Badge`, `Avatar` and `Banner`.
- `breadcrumbs`, `pagination`, `steps`, `skeleton`, `chip`, `badge` and `flow`, which places widgets
  in lines that wrap, for every `Ui`.
- `RichText` has bold, colored and crossed out words and links in one text, and `Markdown` shows
  headings, lists, tasks, quotes, tables and code. `Ui::layout_marked` does it for own widgets.
- `App::remember` opens the window where it was closed the last time. `DataGrid::widths` keeps the
  widths of columns, and `Dock::to_text` and `Dock::from_text` keep an arrangement.
- `Context::set_inspecting` shows what the pointer is on, how large it is, and what the last frame
  cost.
- `Context::open_window` opens more windows, which `Context::window` tells apart. They share the
  theme, the fonts and the images, and close with the first one.
- `TextField::styled` lets the user write bold, italic, underlined and crossed out words and code.
  `StyledText` holds them, and `Span::separate` helps to do the same elsewhere.
- Three features that are off by default: `dialogs` opens the windows of the system in which files
  are picked, `tray` puts an icon with a menu next to the clock, and `notifications` shows messages
  of the system.
- `Renderer::copy_images` and `TextEngine::same_fonts` help programs that draw several windows on
  their own.
- The showcase has a new page, Nursery, with all of these.
- The examples `table`, `form`, `dock` and `desktop`, and `CONTRIBUTING.md`.
- Every crate has a README of its own, and the README shows what is new in motion.

Changed:

- Code that lists every `Event` in a `match` needs an arm for `Event::Touch`.
- Code that lists every `Command` in a `match` needs arms for `Command::OpenWindow` and
  `Command::CloseWindow`. Code that writes out a whole `Gpu` needs its new field `instance`.
- `Theme::increase_contrast` also makes text, lines, fills and the focus stronger. Before, only the
  edge of glass changed. Code that writes out a whole `Surface` needs its new field `contrast`, or
  `..Surface::glass(0.0)`.
- `Sense::Press` reacts to a finger when it is lifted, because it may be about to scroll.
- `arboard` is only used on desktops. Elsewhere, text that was copied stays inside of the program.

Fixed:

- `row_right` and `row_centered` squeezed what fills the rest of its row, such as a `Segmented`,
  because the space on the left was taken off twice.
- `Scroll::scroll_to` had no effect on `show_rows` in the frame in which the rows appear.

## 0.2.2

Added:

- `Input::canceled` tells that a press ended because the window lost the focus, and not by hand.
- `Context::is_covered` tells whether the pointer is over a layer above the current one, such as a
  menu that was opened from it.
- `Ui::reachable` takes away the input of widgets without dimming them.
- `Program::images_lost` is called when the graphics card was gone and is back, to give the images
  their pixels again.

Fixed:

- A window stayed frozen for good, and kept the processor busy, once the graphics card was lost, such
  as by an update of its driver. It now opens the card again.
- A minimized window kept a whole processor busy. It now rests until it is back.
- Faint dots of other letters could show at the edge of icons while they change their size.
- The example `embed` drew far more frames than the screen can show, which took a whole processor.
- Emoji could vanish for good once so many had been on screen that the space for them was emptied.
- A window that loses the focus while the button is down no longer clicks, drops or finishes a swipe.
- A press that is pulled off a switch, a choice or a tab bar before it ends no longer changes it.
- Keys, letters, pasted text and modifier keys that arrive within one frame keep their order. Text
  from a bar code scanner could come out wrong, and a shortcut that was over within one frame was
  lost. A secondary click counts where it was, also when the pointer moves on in the same frame.
- `Ctrl`+`Backspace` in a password field no longer shows where its words are.
- A sheet that is closing takes no more clicks, and a double click on a menu item chooses it once.
- A click on the page no longer brings the page above what floats over it.
- A choice in a popover, and a menu in an island, no longer close what they are in.
- A wheel follows a list that got shorter, and a swipe row that is disabled while it moves comes to
  rest.

## 0.2.1

Changed:

- Programs are smaller. Alovira no longer asks wgpu for OpenGL, which it never used by itself.
  `WGPU_BACKEND=gl` therefore finds no graphics card. With the settings for `Cargo.toml` from the
  README, the showcase is almost a quarter smaller than before.
- On Windows a window appears at once, in the color of its theme, instead of after most of a second.
  Its first frame follows when the graphics card is ready, about a tenth of a second sooner than
  before. What you type or click until then is kept. See-through and hidden windows open as before.
- A key typed into a long text takes a fraction of the time, because only its own paragraph is laid
  out and drawn again.
- A picture of a film reaches the graphics card about four times as fast.
- Long lists, tables and pages with much text take less time for each frame.
- `TextLine::glyphs` tells which glyphs belong to a line.
- `Context::follow_theme` turns the color behind everything light or dark before the first frame, and
  `Gpu::for_surface` opens a graphics card for a surface that exists. Both are for programs with a
  window of their own.
- The example `greenhouse` has a new look, with pictures that it draws itself.

Fixed:

- Typing into a long text kept a layout for every key for half a minute, hundreds of megabytes for
  a text of 40 KB.
- The window is dark behind everything when the theme is. It stayed light gray, which made text
  hard to read in a dark window without a wallpaper. A color set with `Context::clear` stays.

## 0.2.0

Released on 2026-12-20.

Alovira can now be put inside of a game, sit on the desktop as an island, and play films. It has
materials other than glass, charts, and the widgets that larger apps need.

Added for programs with their own graphics:

- `Embedded` draws an interface inside of a program that has its own window and its own wgpu 31.
  Glass bends the picture of that program, and every event tells whom it was meant for.
- `Renderer::set_texture` shows other textures of that program. `Context::new_image` gives them a
  name.
- `Context::wants_pointer`, `wants_keyboard` and `is_widget_at`, and `cursor_icon` for winit.

Added for the desktop:

- `App`: `frameless`, `transparent`, `frosted`, `always_on_top`, `skip_task_bar`, `floating`,
  `fixed_size`, `position` and `top_center`.
- `App::click_through_gaps` hands clicks beside the widgets to the programs below. Only on Windows.
- `Command`: `KeepOnTop`, `ClickThrough`, `Minimize`, `ToggleMaximized` and `DragWindow`.
- `Island`, a small piece at the upper edge that grows when it is clicked.
- `TitleBar` and `Widgets::window_handle`, for windows without a frame.

Added widgets:

- `Chart` with lines, areas and bars, and the numbers below the pointer.
- `Split`, two panes with a line to drag between them.
- `Swipe`, a row that is pulled aside to reach its actions.
- `DatePicker` with `Date`, `TimePicker` with `Time`, and `Wheel`.
- `CommandPalette` and `Bubble`.
- `ResponseExt::popover` and `Widgets::close_popover`.
- `Window`: `resizable`, `snaps`, `height`, `material` and `place`.

Added for looks and pictures:

- Materials other than glass: `Finish`, `Material::made_of`, `Theme::made_of` and `Ui::made_of`.
- `Context::update_image` gives an image new pixels, for a film or a camera. Only the places that
  show it are drawn again.
- The icons `Maximize` and `Pin`.

Added for development:

- The examples `greenhouse`, `island`, `live_image` and `embed`.
- `Headless::transparent`, and `--float`, `--film` and `--bench` for the showcase.
- `Context::take_press`, for widgets that are pulled by what lies in them.

Changed:

- Windows open faster, need less memory, and stay asleep while nothing moves or while the
  pointer passes over things that do not react.
- Less is copied for glass, and less memory is reserved on the graphics card.
- `Power::Screen` is new and the default: the graphics card that drives the screen.

Fixed:

- A window smaller than 480 by 360 points now opens in the size that `App::size` asks for.

Coming from 0.1.0:

- Most programs need no change. Set the version to `0.2`.
- `Material` has the new field `finish`. Add it, or end the list of fields with
  `..Material::REGULAR`.
- `Cursor`, `Icon`, `Power` and `GpuError` have new variants. A `match` that lists them all needs
  the new ones, or a `_` arm.
- For the card that was used before, set `App::power(Power::Low)`.
- The prelude has new names, such as `Chart`, `Date`, `Split` and `Time`. Where one of them
  clashes with a name from another `*` import, import yours by name.
- To go back, set the version to `=0.1.0`. Alovira stores nothing on the disk.

## 0.1.0

Released on 2026-12-20.

First release: the core with layout, text and springs, the glass renderer on wgpu, the widgets,
the window for desktop programs, and a headless host for tests and pictures.
