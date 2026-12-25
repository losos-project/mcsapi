//! Input protocols beyond the core seat.
//!
//! - `zwp_relative_pointer_manager_v1`: raw mouse motion for games and 3D
//!   viewports, also while the pointer is locked.
//! - `zwp_pointer_constraints_v1`: lock the pointer in place or confine it
//!   to a region of the surface under it. A constraint becomes active when
//!   the pointer is over its surface (and inside its region), and Smithay
//!   ends it when the surface loses the pointer.
//! - `wp_pointer_warp_v1`: move the pointer within the surface that has it.
//! - `zwp_keyboard_shortcuts_inhibit_manager_v1`: see `shortcuts`.
//! - `ext_idle_notifier_v1` and `zwp_idle_inhibit_manager_v1`: idle daemons
//!   learn when the user stops using the seat, and a visible surface (a
//!   playing video) can hold that off; the shell hears the latter through
//!   [`Shell::idle_inhibited`].
//! - `zwp_tablet_manager_v2`: pens and their tablets on the bare seat
//!   (libinput). Over a client's surface a pen speaks the tablet protocol;
//!   over the chrome it moves and clicks like the pointer, since the canvas knows no pens.

use smithay::{
    reexports::{
        calloop::LoopHandle,
        wayland_protocols::wp::pointer_warp::v1::server::wp_pointer_warp_v1::WpPointerWarpV1,
        wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point},
    wayland::{
        idle_inhibit::IdleInhibitManagerState, idle_notify::IdleNotifierState,
        pointer_constraints::PointerConstraintsState,
        relative_pointer::RelativePointerManagerState, tablet_manager::TabletManagerState,
    },
};

use super::{Host, shortcuts::Shortcuts};
use mcsapi_shell::Shell;

mod constraints;
mod idle;
mod tablet;
mod warp;

pub(super) use tablet::TabletInput;

/// The globals and the state they need.
pub(super) struct Inputs<S: Shell + 'static> {
    _relative_pointer: RelativePointerManagerState,
    _pointer_constraints: PointerConstraintsState,
    pub(super) shortcuts: Shortcuts,
    idle: IdleNotifierState<Host<S>>,
    _idle_inhibit: IdleInhibitManagerState,
    _tablets: TabletManagerState,
    /// Surfaces asking for the session to stay awake while visible.
    inhibitors: Vec<WlSurface>,
    /// What the shell was last told about them.
    idle_inhibited: bool,
    /// Whether a pen is over a client surface, so its tip and buttons speak
    /// the tablet protocol rather than move the pointer.
    pen_on_client: bool,
    /// Where the last absolute motion put the host's pointer (nested, the
    /// session window's own pointer). Deltas are taken from it rather than
    /// from the session's pointer, which stays put while a client has it
    /// locked.
    pub(super) absolute: Option<Point<f64, Logical>>,
}

impl<S: Shell + 'static> Inputs<S> {
    pub(super) fn new(dh: &DisplayHandle, handle: LoopHandle<'static, Host<S>>) -> Self {
        dh.create_global::<Host<S>, WpPointerWarpV1, ()>(1, ());
        Self {
            _relative_pointer: RelativePointerManagerState::new::<Host<S>>(dh),
            _pointer_constraints: PointerConstraintsState::new::<Host<S>>(dh),
            shortcuts: Shortcuts::new::<S>(dh),
            idle: IdleNotifierState::new(dh, handle),
            _idle_inhibit: IdleInhibitManagerState::new::<Host<S>>(dh),
            _tablets: TabletManagerState::new::<Host<S>>(dh),
            inhibitors: Vec::new(),
            idle_inhibited: false,
            pen_on_client: false,
            absolute: None,
        }
    }
}
