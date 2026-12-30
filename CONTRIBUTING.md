# Contributing

Bug reports, fixes, widgets and corrections of the text are all welcome. For anything larger than a
fix, please open an issue first, so that nobody works for nothing.

macOS and Linux need people the most: Alovira compiles and is tested there by machines, but nobody
has used it there yet.

## Start

You need Rust 1.92 or newer, and a graphics card with Vulkan, Metal or DirectX 12.

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
cargo run --release -p alovira --example table
```

The other examples are `form`, `dock`, `greenhouse`, `island`, `live_image`, `motion`, and
`embed` and `desktop`, which need `--all-features`.

## Where things are

| | |
|---|---|
| `crates/alovira-core` | Layout, input, text, motion and the list of things to draw. It knows nothing about windows or graphics cards |
| `crates/alovira-widgets` | The widgets. Most changes happen here |
| `crates/alovira-wgpu` | Draws the list on the graphics card |
| `crates/alovira-shell` | Opens the window, draws into the one of another program, or runs without one |
| `crates/alovira-icons` | More icons. The SVG files are in `svg`, and `convert.py` turns them into code |
| `crates/alovira` | What programs depend on, with the small examples |
| `examples/showcase` | Small apps that use everything |

## A new widget

1. Look at one that is similar. `rating` in `crates/alovira-widgets/src/status.rs` is small and has
   all parts.
2. Take the name from `ui.name`, the space from `ui.allocate_response`, and the colors from
   `ui.surface` and `ui.ctx.theme`. Then it fits light, dark and strong contrast.
3. Make it work with the keyboard (`ui.focusable`, `ui.focus_ring`) and for screen readers
   (`ui.describe`). `ui.ctx.set_inspecting(true)` shows what they get.
4. Ask for frames only while something moves. `ui.ctx.animate` does that by itself. A window at rest
   does not draw.
5. Test it in `crates/alovira-widgets/tests` with the pointer, the keys and odd values, and end with
   `rests()`.
6. Show it in the showcase, and add it to the [guide](docs/guide/widgets.md) and the changelog.

## Before a pull request

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo doc --workspace --no-deps --all-features --locked
python crates/alovira-icons/convert.py --check
cargo semver-checks --workspace --exclude alovira-wgpu --exclude showcase
```

The last one finds what would break programs. `cargo install cargo-semver-checks --locked` gets it.

These run for every pull request on Windows, Linux and macOS. Tests that draw need a graphics card
and are skipped without one. The examples of the README and the guide are compiled as well.

If something looks different, save pictures of every page and look at them, also at the small ones:

```sh
cargo run --release -p showcase -- --capture captures
```

This draws the same pages small and large, light and dark, and with longer labels, and finds what cannot be read
or hit there:

```sh
cargo run --release -p showcase -- --check
```

If you changed how windows open, close or draw, this checks a real one. It needs Python:

```sh
cargo build -p showcase
python .github/window.py target/debug/showcase
```

On Windows, this checks that links reach the browser. It opens a page in yours:

```sh
cargo test -p alovira-shell --all-features --locked -- --ignored an_address_reaches_the_browser
```

## Rules

- A bug that is fixed gets a test that fails without the fix.
- There is no `unsafe` code, and everything public has documentation.
- What `alovira` names without the feature `unstable` stays, see [Versions](docs/versions.md).
  `crates/alovira/tests/names.rs` lists it. A struct or enum that may grow is `#[non_exhaustive]`, and what
  comes from wgpu or winit goes behind `unstable`.
- A change that breaks programs shows the code before and after in `docs/upgrading.md`.
- New dependencies and changes that break programs are talked about first.
- One version of each library, the newest. [Libraries](docs/libraries.md) lists what still comes in two, and why.
- Sentences are short, in plain English. Comments tell why, not what.
- Changes that users notice go into `CHANGELOG.md` under `Unreleased`.

What you contribute is under the [Apache-2.0 license](LICENSE), like the rest.

## Releasing

1. Change `version` in `Cargo.toml`, also that of the crates under `workspace.dependencies`,
   and describe the release in `CHANGELOG.md`.
2. Push a tag with the same version, such as `v0.1.0`.

GitHub Actions then runs all checks and publishes the crates on crates.io with the secret
`CARGO_REGISTRY_TOKEN`. If that stops halfway, run the job again: it goes on with the crates
that are missing. A published version cannot be replaced, only withdrawn with `cargo yank`.
