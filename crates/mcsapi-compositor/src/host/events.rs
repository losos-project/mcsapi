//! Routing the seat's input events to where each is handled.

use mcsapi_canvas::Vec2;
use mcsapi_nearest::Nearest;
use smithay::backend::input::{
    AbsolutePositionEvent, Axis, ButtonState, Event, GestureBeginEvent as _, GestureEndEvent as _,
    GesturePinchUpdateEvent as _, GestureSwipeUpdateEvent as _, InputBackend, InputEvent,
    KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent, TouchEvent,
};

use super::{BTN_LEFT, Host, input::TabletInput};
use mcsapi_shell::{GestureEvent, Shell};

impl<S: Shell + 'static> Host<S> {
    /// Routes one input event. Generic so a libinput backend, which also
    /// reports touchpad gestures, can share it; winit reports none.
    pub(super) fn input<B: InputBackend>(&mut self, event: InputEvent<B>) {
        // Input shows on screen through the chrome, whose pass the frame
        // compares, through the shell's placements, also compared, or
        // through the clients it reaches, which commit; moving the pointer
        // may change nothing but where the cursor is.
        self.redraw.moved = true;
        self.person_input();
        self.seat_activity();
        match event {
            InputEvent::Keyboard { event } => {
                let time = Event::time_msec(&event);
                self.key_event(event.key_code(), event.state(), time, Some(time));
            }
            // Nested, motion only comes as positions; the step between two
            // is the relative motion games and constraints work with.
            InputEvent::PointerMotionAbsolute { event } => {
                let size = self.backend.size();
                let to = event.position_transformed((size.w, size.h).into());
                let delta = to - self.inputs.absolute.replace(to).unwrap_or(self.pointer);
                self.pointer = self.relative_motion(to, delta, delta, Event::time(&event));
                self.pointer_motion(Event::time_msec(&event));
            }
            // A mouse or touchpad on the bare seat moves the pointer by
            // deltas; keep it on the output.
            InputEvent::PointerMotion { event } => {
                use smithay::backend::input::PointerMotionEvent as _;
                let size = self.backend.size();
                let delta = event.delta();
                let mut to = self.pointer + delta;
                to.x = to.x.clamp(0.0, f64::from(size.w - 1));
                to.y = to.y.clamp(0.0, f64::from(size.h - 1));
                self.pointer =
                    self.relative_motion(to, delta, event.delta_unaccel(), Event::time(&event));
                self.pointer_motion(Event::time_msec(&event));
            }
            InputEvent::PointerButton { event } => {
                self.pointer_button(event.button_code(), event.state(), Event::time_msec(&event));
            }
            // A touchscreen (a tablet's or a laptop's) drives the pointer
            // with its first finger: down presses the primary button where it
            // lands, motion drags, and up or cancel releases. The chrome and
            // the shell's own hit testing then work by touch as they do by
            // mouse. Further fingers are ignored until the first lifts.
            // Clients get pointer events, not wl_touch.
            InputEvent::TouchDown { event } if self.routing.touch.is_none() => {
                let size = self.backend.size();
                self.routing.touch = Some(event.slot());
                self.pointer = event.position_transformed((size.w, size.h).into());
                let time = Event::time_msec(&event);
                self.pointer_motion(time);
                self.pointer_button(BTN_LEFT, ButtonState::Pressed, time);
            }
            InputEvent::TouchMotion { event } if self.routing.touch == Some(event.slot()) => {
                let size = self.backend.size();
                self.pointer = event.position_transformed((size.w, size.h).into());
                self.pointer_motion(Event::time_msec(&event));
            }
            InputEvent::TouchUp { event } if self.routing.touch == Some(event.slot()) => {
                self.routing.touch = None;
                self.pointer_button(BTN_LEFT, ButtonState::Released, Event::time_msec(&event));
            }
            InputEvent::TouchCancel { event } if self.routing.touch == Some(event.slot()) => {
                self.routing.touch = None;
                self.pointer_button(BTN_LEFT, ButtonState::Released, Event::time_msec(&event));
            }
            InputEvent::PointerAxis { event } => {
                let amount = |axis| {
                    event
                        .amount(axis)
                        .or_else(|| event.amount_v120(axis).map(|v| v * 15.0 / 120.0))
                        .unwrap_or(0.0)
                };
                let (h, v) = (amount(Axis::Horizontal), amount(Axis::Vertical));
                self.axis(h, v, event.source(), Event::time_msec(&event));
            }
            other => self.gesture_or_tablet(other),
        }
    }

    /// Routes what only a touchpad or a drawing tablet does.
    fn gesture_or_tablet<B: InputBackend>(&mut self, event: InputEvent<B>) {
        match event {
            InputEvent::GestureSwipeBegin { event } => self.gesture(
                GestureEvent::SwipeBegin {
                    fingers: event.fingers(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GestureSwipeUpdate { event } => self.gesture(
                GestureEvent::SwipeUpdate {
                    delta: Vec2::new(event.delta_x().nearest(), event.delta_y().nearest()),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GestureSwipeEnd { event } => self.gesture(
                GestureEvent::SwipeEnd {
                    cancelled: event.cancelled(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GesturePinchBegin { event } => self.gesture(
                GestureEvent::PinchBegin {
                    fingers: event.fingers(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GesturePinchUpdate { event } => self.gesture(
                GestureEvent::PinchUpdate {
                    delta: Vec2::new(event.delta_x().nearest(), event.delta_y().nearest()),
                    scale: event.scale().nearest(),
                    rotation: Nearest::<f32>::nearest(event.rotation()).to_radians(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GesturePinchEnd { event } => self.gesture(
                GestureEvent::PinchEnd {
                    cancelled: event.cancelled(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GestureHoldBegin { event } => self.gesture(
                GestureEvent::HoldBegin {
                    fingers: event.fingers(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::GestureHoldEnd { event } => self.gesture(
                GestureEvent::HoldEnd {
                    cancelled: event.cancelled(),
                },
                Event::time_msec(&event),
            ),
            InputEvent::DeviceAdded { device } => {
                self.tablet_event::<B>(TabletInput::Added(device));
            }
            InputEvent::DeviceRemoved { device } => {
                self.tablet_event::<B>(TabletInput::Removed(device));
            }
            InputEvent::TabletToolAxis { event } => {
                self.tablet_event::<B>(TabletInput::Axis(event));
            }
            InputEvent::TabletToolProximity { event } => {
                self.tablet_event::<B>(TabletInput::Proximity(event));
            }
            InputEvent::TabletToolTip { event } => self.tablet_event::<B>(TabletInput::Tip(event)),
            InputEvent::TabletToolButton { event } => {
                self.tablet_event::<B>(TabletInput::Button(event));
            }
            _ => {}
        }
    }
}
