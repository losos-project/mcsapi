//! Where input goes until its buttons, keys and fingers are up again.

use std::collections::HashSet;

use smithay::{
    backend::input::TouchSlot,
    utils::{Logical, Point},
};

use super::{gestures::GestureRoute, held::Held, pointer::Route};

#[derive(Default)]
pub(super) struct Routing {
    pub(super) route: Option<Route>,
    pub(super) buttons: u32,
    /// A press that waits for what the shell makes of it.
    held: Option<Held>,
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

impl Routing {
    /// Keeps a press until the shell knows what it is.
    pub(super) const fn hold(&mut self, press: Held) {
        self.held = Some(press);
    }

    /// The press that waits.
    pub(super) const fn held(&self) -> Option<Held> {
        self.held
    }

    /// Ends the wait.
    pub(super) const fn let_go(&mut self) -> Option<Held> {
        self.held.take()
    }
}
