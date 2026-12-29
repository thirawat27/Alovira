# Lists and motion

[The guide](README.md) ·
[Lists and dragging](#lists-and-dragging) ·
[Motion](#motion)

## Lists and dragging

A long list only runs the code of what can be seen. `show_items` is for items of any height, such as
in a chat or a feed:

```rust
use alovira::prelude::*;

struct Message {
    id: u64,
    text: String,
}

fn chat(ui: &mut Ui, messages: &[Message]) {
    let area = Scroll::vertical().stick_to_end();
    // An item counts as 40 points high until it is seen.
    area.show_items(ui, 40.0, messages.len(), |i| messages[i].id, |ui, i| {
        ui.label(messages[i].text.as_str());
    });
}
```

- What the user reads stays where it is while items come and go above it, so older messages can be
  loaded at any time. Give each item a key that moves with it, not its index.
- `stick_to_end` starts at the end and follows what is added there, until the user scrolls up. It
  works for every `Scroll`.
- `scroll_to_item` goes to one of them.

`show_rows` is for rows of the same height:

```rust
use alovira::prelude::*;

fn log(ui: &mut Ui, lines: &[String]) {
    Scroll::vertical().show_rows(ui, 24.0, lines.len(), |ui, visible| {
        for i in visible {
            ui.keyed(i, |ui| ui.label(&lines[i]));
        }
    });
}
```

`reorder` sorts a list by dragging. With `drag_source` and `drop_zone` you move values of any
type between places:

```rust
use alovira::prelude::*;

fn board(ui: &mut Ui, order: &mut Vec<String>, todo: &mut Vec<String>, done: &mut Vec<String>) {
    ui.reorder("order", order, |ui, name| {
        ui.label(name);
    });

    ui.grid(2, 16.0, |ui, column| {
        if column == 0 {
            for (i, task) in todo.iter().enumerate() {
                ui.drag_source(task, i, |ui| {
                    ui.label(task);
                });
            }
            return;
        }
        let (_, dropped) = ui.drop_zone::<usize, _>("done", (0.0, 200.0), |ui| {
            for task in done.iter() {
                ui.label(task);
            }
        });
        if let Some(i) = dropped {
            done.push(todo.remove(i));
        }
    });
}
```

## Motion

The widgets move by themselves. This is for what you add.

### Lists that change

`ui.list` lets new items make room and appear, lets those that are gone fade and close their gap, and
lets items glide when they change places. Change the list however you like, for example with `retain`,
`sort` or data from a server:

```rust
use alovira::prelude::*;

struct Song {
    id: u32,
    name: String,
}

fn songs(ui: &mut Ui, songs: &mut Vec<Song>) {
    let mut gone = None;
    ui.list("songs", songs.iter_mut(), |song| song.id, |ui, song| {
        ui.row(|ui| {
            ui.label(song.name.as_str());
            if ui.icon_button(Icon::Close).clicked() {
                gone = Some(song.id);
            }
        });
    });
    songs.retain(|song| Some(song.id) != gone);
    ui.reveal("empty", songs.is_empty(), |ui| ui.secondary("Nothing to play."));
}
```

- The key of an item has to stay the same while the item moves, so take its number and not its index.
- `ui.reveal` does the same for a single part of a page.
- Inside of `ui.row` the items go side by side.
- Every item is laid out in every frame. For thousands of them take
  [`show_items`](#lists-and-dragging), a table or a tree.

### Values that follow or play

| | |
|---|---|
| `ui.ctx.animate(id, target, motion)` | A number that follows its target with a spring, also when the target changes on the way. `animate_vec2`, `animate_rect` and `animate_color` do it for others |
| `ui.ctx.play(id, &track)` | Plays a `Track`, which has a time for each part. It starts when it is shown first. `replay` starts it again, and `is_playing` tells whether it is over |
| `ui.ctx.morph(key, view, rect)` | Moves something from one page to another, such as a cover that grows |

```rust
use alovira::prelude::*;

/// Dots that appear one after the other, and then pulse.
fn dots(ui: &mut Ui) {
    let r = ui.allocate(vec2(60.0, 20.0));
    for i in 0..3 {
        let pulse = Track::new(0.3)
            .delay(0.15 * i as f32)
            .to(1.0, 0.4, Easing::OUT)
            .to(0.3, 0.4, Easing::IN)
            .wait(0.6)
            .forever();
        let opacity = ui.ctx.play(Id::new(("dot", i)), &pulse);
        let at = vec2(r.min.x + 10.0 + 20.0 * i as f32, r.center().y);
        let dot = Rect::from_center_size(at, vec2(10.0, 10.0));
        ui.painter().fill(dot, Corners::Capsule, Color::BLUE.alpha(opacity));
    }
}
```

- `Motion::SNAP`, `SMOOTH`, `PRESS` and `BOUNCY` are springs, and `Motion::new(response, damping)` makes
  your own: the seconds of a swing, and 1 for no overshoot or less for more.
- `Easing::LINEAR`, `IN`, `OUT`, `IN_OUT` and `OVERSHOOT` are curves, and `Easing::bezier` takes the four
  numbers of `cubic-bezier` in CSS.
- A track can `wait`, start after a `delay`, `repeat`, go on `forever` and move `back_and_forth`. It
  takes numbers, `Vec2`, `Rect`, `Color` and whatever implements `Blend`.
- The window sleeps while nothing moves, also during a `wait`.

### Turned and scaled

`ui.transformed` turns, scales and moves whatever is in it. Buttons, fields, lists and glass work there
as usual, and menus open turned as well. The layout takes the space it would have without it, so
nothing around moves:

```rust
use alovira::prelude::*;

/// A card that lifts and tilts while the pointer is on it.
fn card(ui: &mut Ui) {
    let id = ui.id().with("lift");
    let on = ui.ctx.get::<bool>(id);
    let t = ui.ctx.animate(id.with("t"), if on { 1.0 } else { 0.0 }, Motion::BOUNCY);
    let tilt = Transform::turn(-0.04 * t).scaled(1.0 + 0.06 * t);
    let placed = ui.transformed(tilt, |ui| ui.card(|ui| ui.button("Open")));
    let over = ui.ctx.input.pointer.is_some_and(|p| placed.rect.contains(p));
    ui.ctx.set(id, over);
}
```

- Angles are in radians and clockwise. The middle stays where it is, or the point from `.around(…)`.
- Dialogs belong outside of it, as they would be turned and scaled too.
- Text is not sharper than usual while it is turned, so use small angles for what has to be read.

### The rhythm of the window

`motion_speed` and `motion_bounce` of the theme change all of it at once, with the widgets. With
`reduce_motion` springs are short and do not overshoot, and tracks are over at once.

`cargo run --release -p alovira --example motion` shows everything of this chapter. In the
[showcase](showcase.md#showcase) the queue of the music, the messages and the board move this way.
