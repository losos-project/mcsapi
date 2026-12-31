//! The Wayland protocols [mcsapi-compositor](https://docs.rs/mcsapi-compositor)
//! speaks that Smithay does not, each generic over the compositor's state.
//!
//! As in Smithay, a protocol has a state the host keeps and a handler trait
//! the host implements: what the protocol needs to know, and what it asks
//! for. The host delegates the protocol's objects to the state type.
//!
//! - [`output_config`]: the display's mode, power and gamma, for its tools.
//! - [`foreign`] and [`workspaces`]: windows and workspaces, for taskbars
//!   and pagers.
//! - [`global_menu`]: apps' menus, for the shell to show.
//! - [`bus_menu`]: where on the session bus apps have menus.
//! - [`capture`]: pictures of the screen and of single windows.
//! - [`text_input`] and [`input_method`]: text fields, and what types into
//!   them.
//! - [`effects`] and [`tearing`]: hints on a surface.

#![deny(missing_docs)]

pub mod bus_menu;
pub mod capture;
pub mod effects;
pub mod foreign;
pub mod global_menu;
mod host;
pub mod input_method;
pub mod output_config;
pub mod tearing;
pub mod text_input;
pub mod workspaces;

pub use host::ProtocolHost;
