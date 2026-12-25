//! A Smithay Wayland compositor host for mcsapi desktops.
//!
//! The host owns the display, the Wayland socket, rendering and input. A
//! desktop shell plugs in through [`Shell`]: it decides where windows go
//! ([`Shell::placements`]), what keys and title-bar clicks do, and paints
//! its own wallpaper, decorations and chrome on a [`canvas`]. Windows come from two
//! places:
//!
//! - **Wayland clients** (foot, GTK, Qt, ...) connecting to the socket. They
//!   are asked to use server-side decorations.
//! - **Runtime clients** ([`RuntimeClient`]): programs the compositor starts
//!   itself on a private connection, usually GPUI apps. Because the
//!   compositor made the connection, it trusts the [`Role`] it gave them, so
//!   a GPUI window can be a panel or a full-screen overlay without a
//!   layer-shell protocol (which GPUI does not speak).
//!
//! Each frame paints the wallpaper, then for every window from bottom to top
//! its decoration and its content, then blurs the areas under translucent
//! panels ([`Shell::blur_regions`]), then the chrome. Frames come every
//! [`Shell::frame_interval`], by default once per refresh of the monitor the
//! session window is on. The session runs nested in a window of the current
//! X11 or Wayland session (Smithay's winit backend), or, with the `kms`
//! feature, on the bare seat: DRM/KMS output, libinput input and seat access
//! through libseat. The bare seat is picked when there is no session to nest
//! in, or with `MCSAPI_BACKEND=kms`; `MCSAPI_BACKEND=winit` forces nesting.
//! On the bare seat, clients that draw on the GPU hand over their buffers as
//! dma-bufs (`zwp_linux_dmabuf_v1`), with explicit fences
//! (`wp_linux_drm_syncobj_v1`) where the kernel and driver support them;
//! nested, every client draws into shared memory.
//!
//! ```no_run
//! use mcsapi::{Desktop, WindowId, WorkspaceId};
//! use mcsapi_compositor::{Compositor, Placement, Shell};
//!
//! struct Tiling {
//!     desktop: Desktop,
//!     next: u64,
//!     size: (i32, i32),
//! }
//!
//! impl Shell for Tiling {
//!     fn map_window(&mut self, _app_id: &str, _title: &str) -> WindowId {
//!         self.next += 1;
//!         let id = WindowId::new(self.next).unwrap();
//!         self.desktop.insert(id).unwrap();
//!         id
//!     }
//!     fn unmap_window(&mut self, window: WindowId) {
//!         let _ = self.desktop.remove(window);
//!     }
//!     fn set_output(&mut self, size: (i32, i32)) {
//!         self.size = size;
//!     }
//!     fn focused(&self) -> Option<WindowId> {
//!         self.desktop.active().focused()
//!     }
//!     fn placements(&self) -> Vec<Placement> {
//!         let bounds = mcsapi::Geometry::new((0, 0).into(), self.size.into());
//!         let focused = self.focused();
//!         self.desktop
//!             .active()
//!             .arrange(bounds)
//!             .into_iter()
//!             .flatten()
//!             .map(|p| Placement::undecorated(p.window, p.geometry, focused == Some(p.window)))
//!             .collect()
//!     }
//! }
//!
//! let desktop = Desktop::new((1..=4).filter_map(WorkspaceId::new))?;
//! Compositor::new(Tiling { desktop, next: 0, size: (1280, 800) })
//!     .launch("foot")
//!     .run()?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod a11y;
#[cfg(feature = "atspi")]
mod atspi;
mod blur;
mod client;
mod command;
mod compositor;
mod frames;
mod gesture;
#[cfg(feature = "gpui")]
mod gpui_pictures;
mod host;
mod hot;
mod input;
#[cfg(feature = "kms")]
mod kms;
mod output_timing;
mod placement;
mod press;
mod rasterizer;
mod remote;
mod renderer;
mod runtime;
mod shader;
mod shell;
mod skydive;
mod text_input;
mod window_pictures;
mod workspace;

pub use accesskit;
pub use blur::Blur;
pub use client::{ClientRequest, Icon, IconImage, Sandbox, TextField, WindowHint};
pub use command::{Capture, Command};
pub use compositor::Compositor;
pub use gesture::GestureEvent;
pub use mcsapi_canvas as canvas;
pub use smithay::input::keyboard::Keysym;

#[cfg(feature = "gpui")]
pub use gpui_pictures::{GpuiApp, GpuiPicture, GpuiPictures};
pub use hot::Hot;
pub use input::{Input, MouseButton};
pub use output_timing::OutputTiming;
pub use placement::{Edges, Motion, Placement};
pub use press::{KeyInput, KeyRoute, Modifiers, Press};
pub use remote::{Job, Remote};
pub use renderer::Renderer;
pub use runtime::{AfterExit, Edge, Reserved, Role, RuntimeClient};
pub use shell::Shell;
pub use skydive::{
    AgentCursorState, CaptureRequest, DOUBLE_ESC_WINDOW, HitRegions, KillSwitch, KillSwitchAction,
    StopReason,
};
#[cfg(feature = "gpui")]
pub use smithay_gpui;
pub use window_pictures::WindowPictures;
pub use workspace::WorkspaceInfo;
