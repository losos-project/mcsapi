//! Pointer buttons: who a press goes to, and what it focuses.

use mcsapi_canvas::{Button, Event as Happened};
use smithay::{backend::input::ButtonState, input::pointer::ButtonEvent, utils::SERIAL_COUNTER};

use super::{BTN_LEFT, BTN_MIDDLE, BTN_RIGHT, Host, pointer::Route};
use mcsapi_shell::{Press, Shell};

impl<S: Shell + 'static> Host<S> {
    pub(super) fn pointer_button(&mut self, button: u32, state: ButtonState, time: u32) {
        let pressed = state == ButtonState::Pressed;
        if self.enhanced_assistance_takes_button(button, pressed) {
            return;
        }
        self.give_held_press();
        if button == BTN_LEFT && pressed && self.holds_press(time) {
            return;
        }
        self.route_button(button, state, time);
    }

    /// Hands a button to whoever has the press it belongs to.
    pub(super) fn route_button(&mut self, button: u32, state: ButtonState, time: u32) {
        let pressed = state == ButtonState::Pressed;
        if pressed {
            self.routing.buttons += 1;
        } else {
            self.routing.buttons = self.routing.buttons.saturating_sub(1);
        }
        let canvas_button = match button {
            BTN_LEFT => Some(Button::Left),
            BTN_RIGHT => Some(Button::Right),
            BTN_MIDDLE => Some(Button::Middle),
            _ => None,
        };
        if pressed && self.routing.route.is_none() {
            self.begin_press(button, time);
        }
        let pointer_event = canvas_button.map(|button| Happened::Button {
            at: self.canvas_pos(),
            button,
            pressed,
            time_ms: time,
        });
        match self.routing.route.unwrap_or(Route::Content(None)) {
            Route::Layer => {
                self.send_button(button, state, time);
            }
            Route::Chrome => {
                self.chrome_events.extend(pointer_event);
                // The cancelled press's client lost focus, so this reaches
                // no surface; it only keeps Smithay's pressed buttons in
                // step, or its next click grab would never end.
                if self.routing.cancelled_press && !pressed {
                    self.send_button(button, state, time);
                }
            }
            Route::Shell => {
                if !pressed && self.routing.buttons == 0 {
                    self.shell.pointer_up();
                }
            }
            Route::Content(target) => {
                let under = if self.routing.route.is_some() {
                    target
                } else {
                    self.content_under()
                };
                if pressed {
                    self.ping(under);
                }
                self.send_button(button, state, time);
            }
        }
        if self.routing.buttons == 0 {
            self.routing.route = None;
            self.routing.cancelled_press = false;
            if !pressed {
                self.pointer_motion(time);
            }
        }
    }

    /// Decides who gets the press that starts now, and all that follows until
    /// every button is up.
    fn begin_press(&mut self, button: u32, time: u32) {
        // A click on a panel or layer surface that takes the keyboard
        // gives it the keyboard; a click anywhere else takes it back.
        let on_layer = self.pointer_on_layer();
        self.panels.focus = on_layer.then(|| self.layer_click_focus()).flatten();
        if on_layer {
            self.routing.route = Some(Route::Layer);
            self.sync();
            return;
        }
        self.routing.route = Some(if self.chrome_wants_pointer() {
            Route::Chrome
        } else if button == BTN_LEFT {
            match self.shell.pointer_down(self.point(), u64::from(time)) {
                Press::Handled => Route::Shell,
                Press::Client => Route::Content(self.content_under()),
            }
        } else {
            if let Some(window) = self.content_under() {
                self.shell.focus(window);
            }
            Route::Content(self.content_under())
        });
    }

    /// Hands a button to the client that has the pointer, if one has.
    fn send_button(&mut self, button: u32, state: ButtonState, time: u32) {
        if let Some(pointer) = self.seat.get_pointer() {
            pointer.button(
                self,
                &ButtonEvent {
                    button,
                    state,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
            pointer.frame(self);
        }
    }
}
