//! Draws Alovira interfaces with [`wgpu`].
//!
//! The [`Renderer`] works with any device and draws into any texture, so it can be used in an
//! existing wgpu program. [`Gpu`] sets up a device for programs that do not have one.

mod atlas;
mod encode;
mod gpu;
mod images;
mod plan;
mod readback;
mod renderer;

pub use gpu::{Card, Gpu, GpuError, Power, read_pixels};
pub use renderer::{Quality, Renderer, Stats};
pub use wgpu;

/// The examples of the README, compiled by the tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
