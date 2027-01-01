//! Pictures in the shared memory of Wayland clients.
//!
//! A client keeps write access to the memory of its `wl_shm` buffers, and may
//! use it while the compositor does. [`read`] and [`write()`] copy pictures with
//! atomic reads and writes, so a client that does so spoils its own picture
//! and nothing else. Smithay catches the signal for a file that was cut short.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod layout;
mod memory;
mod read;
mod write;

pub use layout::{Error, Layout};
pub use read::{Image, read};
pub use write::{Part, write};
