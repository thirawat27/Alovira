# Own widgets and tests

[The guide](README.md) ·
[Own widgets](#own-widgets) ·
[Testing](#testing)

## Own widgets

A widget takes space, asks what happened there, and paints:

```rust
use alovira::prelude::*;

/// A dot that grows while the pointer is over it.
struct Dot(Color);

impl Widget for Dot {
    fn show(self, ui: &mut Ui) -> Response {
        let id = ui.name("dot");
        let r = ui.allocate_response(id, vec2(32.0, 32.0), Sense::Click);
        let size = if r.hovered() { 28.0 } else { 18.0 };
        let size = ui.ctx.animate(id.with("size"), size, Motion::BOUNCY);
        let place = Rect::from_center_size(r.rect.center(), Vec2::splat(size));
        ui.painter().fill(place, Corners::Capsule, self.0);
        r
    }
}

fn dots(ui: &mut Ui) {
    ui.row(|ui| {
        for color in [Color::RED, Color::ORANGE, Color::GREEN] {
            ui.add(Dot(color));
        }
    });
}
```

- `ui.painter()` draws shapes, lines, arcs, icons, text, images, shadows and glass.
- `ui.ctx.animate` follows a target with a spring, see [Motion](motion.md#motion). The window sleeps again by
  itself once it arrives.
- `ui.ctx.set(id, value)` and `ui.ctx.get(id)` keep state between frames.
- `ui.focusable(&r)` and `ui.describe(…)` open the widget to the keyboard and to screen readers. A text that it
  draws can be selected in `ui.selectable` after `ui.readable(place, &layout)`.
- `ui.ctx.hold_focus()` keeps the keyboard in a dialog of your own. Call it in every frame in which the
  dialog is open.

## Testing

`Tester` uses a program as a person would. It finds widgets by the names that screen readers say, and needs neither a
window nor a graphics card, so it also runs where there is none:

```rust
use alovira::Tester;
use alovira::prelude::*;

#[derive(Default)]
struct Guests {
    name: String,
    all: Vec<String>,
}

impl Program for Guests {
    fn ui(&mut self, ui: &mut Ui) {
        ui.text_field("Name", &mut self.name);
        if ui.button("Add").clicked() {
            self.all.push(std::mem::take(&mut self.name));
        }
        self.all.iter().for_each(|g| _ = ui.label(g.as_str()));
    }
}

#[test]
fn a_guest_is_on_the_list() {
    let mut test = Tester::new(Guests::default());
    test.write("Name", "Ada");
    test.click("Add");
    assert!(test.sees("Ada"));
    assert_eq!(test.program.all, ["Ada"]);
}
```

It scrolls to what is out of sight, and a test ends with a list of what there is when a name is missing. Time is
simulated, and only `wait_for`, for the work of a `Task`, takes real time.

`Headless` runs a program with a simulated clock and real pictures, but without a window:

```rust,no_run
use alovira::Headless;
use alovira::input::Event;
use alovira::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut clicks = 0;
    let mut program = |ui: &mut Ui| {
        if ui.button("Count").clicked() {
            clicks += 1;
        }
    };

    let mut window = Headless::new(400, 300, 1.0)?;
    assert!(window.settle(&mut program, 2.0), "it should come to rest");
    let button = vec2(20.0, 15.0);
    window.step(&mut program, 0.02, [Event::PointerMoved(button)]);
    window.step(&mut program, 0.02, [Event::PointerDown, Event::PointerUp]);
    window.settle(&mut program, 2.0);

    let picture = window.picture();
    assert_eq!((picture.width, picture.height), (400, 300));
    assert_eq!(clicks, 1);
    Ok(())
}
```

`settle` returns `false` when a program never stops drawing, which is worth a test of its own.

### Can everything be read and hit?

`ScreenCheck` draws a program in a small and a large window, light and dark, and with labels that are 35%
longer, as they may be in another language. It finds what people would stumble over there:

| `Flaw` | |
|---|---|
| `Shortened` | A text ends in dots |
| `CutOff` | A text goes beyond the window, and nothing scrolls it into sight |
| `Overlapping` | Two texts lie on each other |
| `Faint` | The contrast of a text is less than 3, measured in the picture. `contrast(4.5)` asks for more |
| `Small` | Something to press is less than 24 points wide or high |
| `Nameless` | Something to press has no name for screen readers |

```rust,no_run
use alovira::{Flaw, ScreenCheck};
use alovira::prelude::*;

#[test]
fn everything_can_be_read_and_hit() {
    let mut program = |ui: &mut Ui| _ = ui.button("Save");
    let check = ScreenCheck::new().sizes([(480, 640), (1280, 800)]);
    let mut found = check.run(&mut program).unwrap();
    // The names of files may be of any length.
    found.retain(|f| f.flaw != Flaw::Shortened || !f.what.ends_with(".pdf"));
    assert!(found.is_empty(), "{found:#?}");
}
```

Each `Finding` tells what is wrong with which text or widget, where it is, and in which window. `run_in`
looks at a program that runs already, such as one in which a test opened a dialog. No window opens, and a
graphics card that is only simulated, as on most servers, is enough. The showcase checks itself this way
with `cargo run --release -p showcase -- --check`.

## An assistant that sees your program

An assistant that writes code works better when it sees what it made. With the feature `mcp`, one that knows
the [Model Context Protocol](https://modelcontextprotocol.io) can look at your program and use it:

```rust,no_run
use alovira::{Mcp, prelude::*};

fn main() -> Result<(), Error> {
    let mut app = App::new("Notes");
    if cfg!(debug_assertions) {
        app = app.mcp(Mcp::new(7777));
    }
    app.run(|ui: &mut Ui| _ = ui.heading("Notes"))
}
```

Then tell the assistant where the program is. Most take it in a file such as `.mcp.json`:

```json
{ "mcpServers": { "notes": { "type": "http", "url": "http://127.0.0.1:7777/mcp" } } }
```

It has these tools. Each that does something waits until nothing moves and answers with what is there then:

| Tool | |
|---|---|
| `look` | Lists all that is in the window with names, states and places |
| `screenshot` | A picture with one pixel for each point, or more with `scale` |
| `click` `hover` `drag` `scroll` | Use what has a name or an id, or a place |
| `type_text` `press_key` | Type, and press keys such as `Ctrl+Z` |

It also works while the window is covered or minimized. `Headless::serve` does the same without any window,
for example on a server.

Whoever reaches the program this way can do all that you can do in it, so keep it out of what you give to
others. Nothing is there without the feature and the call. The program only listens to the computer it runs
on, and turns away pages in a browser. Where others have accounts on that computer, `Mcp::token` asks for a
secret as well, which belongs into the environment and not into the code.
