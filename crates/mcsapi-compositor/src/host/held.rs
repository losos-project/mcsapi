//! Presses the shell holds back until it knows whether they are a swipe.

use smithay::{
    backend::input::ButtonState,
    utils::{Logical, Point},
};

use super::{BTN_LEFT, Host, pointer::Route};
use mcsapi_shell::{Hold, Shell};

/// Where and when a press that nobody got yet began.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    at: Point<f64, Logical>,
    time: u32,
}

impl<S: Shell + 'static> Host<S> {
    /// Whether the shell holds back the press that starts now.
    pub(super) fn holds_press(&mut self, time: u32) -> bool {
        if self.routing.buttons > 0 || self.pointer_on_layer() {
            return false;
        }
        let at = self.point();
        match self.shell.hold_press(at, at) {
            Hold::Give => false,
            Hold::Wait => {
                let at = self.pointer;
                self.routing.hold(Held { at, time });
                true
            }
            Hold::Take => {
                self.take_press();
                true
            }
        }
    }

    /// Asks the shell about a held press that moved. `true` while it waits;
    /// otherwise the motion goes on to whoever got the press.
    pub(super) fn press_still_held(&mut self) -> bool {
        let Some(held) = self.routing.held() else {
            return false;
        };
        let from = held.at.to_i32_round();
        match self.shell.hold_press((from.x, from.y), self.point()) {
            Hold::Wait => return true,
            Hold::Give => self.give_held_press(),
            Hold::Take => self.take_press(),
        }
        false
    }

    /// Gives a held press to whoever it was on, as if it had just begun.
    pub(super) fn give_held_press(&mut self) {
        if let Some(Held { at, time }) = self.routing.let_go() {
            let now = std::mem::replace(&mut self.pointer, at);
            self.route_button(BTN_LEFT, ButtonState::Pressed, time);
            self.pointer = now;
        }
    }

    /// Gives the press to the shell until every button is up.
    fn take_press(&mut self) {
        self.routing.let_go();
        self.routing.buttons += 1;
        self.routing.route = Some(Route::Shell);
    }
}
