//! Touchpad gestures: who gets one, from its begin to its end.

use mcsapi_canvas::{Event as Happened, Vec2};
use smithay::{
    input::pointer,
    utils::{Point, SERIAL_COUNTER},
};

use super::Host;
use mcsapi_shell::{GestureEvent, Shell};

/// Who receives a touchpad gesture from its begin to its end.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum GestureRoute {
    Shell,
    Chrome,
    Client,
}

impl<S: Shell + 'static> Host<S> {
    /// Routes a touchpad gesture: the shell may take it at its begin;
    /// otherwise it goes to the chrome or the client under the pointer, and
    /// stays there until it ends.
    pub(super) fn gesture(&mut self, event: GestureEvent, time: u32) {
        if event.is_begin() {
            self.routing.gesture = Some(if self.lock.locked {
                GestureRoute::Client
            } else if self.shell.gesture(&event) {
                GestureRoute::Shell
            } else if self.chrome_wants_pointer() {
                GestureRoute::Chrome
            } else {
                GestureRoute::Client
            });
        }
        let Some(route) = self.routing.gesture else {
            return;
        };
        if event.is_end() {
            self.routing.gesture = None;
        }
        match route {
            GestureRoute::Shell => {
                if !event.is_begin() {
                    self.shell.gesture(&event);
                }
            }
            GestureRoute::Chrome => {
                if let GestureEvent::SwipeUpdate { delta }
                | GestureEvent::PinchUpdate { delta, .. } = event
                {
                    self.chrome_events.push(Happened::Scrolled(delta));
                }
            }
            GestureRoute::Client => self.client_gesture(event, time),
        }
    }

    /// Forwards a gesture to the focused Wayland client
    /// (`zwp_pointer_gestures_v1`).
    fn client_gesture(&mut self, event: GestureEvent, time: u32) {
        let Some(handle) = self.seat.get_pointer() else {
            return;
        };
        let serial = SERIAL_COUNTER.next_serial();
        let delta = |d: Vec2| Point::from((f64::from(d.x), f64::from(d.y)));
        match event {
            GestureEvent::SwipeBegin { fingers } => handle.gesture_swipe_begin(
                self,
                &pointer::GestureSwipeBeginEvent {
                    serial,
                    time,
                    fingers,
                },
            ),
            GestureEvent::SwipeUpdate { delta: d } => handle.gesture_swipe_update(
                self,
                &pointer::GestureSwipeUpdateEvent {
                    time,
                    delta: delta(d),
                },
            ),
            GestureEvent::SwipeEnd { cancelled } => handle.gesture_swipe_end(
                self,
                &pointer::GestureSwipeEndEvent {
                    serial,
                    time,
                    cancelled,
                },
            ),
            GestureEvent::PinchBegin { fingers } => handle.gesture_pinch_begin(
                self,
                &pointer::GesturePinchBeginEvent {
                    serial,
                    time,
                    fingers,
                },
            ),
            GestureEvent::PinchUpdate {
                delta: d,
                scale,
                rotation,
            } => handle.gesture_pinch_update(
                self,
                &pointer::GesturePinchUpdateEvent {
                    time,
                    delta: delta(d),
                    scale: f64::from(scale),
                    rotation: f64::from(rotation.to_degrees()),
                },
            ),
            GestureEvent::PinchEnd { cancelled } => handle.gesture_pinch_end(
                self,
                &pointer::GesturePinchEndEvent {
                    serial,
                    time,
                    cancelled,
                },
            ),
            GestureEvent::HoldBegin { fingers } => handle.gesture_hold_begin(
                self,
                &pointer::GestureHoldBeginEvent {
                    serial,
                    time,
                    fingers,
                },
            ),
            GestureEvent::HoldEnd { cancelled } => handle.gesture_hold_end(
                self,
                &pointer::GestureHoldEndEvent {
                    serial,
                    time,
                    cancelled,
                },
            ),
        }
    }
}
