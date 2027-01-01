//! An app's menus in the desktop's top bar.
//!
//! An app describes its [`Menu`]s and the desktop shows them while one of
//! the app's windows has the keyboard. They travel over a Wayland protocol of
//! mcsapi's own, `mcsapi_global_menu_v1` (`protocols/`), so an app in a
//! sandbox can use it as well: it reaches nothing but its own menus.
//!
//! - `Connection`, with the `client` feature, is the app's side. GPUI apps
//!   use `AppMenus` in `mcsapi-components-gpui`, which is built on it.
//! - `protocol::server`, with the `server` feature, is what
//!   `mcsapi-protocols` builds the compositor's side on. `protocol::gtk` is
//!   for apps that have their menus on the session bus.
//! - [`Draft`] puts menus together as they arrive.

#[cfg(feature = "client")]
#[deny(missing_docs)]
mod client;
#[deny(missing_docs)]
mod draft;
#[deny(missing_docs)]
mod menu;
#[cfg(any(feature = "client", feature = "server"))]
pub mod protocol;

#[cfg(feature = "client")]
pub use client::{Connection, Error};
pub use draft::{Draft, Mistake};
pub use menu::{Entry, Item, Mark, Menu};
