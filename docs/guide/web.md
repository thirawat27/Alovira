# In a browser

[The guide](README.md) ·
[First page](#first-page) ·
[What is different](#what-is-different)

A program also runs in a page, drawn with WebGPU by the same code. Chrome and Edge have it, Safari from version 26,
and Firefox on Windows and macOS. Without it the page says so in a sentence. It was tried only in Chromium so far.

## First page

Turn on the feature `web`. It changes nothing on other systems:

```sh
cargo add alovira --features web
rustup target add wasm32-unknown-unknown
```

A page cannot see the fonts of the computer, so the program brings its own. Without one there is no text:

```rust,ignore
use alovira::Context;
use alovira::prelude::*;

#[derive(Default)]
struct Page {
    name: String,
}

impl Program for Page {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.text.add_font(include_bytes!("../Inter-Regular.otf").to_vec());
        ctx.theme.font = Some("Inter".into());
    }

    fn ui(&mut self, ui: &mut Ui) {
        ui.padded(24.0, |ui| {
            ui.heading("Hello");
            ui.text_field("Your name", &mut self.name);
        });
    }
}

fn main() -> Result<(), Error> {
    App::new("Hello").run_program(Page::default())
}
```

`wasm-bindgen` makes the files for the page. It has to be the version that `cargo tree -i wasm-bindgen --target
wasm32-unknown-unknown` shows:

```sh
cargo install wasm-bindgen-cli --version 0.2.131
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir site target/wasm32-unknown-unknown/release/hello.wasm
```

The page itself is `site/index.html`:

```html
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>Hello</title>
<script type="module">
  import init from "./hello.js";
  // `main` ends with this "error", because the program goes on after it.
  init().catch(e => { if (!String(e).includes("control flow")) throw e; });
</script>
</html>
```

Any web server shows it, such as `python3 -m http.server --directory site`. A file that is opened directly does not
work.

The program fills the page. To put it into a page with other things, give that page a canvas with this name. Its
style says how large it is:

```html
<canvas id="alovira" style="width: 480px; height: 300px"></canvas>
```

## What is different

- `run` never returns, and nothing after it in `main` runs.
- The page decides about the size. Options for the frame, the place and the icon of a window do nothing, and
  `open_window` opens none.
- There are no other threads. `std::thread::spawn` and `std::time::Instant::now` end the program with an error.
  `ui.ctx.time()` tells the time, and the crate `web-time` has clocks for both worlds. The pages of a `PdfFile` and
  the pictures of a `Map` are made between the frames, and so is the work of a `Task`, during which the page stands
  still. A `Store` keeps its values in the browser.
- Copying and pasting use the clipboard of the browser, which may ask the user first, and needs `https` or
  `localhost`.
- File dialogs are answered as if the user closed them. There is no tray, there are no messages of the system, and
  `Print`, `Headless` and `ScreenCheck` do not work.
- While somebody writes, a field that nobody sees lies at the caret and has the focus of the page. Through it
  phones open their keyboard, and input methods work, which Chinese, Japanese and Korean need. On an iPhone,
  where nobody tried it yet, the keyboard may only come with the second tap. Keyboards of phones do not know that
  a field is for a password, and may suggest what was written there.
- Screen readers find a button before the program, "Turn on the screen reader for this page", which nobody else sees.
  After a press on it, or after `ui.ctx.set_accessibility(true)`, there is an element without a look for each widget,
  with its role, its name and its state. Browsers do not tell whether a screen reader runs, and the elements would
  cost everybody else time. The tree was checked in Chrome. Nobody tried it with a screen reader yet.
