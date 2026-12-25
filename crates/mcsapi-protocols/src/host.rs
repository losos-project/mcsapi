//! What every protocol here needs of the compositor.

use smithay::{
    output::Output,
    reexports::wayland_server::{Client, DisplayHandle},
    utils::{Logical, Size},
};

/// The compositor's state, as the protocols see it.
pub trait ProtocolHost: 'static {
    /// The Wayland display.
    fn display(&self) -> &DisplayHandle;

    /// The one output.
    fn output(&self) -> &Output;

    /// Its size in logical pixels.
    fn screen(&self) -> Size<i32, Logical>;

    /// Whether `client` may see and change more than its own windows; a
    /// sandboxed one may not.
    fn trusted(client: &Client) -> bool;
}
