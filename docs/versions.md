# Versions

[Upgrading](upgrading.md) shows what to change in a program
when it moves to a new version, with the code before and after.

- Until 1.0, a new number in the middle may break programs, such as 0.9 to 0.10. The last number never does.
- [The way to 1.0](1.0.md) lists what has to be true before that version.
- From 1.0 on, only a new first number may. What is about to go is marked as deprecated in an earlier
  version, and says what to use instead.
- This holds for everything that `alovira` shows. New fields and values are not a break, which is why some
  structs and enums are `#[non_exhaustive]`.
- It does not hold for the feature `unstable`, which has what belongs to wgpu and winit and the insides of
  Alovira, nor for `alovira-wgpu`. They may change in every version. The other crates have hidden parts for
  which the same is true.
- How something looks, moves or is worded may get better in every version.
- A newer Rust may be needed when one of the numbers in front changes, but not for the last one.

## Crates

| Crate | |
|---|---|
| `alovira` | Everything below, and what programs depend on |
| [`alovira-core`](../crates/alovira-core) | Layout, input, text, motion and the list of things to draw |
| [`alovira-widgets`](../crates/alovira-widgets) | The widgets |
| [`alovira-wgpu`](../crates/alovira-wgpu) | Draws the list on the graphics card |
| [`alovira-shell`](../crates/alovira-shell) | Opens the window, draws into the one of another program, or runs without one |
| [`alovira-icons`](../crates/alovira-icons) | More than 2,500 icons, with the feature `icons` |

`alovira-core` knows nothing about windows or graphics cards, so Alovira can be put into other
programs and frameworks. `cargo doc --open -p alovira` shows the documentation of every type.
