//! Where input goes until its buttons, keys and fingers are up again.

use std::collections::HashSet;

use smithay::{
    backend::input::TouchSlot,
    utils::{Logical, Point},
};

use super::{gestures::GestureRoute, pointer::Route};

#[derive(Default)]
pub(super) struct Routing {
    pub(super) route: Option<Route>,
    pub(super) buttons: u32,
    /// A content press was cut off by `Host::cancel_pointer_route`; its
    /// releases still go to Smithay so its pressed-button state clears.
    pub(super) cancelled_press: bool,
    pub(super) gesture: Option<GestureRoute>,
    /// The touch point driving the pointer, from its down to its up.
    pub(super) touch: Option<TouchSlot>,
    /// Keys whose press the shell consumed; their release is consumed too.
    pub(super) consumed_keys: HashSet<u32>,
    /// Keys down that switched the keyboard's layout; no client gets those.
    pub(super) layout_keys: HashSet<u32>,
    /// Whether the latest input was injected; see `Shell::input_source`.
    pub(super) synthetic: bool,
    /// Last physical pointer position from the seat, kept independent of
    /// synthetic agent pointer moves.
    pub(super) human_pointer: Point<f64, Logical>,
}
