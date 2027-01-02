# Libraries

Alovira wants one version of each library, the newest. This page lists those that still come in two or more,
what holds the old one, and what would end that. It was checked against `Cargo.lock` on 2026-12-30.

To check again, list what comes twice, and then ask who wants one of them:

```sh
cargo tree --duplicates --workspace --all-features --target all --depth 0
cargo tree --workspace --all-features --target all --depth 1 --invert thiserror@1.0.69
```

A program for one system builds fewer of them than the lists below. Most are only there for Linux, macOS or
Android.

## What is settled

**zbus** is only there as version 6. Two libraries still asked for version 5 on Linux:

| Before | Now | Why |
| --- | --- | --- |
| `accesskit_unix`, through `accesskit_winit` | `nexaccess-unix`, through `nexaccess-winit` | It reaches screen readers through zbus 6. `nexaccess-winit` is a fork of `accesskit_winit` with the same methods. On macOS it brings `nexaccess-macos`, which is on `objc2` 0.6, and since 0.1.2 on Windows `nexaccess-windows`. |
| `ksni` 0.3, through `tray-icon` | `ksni` 0.4 directly | `tray-icon` 0.29 has not moved yet. It is still used on Windows and macOS. |

## What came with 0.15

| Library | For what | When it is built |
| --- | --- | --- |
| `accesskit_android` | Lets the screen readers of Android into a program | With the feature `android-screen-reader` |
| `drag` | Hands files to the system that the user pulls out of a window. It brings `windows` 0.52 and `windows-core` 0.58 as further versions. The lock file also names what it needs for GTK, which is never built. | With the feature `drag-files`, on Windows and macOS |
| `image`, through `arboard` | Packs and unpacks the pictures on the clipboard | With the feature `clipboard-images` |

## What came with 0.14

| Library | For what | When it is built |
| --- | --- | --- |
| `objc2`, `objc2-foundation`, `objc2-ui-kit` | The clipboard, the keyboard, the colors and the browser of iOS. `wgpu` brings the first two anyway. | Only for iOS |

## What came with 0.13

| Library | For what | When it is built |
| --- | --- | --- |
| `image-webp` | Unpacks the pictures of WebP files | With the feature `webp` |
| `web-time`, `web-sys`, `wasm-bindgen`, `wasm-bindgen-futures` | The clock, the clipboard and the page of a browser. `winit` and `wgpu` bring them anyway. | Only for browsers |

## What came with 0.12

| Library | For what | When it is built |
| --- | --- | --- |
| `icu_segmenter` | Finds words in Thai, Lao, Khmer and Burmese | Always |
| `toml` | Themes in files | With the feature `theme-files` |
| `hayro` | Reads and draws PDF files, without a program or library of the system | With the feature `pdf` |
| `miniz_oxide` | Packs the pictures of printed pages, and those that an assistant takes | With the features `print` and `mcp` |
| `ureq` | Gets the map | Only in the showcase |

## What is left

| Held by | Old versions | What would end that |
| --- | --- | --- |
| `winit` 0.30, with `calloop`, `smithay-client-toolkit` and `ndk` | `thiserror` 1, `rustix` 0.38, `linux-raw-sys` 0.4, `smol_str` 0.2, `bitflags` 1, `redox_syscall` 0.4, `windows-sys` 0.52 and 0.59, `jni-sys` 0.3, `objc2` 0.5 and what belongs to it | `winit` 0.31, which is only a beta. It changes windows and events, so `alovira-shell` needs work. |
| `accesskit_ios` 0.3 | `objc2` 0.5 and what belongs to it | A version on `objc2` 0.6, or a fork, see below. |
| `cosmic-text` 0.19, with `harfrust` 0.5 | `skrifa` 0.40, `read-fonts` 0.37, `font-types` 0.11 | A version on `skrifa` 0.50, which `swash` already has. |
| `png` 0.18 | `miniz_oxide` 0.8 | A version on `miniz_oxide` 0.9, which `flate2` already has. |
| `gpu-allocator` 0.28, through `wgpu` | `hashbrown` 0.16 | A version on `hashbrown` 0.17. |
| `naga` and `wgpu-core` 31 | `rustc-hash` 1 | A version on `rustc-hash` 2. |
| `petgraph` 0.8, through `wl-clipboard-rs` | `hashbrown` 0.15, `foldhash` 0.1 | A version on `hashbrown` 0.17. |
| `tray-icon`, `muda`, `rfd`, `arboard` and others | `windows-sys` 0.61 | They have to move to 0.101, which `rustix` and `zbus` already have. |
| the `windows` libraries, `jni` | `windows-link` 0.2 and 0.100 | They have to move to 0.101. |
| `parking_lot_core` 0.9 | `redox_syscall` 0.5 | A newer version. It is only built for Redox. |
| macros such as `zerocopy-derive` and `windows-implement` | `syn` 2 | Each has to move to `syn` 3. It is only needed while building. |

A line in `Cargo.toml` puts none of these right. The two versions do not fit in each other's place, so the
library that holds the old one has to change.

## Where a fork would help

1. **`png`**, **`gpu-allocator`** and **`petgraph`**, probably small. Try the new number first, and run their
   tests.
2. **`cosmic-text`**, larger. `harfrust` has to move together with `skrifa`.
3. **`winit`**: better wait for 0.31 than fork. It ends most of the table.

## No longer looked after

`ttf-parser` has no known hole, but nobody maintains it any more, see
[RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192). It comes with `winit`, which draws the
title bars of Wayland with it.
