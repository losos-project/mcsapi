//! The OpenGL that mcsapi draws with, as safe calls.
//!
//! [`Gl`] holds the functions of one Smithay renderer's context. It gives a
//! [`Current`] for that renderer, or for a frame it draws, and only a
//! [`Current`] can call GL. Each call checks first that the context is still
//! the thread's current one, and does nothing where it is not.
//!
//! [`Texture`], [`Program`], [`Framebuffer`], [`Mesh`] and [`Quad`] know the
//! context they were made in. Another context treats them as no object at all.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod context;
mod error;
mod framebuffer;
mod mesh;
mod open;
mod program;
mod quad;
mod smithay_texture;
mod software;
mod state;
mod texture;
mod timer;
mod vertices;

pub use context::{Current, Gl, renderer_name};
pub use error::Error;
pub use framebuffer::{Framebuffer, Target};
pub use mesh::{Mesh, Part};
pub use open::Llvmpipe;
#[cfg(feature = "gbm")]
pub use open::open;
pub use program::{Given, Program, Uniform};
pub use quad::Quad;
pub use smithay_texture::write_part;
pub use software::{NotSafeHere, in_software};
pub use state::Blend;
pub use texture::{Edge, Pixels, Texture};
pub use timer::Timer;
pub use vertices::{Attribute, Numbers};
