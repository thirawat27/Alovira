# Changelog

## Unreleased

Changed:

- A window changes its size smoothly with very long pages. Text that has room in its line is laid out once, and not
  again for every width: a page with 5,000 labels takes less than a millisecond for a frame, where it took more than
  20.
- A change in `Cells` only works out the formulas that depend on it. In a sheet with thousands of sums, writing into
  a cell held up the window for almost half a second.
- Sliders, steppers, dials, fields, segments, rows, charts, a `Stat`, a `Sparkline`, the tasks of a `Gantt` and the
  nodes of a `NodeEditor` take next to nothing while they are scrolled out of sight, as buttons and switches did
  before. A page with 2,000 `Stat` needs a thirtieth of the time. Screen readers still find all of them.
- A line on a `Map` leaves out points that fall together. One with 50,000 points needs a fraction of the time and
  memory.

Fixed:

- A finger scrolls sideways the way it moves in a window that is read from the right. It went the other way.
- Glass no longer turns black when other glass in the window gets a sharp backdrop and both together span all of it.
- Letters and icons for which the graphics card has no room are left out alone. All that was drawn after them was
  missing as well.
- The pointer stays where it is when the zoom changes in a window that is read from the right.
- A copy of a `Printout` keeps its pages when the other one lets go of its pictures.
- A long paragraph in a field no longer slows down every frame while a screen reader runs.
- `Embedded` tells that a pasted picture belongs to the interface while a field has the focus.
- Formulas about large ranges that are mostly empty, such as `=SUM(A1:Z1000000)`, take no time, and formulas no longer
  copy the texts they read.
- The numbers at the axis of a chart differ from each other when its steps are very small.
- A picture of an `Animation` may stay for any time. A very long one ended the program.
- Pictures and private messages that a program writes into a `Terminal` no longer become its title.
- Very long names in a `JsonView` are shortened like its values.
- A `Canvas` whose grid has next to no distance no longer hangs.
- A `PageView` turns short pages one by one. It left some out, and did not go back.
- A `PlayerBar` with almost no width no longer ends the program.
- `hover_card` opens on labels that have the same text, and screen readers say the tooltip of a label.
- The focus returns to an `IconPicker`, or to a `MenuButton` with a name, when its icon changed.
- A tile of a `Dashboard` goes back when the window loses the focus while it is dragged.
- Messages for which there is no room among the others are neither drawn nor told to screen readers.
- The inspector finds and outlines the right place in a window that is read from the right.
- A very long line with many colors no longer stops the program for seconds, such as in a `CodeEditor` or in Markdown.
  In one paragraph, the weight, the font and the size of letters can change up to 8000 times.
- A `Pivot` with many thousand rows no longer stops the program. It only lays out what is in sight, and so do a
  `Chart` with many labels, a `Heatmap` and a `Gantt`.
- A `MultiSelect` with very many chosen options, and any other very long name in one line, only lays out its beginning.
- A `JsonView` shows a mistake in a long text with what is around it instead of all of the text, which took long with
  every letter that was written. Its button still copies all of it.
- The text on glass fits to what is behind it also when more than 512 pieces of glass are in a window.
- A `DataGrid` tells of `GridEvent::Filtered` also when something else happens in the same frame.

## 0.15.0

Added:

- `Task` does slow work in a thread and wakes the window when it is done.
- `Store` keeps settings from one start of the program to the next.
- `Theme::right_to_left` turns the whole window around for languages that are read from the right.
  `Ui::left_to_right` leaves a part as it is, and `Context::is_mirrored` tells what is turned around.
- Screen readers learn how tables, trees and headings are built, which one of how many a tab, a menu item or a line
  of a tree is, and where the caret of a field is, which they can move. They also say the text of a tooltip.
  `AccessNode` has `parent`, `level`, `place`, `size`, `cell`, `selection` and `hint` for that, and `Role` has
  `Table`, `Row`, `Cell`, `ColumnHeader`, `Tree` and `TreeItem`.
- Screen readers can use a program in a browser. They find a button that turns it on, or the program does so with
  `Context::set_accessibility`.
- The feature `android-screen-reader` lets TalkBack and others into a program since Android 10. A swipe goes from
  widget to widget, and a double tap uses one. Laying a finger on a widget does not say its name yet. Nobody
  tried it on a device yet.
- `Key` has `F`, `Insert`, `Menu` and the keys that play music. `Input::is_held` tells whether a key is down, and
  `Input::middle_clicked` whether the button in the middle of the mouse was clicked. The events are `Event::KeyUp` and
  `Event::MiddleClick`.
- `Command` has `FullScreen`, `RequestAttention`, `SetSize`, `SetPosition` and `HideFromCapture`, and
  `Context::window_state` tells whether a window is maximized, fills the screen or is minimized.
- `Context::set_zoom` shows everything in a window larger or smaller, and `Context::zoom_with_keys` lets the user do it
  with Ctrl and plus, minus or zero.
- `MenuItem::submenu` opens another menu from an item. Arrow keys, the pointer and screen readers go into it.
- `Tester` uses a program in its tests as a person would: `test.write("Name", "Ada")`, `test.click("Add")`,
  `test.sees("Ada")`. It needs neither a window nor a graphics card.
- `ui.selectable` lets the user select the labels, headings, Markdown, code and plain tables in it with the mouse, and
  copy them. A widget that draws a text itself takes part with `Ui::readable`.
- The feature `clipboard-images` copies and pastes pictures: `Context::copy_image` and `Context::pasted_image`. `Tester`
  does it as well.
- The feature `drag-files` lets the user pull files out of the window on Windows and macOS, with
  `ResponseExt::drag_files` or `Context::drag_files`.
- `History` takes changes of the state of a program back, and brings them again.

Changed:

- A page with thousands of buttons, switches or check boxes takes a fraction of the time for each frame, because
  those out of sight only take their space.
- Long pages and long texts appear faster, those in Thai in less than half of the time. The glyphs of words that
  repeat are remembered, up to a limit.
- The left and right arrow keys go where they point in a text field with Arabic or Hebrew. They went the other way.

Fixed:

- The dots of a shortened text with `TextAlign::End` stay inside of its room.

## 0.14.0

Added:

- A finger that rests on a `TextField` opens a menu to cut, copy, paste and select everything. Before, nothing could
  be pasted on a phone. A `context_menu` that the program gives the field takes its place. `Words` has `cut`, `paste`
  and `select_all`.

Changed:

- Programs run on iOS, which was tried in the simulators of iPhone and iPad, and never on a device. Nobody typed Thai
  or turned the screen on an iPad yet. The simulator needs a changed `wgpu-hal`, see
  [On phones](docs/guide/phones.md).
- On iOS copying and pasting reach other programs, and links open in the browser. `App::follow_system_theme` and
  `ui.ctx.system_dark` tell whether the iPhone or iPad is dark. Since iOS 15 the keyboard counts as something that
  covers the program, so it no longer hides the field. No program has to change.

Fixed:

- On iPhones before the 8 and in the simulator of iOS the graphics card was asked for more than it has and than is
  needed, so there was no window, and nothing said why. An error at the start is now in the log of an iPhone.
- Programs that are built with the SDK of iOS 27 show their window, and Cmd+V works on iOS, with `nexaccess-winit`
  0.1.1.
- The Return key of the keyboard on the screen of an iPhone or iPad works. Nothing happened before.
- On a phone a scrolling page follows the field that is written into when the keyboard comes up. It stayed behind the
  keyboard until the user scrolled.

## 0.13.2

Changed:

- A `PdfFile` keeps no more than 256 MB of pictures for pages that are out of sight.
- A formula that puts a number into a text writes it with 15 digits, as other spreadsheets do. It had 10, so an
  amount of a billion lost what is behind the point.
- What Markdown and GIF files need no longer grows without a limit: a text with many addresses without an end, or
  a picture far larger than its canvas, could hold up the window for minutes.
- In a browser input methods work, which Chinese, Japanese and Korean need, and phones open their keyboard for a
  field. No program has to change.
- On Android 10 and later the keyboard writes all languages, such as Thai, Chinese and Japanese, and its suggested
  words. It could only type single keys. No program has to change.
- On Android `App::follow_system_theme` and `ui.ctx.system_dark` tell whether the phone is dark.

Fixed:

- On Android 15 and later the bars, the camera and the keyboard covered what a program shows, if it is built for
  these versions.
- Cards and everything else in `Ui::padded` lost the space at their upper edge where a page is longer than its
  window.
- A font from `add_font` or `Theme::font` counts before one of the system with the same name. On Android, which has a
  Noto Sans Thai of its own, a text got some weights from there.
- Digits stay to be seen when the font has none. They could come from the font for emoji, which draws nothing for
  them.
- A window that got another size in a frame without anything to draw ended the program.
- `animate` with a large number, such as an amount of money, never came to rest, and kept drawing for ever beside
  its target.
- Cells that are copied keep their last row when they are pasted, also when it is empty.
- `QrCode::prompt_pay` took a phone number that begins with 0066 for that of a citizen.
- A `Cascade` without options yet, because they are still on their way, ended a debug build when it was opened.
- A text with marks that `max_lines` cuts at a line break has its dots again. Those of a line that is too long
  have the color of what they stand for, not that of the first word.
- `Embedded::event` told for a moved pointer whether the place before belongs to the interface.
- A click into the middle of a `Sunburst` chose the part that the arrow keys were at.
- Emoji such as a check mark take two places in a `Terminal`, and what was selected is let go of when a program
  changes the screen.
- A `ThemeFile` that another program held for a moment was not read again until it changed.
- `Theme::font` takes a better font of its list also when that is added later.
- A filter for numbers understands the minus sign that this library writes.
- An agent that sends too much over `Mcp` is told so. The connection broke before the answer arrived.
- A very small preview of a very large printed page had wrong colors.

## 0.13.1

Changed:

- A `LogView` that leaves lines out needs much less time and memory with very many lines.
- A `Pivot` adds up a long list several times faster, and only draws the rows that can be seen.
- A long text, such as a file with 2,000 lines, appears in half the time.
- `Markdown` that gets longer, such as an answer that is still being written, is only read again at its end.
- A `CodeEditor` with a very long file needs a fraction of the time, a `BoxPlot` hardly any while its values stay
  the same, and a `Tree` with many rows half of it.
- Text with marks, such as bold words and links, is found again faster.

## 0.13.0

Conversations, tools for larger programs, and a spreadsheet. No program has to change.
[Upgrading](docs/upgrading.md) names what looks or behaves a little different.

Added:

- For conversations and assistants: `ChatList`, which stays at the newest message, `ChatInput`, `Trace` for the
  steps of an answer, `Approval` and `Sources`.
- `Spreadsheet` and `Cells`, a table with formulas, 34 functions, undo, and copying from and to other programs.
- `Toolbar`, `Ribbon` and `StatusBar`. Tools without room go into a menu, or their group folds into a button.
- `WeekPicker`, `QuarterPicker`, `MentionField`, `TreeSelect`, `EmojiPicker` and `Questionnaire`.
- `JsonView`, `Terminal` with `TerminalView`, `Sunburst` and `Watermark`.
- `Animation` and `Film` play pictures that move, also from GIF files, and from WebP files with the feature `webp`.
  `Animation::pixels` has the picture that is seen, also of a file with only one.
- `DataGrid::written`, for cells that are written into with something else than what they show.
- `Rewind` keeps the states of a program while you develop it, goes back through them, and goes on from any.
- `ScreenCheck` draws a program in windows of several sizes, light and dark, also with longer labels, and finds
  texts that are shortened, cut off, covered or faint, and what is too small to press or has no name. It opens no
  window, so it fits into the tests of a program.
- The feature `mcp` lets an assistant on the same computer see a program and use it while you develop it, over the
  Model Context Protocol. `App::mcp` turns it on for a window, and `Headless::serve` without one.
- The feature `web` runs a program in a browser that has WebGPU. [In a browser](docs/guide/web.md) shows how, and
  what does not work there yet.
- The feature `android` runs a program on Android, and `android_main!` starts it. Programs also build for iOS, where
  none ran yet. [On phones](docs/guide/phones.md) shows how, and what does not work there yet.
- `Context::safe_area` is the part of the window that a phone does not cover with its bars, its camera or its
  keyboard. `Viewport::with_insets` sets it for tests. Elsewhere it is the whole window.
- `TextLayout::areas` has the places of the letters between two bytes, such as those of a link.

Changed, after `ScreenCheck` looked at the showcase:

- Hints in fields and other quiet text have more contrast, and so have the options of `Segmented` that are not
  chosen, the chosen name in a `TabBar`, and the letters on buttons in a color.
- A `TabBar` with too little room for its names shows only the icons, and a tip tells the name. The names ended in
  dots before.
- Links, short tasks in a `Gantt` and the ports of a `NodeEditor` can be hit in at least 24 by 24 points.
- Long names in a `Gantt` and at the ports of a node use the room that is free.

Fixed:

- A text with line breaks ends at its limit of lines, instead of going on below it.
- A font whose range of weights is the wrong way around no longer ends the program, and corners with a huge or
  endless radius are drawn as round as they can be.
- A page that is too large for the graphics card is printed as a whole. A part of it was missing before.
- After `MapTiles::reload` a picture that was asked for before it no longer shows up, and those that failed and
  went out of sight are forgotten.
- A `Map` keeps the point below the pointer where it is when it cannot zoom out any further.
- A `Board` moves the card that is held, also when the program changes the lists meanwhile. A `Dashboard` may get
  fewer columns while a tile is held, and a seat that was taken meanwhile cannot be chosen with the keys.
- `FilterRule` and the filters of a `DataGrid` find the number in texts such as `5-pack` or `2024-01-05`, and take
  `>1,000`. `FilterTest::Is` only compares numbers when the whole text is one.
- Cells with tabs or line breaks are copied so that they are pasted as one cell.
- A `Sparkline` with more values than points shows its peaks, and costs less.
- A task that begins after the last day of a `Gantt` no longer leaves something to click beside it.
- The same people of an `OrgChart` stay folded when others come or go.
- A long `DiffView` only lays out the lines that are seen.
- `HexView::chosen` can also be used with the keys.
- A line under or through a text is drawn once where a long word breaks, and a link there is only where its
  letters are.
- `controls` in a theme file also changes what is held, as a `Style` does.
- The ring around what has the focus is parallel to cut and scooped corners too.
- `Context::move_focus_to` also reaches a widget that comes with the next frame.
- The weave and the edge of a finish grow with what is made of it.
- A theme with a font that is not there no longer looks for it in every frame, and finds it when it comes later.
- A `MaskField` whose form has digits of its own, such as `+66 ##-###`, no longer takes them for input.
- Shift and a click in a `DataGrid` go on from the selected cell, also when the keys went there. Pulling over the
  edge scrolls as fast on any screen, and an arrow that a finger taps while a cell is written still turns its row.
- `CodeEditor` keeps the breaks of Windows files whole, a deleted block takes its fold along, the caret stays where
  it is beside a new comment, all places are replaced however many there are, and a Greek word is found in capitals.
- A `Sankey` leaves out only what flows back, and not all that comes after it.
- A `ColorPicker` without `alpha` keeps the opacity when a color of its palette is chosen.
- A `Histogram` with many steps has numbers up to its end, and they are round.
- The up key moves a tile of a `Dashboard` past a tall one.
- `Crop` does not change what is only held, a line of a `SignaturePad` that was taken away does not go on in the one
  before it, and a `Sparkline` says only numbers.
- A `Marquee` that is out of sight no longer keeps the window drawing, and a dialog that closes no longer gets pale
  at once.
- The line around a highlighted `PriceCard` has the corners that the theme gives cards.
- On macOS, Control with Command is no longer taken for Command alone in a `Shortcut`.
- A `Syntax` with empty signs for texts or comments no longer runs without an end.

## 0.12.0

Seven styles, one theme for a whole project, and larger pieces for work: a code editor, nodes, maps, dashboards,
forms, documents and paper. No program has to change.
[Upgrading](docs/upgrading.md) names what looks or behaves a little different.

Added:

- `Style` changes the whole look at once: `GLASS`, `FLAT`, `COMPACT`, `BOLD`, `SOFT`, `EDITORIAL` and `TERMINAL`.
  `Theme::styled` puts one on. `Finish::flat` draws surfaces as plain shapes with a border and shadows, without
  glass.
- One theme for a whole project: `Theme::parts` gives buttons, cards, fields, menus and windows a look of their own,
  `OwnColor` and `OwnNumber` hold values of the program, and `Theme::check` finds colors that are hard to read.
- With the feature `theme-files`, `Theme::from_toml` reads a theme from a file, and `ThemeFile` follows the file while
  the program runs.
- `Corners::Cut`, `Corners::Scoop` and `Corners::Each`, which gives every corner its own radius.
  `Theme::corner_shape` and `PartLook::corners` choose how corners are made.
- `Theme::bordered` and `PartLook::bordered` put a line around widgets of every material, glass too.
- `Theme::background`, `Theme::density`, `Theme::pill_roundness` and `Theme::fields`.
- Text wraps between the words of Thai, Lao, Khmer and Burmese, and the caret goes from word to word in them.
- `CodeEditor`: colors for the words of a language, blocks that fold, finding and replacing, and lines that are
  indented, commented and moved with the keys. Only lines that are seen or that changed cost time, so that a key
  in 20,000 lines takes less than a millisecond.
- `Canvas`, which moves and zooms with widgets on it, and `NodeEditor`, whose nodes the user links.
- `Map`, with pictures from any server of tiles, pins, lines and widgets on it.
- `Dashboard`, whose tiles are moved and resized, and `Form` with `Rule`, which checks its fields.
- `PropertyGrid`, `Scatter`, `Histogram`, and `Chart::candles` for prices. `zooms` looks at a part of a chart.
- `DataGrid` selects several cells, copies and pastes tables between it and spreadsheets, and has `frozen` columns,
  `filters` and a `summary`.
- `PageView` shows documents. With the feature `pdf`, `PdfFile` reads them from PDF files.
- With the feature `print`, `Print` draws pages for paper with the same widgets, saves them as a PDF file, or opens
  them to be printed.
- Two fingers zoom on a screen and on a touch pad, and Ctrl with the wheel does the same. Own widgets ask
  `Context::pinch`.
- With the feature `live` there is the program `alovira-live`, which builds yours again when its files change.
- `Context::keep_tab` for widgets that use the Tab key, and `Context::move_focus_to`, which also scrolls
  to the widget.
- `QrCode`, with any text of up to 2,953 bytes, and `QrCode::prompt_pay` for payments in Thailand. `Barcode` for
  Code 128 and EAN-13.
- `ScreenKeyboard` in English and Thai, `MaskField` for numbers that are always written in the same form, with the check
  of a Thai citizen number, and `SeatMap`.
- `Cascade`, a choice in steps, and `Filters`, conditions that the user puts together.
- `Sankey`, `BoxPlot`, `Bullet`, `Sparkline`, `Pivot` and `OrgChart`.
- `Crop` for a part of a picture, `HexView` for the bytes of a file, and `Masonry` for things of any height.
- The showcase has waterworks and a cinema, which show the new widgets. The map is the one of OpenStreetMap.

Changed:

- The README is short, and the [guide](docs/guide/README.md) has the rest.
- `Finish::border` also shows on glass that has one. No glass had one before.

## 0.11.0

33 more widgets, layouts that follow the width of the window, any font for any text, and 755 more icons. No
program has to change.
[Upgrading](docs/upgrading.md) names three keys and presses that do something else.

Added:

- 755 more icons, 2,620 in all: charts, parts of an interface, tools for drawing and text, medicine, science,
  space, animals, food, sports, travel, energy, homes, clothes, faces and currencies.
- Nine more small marks on the icons that have them: `EDIT`, `LOCK`, `GEAR`, `USER`, `LINK`, `REFRESH`, `HELP`,
  `BOLT` and `SPARKLE`, such as `DOCUMENT_EDIT` and `USER_GEAR`.
- `MonthView`, a month with marked days, and `WeekView`, the hours of some days with what happens in them.
- `CodeBlock`, code with numbers, marked lines and a button that copies it.
- `Knob`, `TransferList`, `SignaturePad`, `Compare`, `Waveform`, `Countdown` and `Tour`.
- `hover_card` for every response: a card that opens while the pointer rests on a widget.
- `Breakdown::ring` shows the parts of a whole as a ring, and `Breakdown::middle` writes into it.
- For numbers: `Rings`, `Radar`, `Funnel`, `Treemap`, `RollingNumber` and `Gantt`.
- For work: `Board`, `Checklist`, `Poll`, `DiffView`, `LogView` and `SpeedDial`.
- To choose and type: `FontPicker`, `IconPicker`, `GradientEditor`, `CurveEditor`, `NumberPad`, `ShortcutField` and
  `StrengthMeter`.
- To look and listen: `Gallery`, `PlayerBar` and `Marquee`.
- Layouts that adapt: `NavFrame` shows the pages of a program as a list, as icons or as a bar at the bottom.
  `ui.stacking` puts columns below each other in a narrow region, `ui.tiles` places as many side by side as fit,
  and `ui.room` tells how wide the region is. `Theme::breakpoints` says where that changes.
- `TextStyle` has a `font`, `italic`, `line_height`, `letter_spacing`, `align` and `features` of the font, such as
  digits of one width. `Weight` goes from `Thin` to `Black`.
- `Mark::font`, `Mark::weight`, `Mark::raise`, `Mark::SUPERSCRIPT` and `Mark::SUBSCRIPT` for parts of a text.
- `Theme::title_font`, `Theme::fallback_fonts` and `Theme::line_height`. `TextEngine::families` lists the fonts
  there are, and `TextEngine::has_family` tells about one.
- `Button::name` says what a button with only an icon is for, to screen readers.
- `Words` has `add`, `add_all`, `remove_all`, `clear`, `back`, `next`, `finish`, `days`, `hours`, `minutes`,
  `seconds`, `weak`, `fair`, `good`, `strong`, `usual_font`, `press_keys`, `no_shortcut`, `play`, `pause` and
  `previous`, in English and Thai.
- The showcase has a bakery that shows the new widgets, and a page to try fonts on.

Changed:

- On Linux, screen readers and the tray are on zbus 6, and zbus 5 is no longer built. Screen readers are reached
  through `nexaccess-winit`, on macOS too, and the tray uses `ksni` 0.4.
- Markdown is shown without a copy of its text in every frame, rows of a table that cannot be seen cost less, and
  a list with a search field that is empty is not made anew.

Fixed:

- A `DataGrid` without columns no longer ends the program at the first arrow key.
- Undo in a text field brings back runs of deleted letters in every script, and not only in some.
- Alt with a letter types nothing on Windows and Linux, because it belongs to menus and shortcuts. AltGr and the
  Option key of a Mac still type.
- A key that was held before the window got the focus is not taken as pressed, such as the Enter that started
  the program.
- Arrow keys move a slider of whole numbers whose step is nothing.
- A slider with steps such as 0.1 reaches the end of its range. It stopped at 9.9 of 10.
- Combo boxes mark an option that there is after the options became fewer.
- A press that begins inside of an open menu, but not on an item, no longer chooses the item it ends on.
- A `Carousel` shows a page when its last pages are gone.
- `PageHeader` and `Setting` with nothing in them no longer draw frame after frame.
- A widget that did not get the focus no longer scrolls the page later.
- Markdown reads a table right below a line of text.
- Lines of marked text are as large as their largest letters, and large letters in tight lines are not cut off at
  the edge.
- Glass whose body is beyond the edge of the window shows its shadow, which falls on everything below it.
- Glass that is gone no longer keeps the window looking at the backdrop again.
- The renderer shows the same picture again when it is asked twice for one frame, and not an empty one.
- Nothing is drawn at places that are no numbers.
- On Linux, a message of D-Bus with a field that is not known no longer cuts the program off from the screen
  reader, the tray and the messages of the system.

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
