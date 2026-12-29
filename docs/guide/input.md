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

## Touch

![A finger throws a shelf of records, taps one and pulls a slider](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp)

A finger clicks and drags like the mouse. It also scrolls, and what it throws glides on until it
comes to rest or is tapped. Resting on something for half a second opens its context menu, or lifts
it when it can be dragged. Sliders and switches keep the finger that lands on them.

An own widget that is dragged asks for `ui.ctx.drag_sense()` instead of `Sense::Drag`, so that a
finger can still scroll the list it is in, and drags once `ui.ctx.may_lift()` is true.

Two fingers move and zoom what zooms: canvases, maps, pages and charts. So do two fingers on a touch pad, and Ctrl
with the wheel. An own widget asks `ui.ctx.pinch(id, area)`.
