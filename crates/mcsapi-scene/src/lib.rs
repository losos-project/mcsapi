//! What [mcsapi-compositor](https://docs.rs/mcsapi-compositor) draws a frame
//! with.
//!
//! - [`paint`] draws a [`pass`] of a canvas, from the [`textures`] it keeps,
//!   and [`blurrer`] blurs what is under translucent chrome.
//! - [`surfaces`] draws what clients show, and [`cursor`] the pointer.
//! - [`damage`] tells what changed since the last frame.
//! - [`rasterizer`] and [`Renderer`] tell the processor from the GPU.

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod blurrer;
pub mod cursor;
pub mod damage;
pub mod held;
pub mod paint;
pub mod pass;
pub mod pictures;
pub mod rasterizer;
pub mod readback;
pub mod refresh;
mod renderer;
mod shader;
pub mod surfaces;
pub mod textures;

pub use renderer::Renderer;
