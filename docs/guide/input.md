# Keyboard and touch

[The guide](README.md) ·
[Keyboard](#keyboard) ·
[Touch](#touch)

## Keyboard

Tab moves between widgets, and stays in a dialog while one is open. Fields know the usual shortcuts.
React to your own like this. Control is the Command key on macOS:

```rust
use alovira::input::Key;
use alovira::prelude::*;

fn shortcuts(ui: &mut Ui, saved: &mut bool) {
    if ui.ctx.input.take_shortcut('s') {
        *saved = true;
    }
    if ui.ctx.input.take_key(Key::PageDown) {
        ui.toast("Next page");
    }
}
```

`ui.ctx.input.is_held(Key::Left)` tells whether a key is down, for something that moves as long as it is. Ask for the
next frame then with `ui.ctx.request_repaint()`. `Key` also has the function keys as `Key::F(5)`, and the keys that
play music.

### Undo

`History` takes changes of the state of your program back with Ctrl+Z, and brings them again with Ctrl+Y or
Ctrl+Shift+Z. It compares the state after each frame, so nothing has to tell it about a change. A drag is one step. A
field of text that has the focus takes the keys for itself:

```rust
use alovira::prelude::*;
use alovira::History;

#[derive(Clone, Default, PartialEq)]
struct Board {
    cards: Vec<String>,
}

fn page(ui: &mut Ui, board: &mut Board, history: &mut History<Board>) {
    if ui.button("Add").clicked() {
        board.cards.push("New card".into());
    }
    ui.enabled(history.can_undo(), |ui| {
        if ui.button("Undo").clicked() {
            history.undo(board);
        }
    });
    // At the end, after everything that changes the state.
    history.follow(ui.ctx, board);
}
```

### Selecting text

The texts of a program are not selected by the mouse. Where somebody wants to copy them, `ui.selectable` allows it. One
selection goes over labels, headings, Markdown, code and plain tables, and buttons in between still work:

```rust
use alovira::prelude::*;

fn order(ui: &mut Ui) {
    ui.selectable(|ui| {
        ui.heading("Order 1042");
        ui.label("It leaves on Monday.");
    });
}
```

## Touch

![A finger throws a shelf of records, taps one and pulls a slider](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp)

A finger clicks and drags like the mouse. It also scrolls, and what it throws glides on until it
comes to rest or is tapped. Resting on something for half a second opens its context menu, or lifts
it when it can be dragged. Sliders and switches keep the finger that lands on them.

An own widget that is dragged asks for `ui.ctx.drag_sense()` instead of `Sense::Drag`, so that a
finger can still scroll the list it is in, and drags once `ui.ctx.may_lift()` is true.

Two fingers move and zoom what zooms: canvases, maps, pages and charts. So do two fingers on a touch pad, and Ctrl
with the wheel. An own widget asks `ui.ctx.pinch(id, area)`.
