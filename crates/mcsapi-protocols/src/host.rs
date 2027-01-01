//! What every protocol here needs of the compositor.

use smithay::{
    output::Output,
    reexports::wayland_server::{Client, DisplayHandle},
    utils::{Logical, Point, Rectangle},
};

/// The compositor's state, as the protocols see it.
pub trait ProtocolHost: 'static {
    /// The Wayland display.
    fn display(&self) -> &DisplayHandle;

    /// The main display's output.
    fn output(&self) -> &Output;

    /// What of the screen the display of `output` shows; `None` once it is
    /// gone.
    fn area_of(&self, output: &Output) -> Option<Rectangle<i32, Logical>>;

    /// What the display closest to `point` shows.
    fn area_at(&self, point: Point<i32, Logical>) -> Rectangle<i32, Logical>;

    /// Whether `client` may see and change more than its own windows; a
    /// sandboxed one may not.
    fn trusted(client: &Client) -> bool;
}
