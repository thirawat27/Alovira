# Libraries

Alovira wants one version of each library, the newest. This page lists those that still come in two versions,
which library holds the old one, and what would end that. It was checked on 2026-12-29 with `Cargo.lock`:

```sh
cargo tree --duplicates --workspace --all-features --target all --depth 0
cargo tree --workspace --all-features --target all --invert thiserror@1.0.69
```

## What is settled

- **zbus** is only there as version 6. `accesskit_unix` and `atspi` on crates.io still need version 5, so screen
  readers on Linux are reached through `nexaccess-unix`, which has an adapter of its own on version 6. The tray
  of Linux uses `ksni` 0.4 directly, because `tray-icon` 0.29 still brings `ksni` 0.3 and zbus 5 there.

## What is left

| Held by | Old versions that come with it | What would end that |
| --- | --- | --- |
| `winit` 0.30 | `thiserror` 1, `rustix` 0.38, `linux-raw-sys` 0.4, `smol_str` 0.2, `bitflags` 1, `redox_syscall` 0.4, `windows-sys` 0.52 and 0.59, `windows-link` 0.100, `jni-sys` 0.3, the family of `objc2` 0.5 | Version 0.31, which is only a beta. It moves windows and events to other names, so the shell needs work. |
| `accesskit_macos` 0.27, `accesskit_ios` 0.3 | the family of `objc2` 0.5 | `nexaccess-macos` is on `objc2` 0.6, but `accesskit_winit` always brings `accesskit_macos`. A fork of `accesskit_winit` could choose. Calling the adapter from here needs `unsafe`, which Alovira forbids. |
| `cosmic-text` 0.19 | `skrifa` 0.40, `read-fonts` 0.37, `font-types` 0.11 | A version with `skrifa` 0.50, which also needs a new `harfrust`. |
| `png` 0.18 | `miniz_oxide` 0.8 | A version with `miniz_oxide` 0.9. |
| `gpu-allocator` 0.28 (`wgpu`) | `hashbrown` 0.16 | A version with `hashbrown` 0.17. |
| `naga` and `wgpu-core` 31 | `rustc-hash` 1 | A version with `rustc-hash` 2. |
| `petgraph` 0.8 (`wl-clipboard-rs`) | `hashbrown` 0.15, `foldhash` 0.1 | A version with `hashbrown` 0.17, or a clipboard that does not guess types with `tree_magic_mini`. |
| `tray-icon` 0.29, `muda` 0.22 | `windows-sys` 0.61 | They allow at most 0.61, and others are at 0.101. |
| macros that are not ported yet | `syn` 2 | Each of them has to move to `syn` 3. It is only needed while building. |

None of these can be put right with `[patch]` or a line in `Cargo.toml`: the old and the new version have
different types or names, so the library that holds the old one has to change.

## Where a fork would help most

1. **`accesskit_winit`**, small. Let features choose the adapters for macOS and iOS as they already do for Linux.
   With `nexaccess-macos` the screen reader no longer needs `objc2` 0.5. `winit` still does.
2. **`winit`**, large. Moving to 0.31 once it is out is better than a fork, because it takes most of the table
   with it.
3. **`cosmic-text`**, medium. Only the versions of `skrifa` and `harfrust` and what they renamed.
4. **`png`**, **`gpu-allocator`** and **`petgraph`**, small: a version number, and tests.

## No longer looked after

- `ttf-parser` ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192)) has no known hole, but
  nobody maintains it. It comes from `winit`, which draws the title bar of Wayland windows with it.
