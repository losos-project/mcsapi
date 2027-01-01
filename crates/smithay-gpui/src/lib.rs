//! GPUI inside a Smithay compositor.
//!
//! GPUI draws only into windows it opens itself, as a client of a display
//! server, so a compositor cannot paint a GPUI view in its own frame. This
//! crate is the other half: a GPUI platform with no display server at all.
//! The compositor starts a `Runtime`, which runs a GPUI app on a thread of
//! its own. Every window the app opens is drawn offscreen, and the picture
//! comes back as a `Frame` of pixels for the compositor to texture and place
//! wherever its chrome, decorations or wallpaper go. Pointer and key events go
//! the other way, as `Request`s.
//!
//! ```ignore
//! let runtime = Runtime::spawn(Config::new(1920.0, 1080.0), |cx| {
//!     cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Bar)).ok();
//! })?;
//! // Every `Event::FrameWanted` asks for a `Request::Tick` at the next vblank;
//! // the `Event::Frame` that follows is the new picture.
//! ```
//!
//! Drawing runs through GPUI's own wgpu renderer, on a GPU where there is one.
//! A host that loads Mesa's software Vulkan first (`Runtime::load_driver`) has
//! the processor do the work, and the GPU stays free for other jobs.
//! Everything here needs the `gpui` feature; without it the crate is empty.
#![cfg(feature = "gpui")]
#![deny(missing_docs)]

mod display;
mod event;
mod link;
mod platform;
mod popup;
mod request;
mod runtime;
mod window;

pub use event::{Cursor, Event, Frame, WindowId};
pub use gpui;
pub use popup::Popup;
pub use request::{Button, Input, Modifier, Mods, Request};
pub use runtime::{Config, Handle, Runtime};
