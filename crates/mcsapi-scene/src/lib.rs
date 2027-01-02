//! What [mcsapi-compositor](https://docs.rs/mcsapi-compositor) draws a frame
//! with.
//!
//! - [`paint`] draws a [`pass`] of a canvas, from the textures it keeps, and
//!   [`blurrer`] blurs what is under translucent chrome.
//! - [`surfaces`] draws what clients show, and [`cursor`] the pointer.
//! - [`damage`] tells what changed since the last frame.
//! - [`rasterizer`] and [`Renderer`] tell the processor from the GPU.
//! - [`shares`] gives layers to the one or the other, and [`helper`] draws
//!   the processor's.

#![deny(missing_docs)]

pub mod blurrer;
pub mod cursor;
pub mod damage;
pub mod held;
pub mod helper;
pub mod paint;
pub mod pass;
pub mod pictures;
pub mod rasterizer;
pub mod readback;
pub mod refresh;
mod renderer;
pub mod shares;
pub mod surfaces;

pub use renderer::Renderer;
