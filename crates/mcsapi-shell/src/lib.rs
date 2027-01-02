//! What a desktop shell implements to run under
//! [mcsapi-compositor](https://docs.rs/mcsapi-compositor): the [`Shell`]
//! trait, and the types its methods take and return.
//!
//! The compositor re-exports all of it, so a shell that depends on the
//! compositor needs nothing from here. A crate that only decides (where
//! windows go, what a key does) can depend on this one alone and builds
//! without a renderer.

#![deny(missing_docs)]

mod blur;
mod bus_menu;
mod client;
mod command;
mod display;
pub mod enhanced_assistance;
mod gesture;
#[cfg(feature = "gpui")]
mod gpui_pictures;
mod input;
mod output_timing;
mod placement;
pub mod press;
mod runtime;
pub mod shell;
mod window_pictures;
mod workspace;

pub use blur::Blur;
pub use bus_menu::{BusMenu, GtkMenu};
pub use client::{ClientRequest, Icon, IconImage, Sandbox, TextField, WindowHint};
pub use command::{Capture, Command};
pub use display::{Display, DisplayChoice, DisplayIdentity, DisplayLayout, DisplayMode};
pub use gesture::GestureEvent;
pub use mcsapi_global_menu as global_menu;
pub use smithay::input::keyboard::Keysym;

pub use enhanced_assistance::{
    AgentCursorState, CaptureRequest, DOUBLE_ESC_WINDOW, HitRegions, KillSwitch, KillSwitchAction,
    StopReason,
};
#[cfg(feature = "gpui")]
pub use gpui_pictures::{GpuiApp, GpuiPicture, GpuiPictures};
pub use input::{Input, MouseButton};
pub use output_timing::OutputTiming;
pub use placement::{Edges, Extent, Motion, Placement};
pub use press::{Hold, KeyInput, KeyRoute, Modifier, Modifiers, Press};
pub use runtime::{AfterExit, Edge, Reserved, Role, RuntimeClient};
pub use shell::Shell;
pub use window_pictures::WindowPictures;
pub use workspace::WorkspaceInfo;
