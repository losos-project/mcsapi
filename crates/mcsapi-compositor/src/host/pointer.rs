//! Moving and scrolling with the pointer, and who receives it.

use mcsapi::WindowId;
use mcsapi_canvas::{Event as Happened, Pos2, Vec2};
use mcsapi_nearest::Nearest as _;
use smithay::{
    backend::input::{Axis, AxisSource},
    input::pointer::{AxisFrame, MotionEvent},
    utils::SERIAL_COUNTER,
};

use super::Host;
use mcsapi_shell::Shell;

/// Who receives pointer input until all buttons are released.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Route {
    /// A runtime panel or overlay (a Wayland client).
    Layer,
    Chrome,
    Shell,
    Content(Option<WindowId>),
}

impl<S: Shell + 'static> Host<S> {
    pub(super) fn point(&self) -> (i32, i32) {
        (self.pointer.x.nearest(), self.pointer.y.nearest())
    }

    pub(super) fn canvas_pos(&self) -> Pos2 {
        Pos2::new(self.pointer.x.nearest(), self.pointer.y.nearest())
    }

    pub(super) fn chrome_wants_pointer(&self) -> bool {
        self.shell.chrome_wants_pointer(self.point())
            || self.chrome.wants_pointer(self.canvas_pos())
    }

    pub(super) fn pointer_motion(&mut self, time: u32) {
        if !self.routing.synthetic {
            self.routing.human_pointer = self.pointer;
        }
        let pos = self.canvas_pos();
        if self.enhanced_assistance_takes_motion(pos) || self.press_still_held() {
            return;
        }
        if self.routing.route == Some(Route::Layer)
            || (self.routing.route.is_none() && self.pointer_on_layer())
        {
            self.chrome_events.push(Happened::Left);
            let focus = self.surface_under();
            if let Some(pointer) = self.seat.get_pointer() {
                pointer.motion(
                    self,
                    focus,
                    &MotionEvent {
                        location: self.pointer,
                        serial: SERIAL_COUNTER.next_serial(),
                        time,
                    },
                );
                pointer.frame(self);
            }
            self.activate_constraint();
            return;
        }
        self.chrome_events.push(Happened::Moved(pos));
        let route = self
            .routing
            .route
            .unwrap_or(if self.chrome_wants_pointer() {
                Route::Chrome
            } else {
                Route::Content(None)
            });
        if route == Route::Shell {
            self.shell.pointer_motion(self.point());
        }
        let focus = match route {
            Route::Content(Some(id)) if !self.windows.contains_key(&id) => None,
            Route::Content(_) => self.surface_under(),
            _ => None,
        };
        if let Some(pointer) = self.seat.get_pointer() {
            pointer.motion(
                self,
                focus,
                &MotionEvent {
                    location: self.pointer,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
            pointer.frame(self);
        }
        self.activate_constraint();
    }

    /// Ends a press that was going to content. The rest of it goes to the
    /// chrome; the client gets a leave instead of motion and a release.
    pub(super) fn cancel_pointer_route(&mut self) {
        self.routing.route = Some(Route::Chrome);
        self.routing.cancelled_press = true;
        if let Some(pointer) = self.seat.get_pointer() {
            let serial = SERIAL_COUNTER.next_serial();
            let time = self.now_ms();
            pointer.unset_grab(self, serial, time);
            pointer.motion(
                self,
                None,
                &MotionEvent {
                    location: self.pointer,
                    serial,
                    time,
                },
            );
            pointer.frame(self);
        }
    }

    /// Scrolls whatever is under the pointer (or the chrome), from a wheel,
    /// a touchpad or injected input.
    pub(super) fn axis(&mut self, h: f64, v: f64, source: AxisSource, time: u32) {
        let fingers = matches!(source, AxisSource::Finger | AxisSource::Continuous);
        // libinput ends finger scrolling with an empty event.
        let stop = fingers && h == 0.0 && v == 0.0;
        self.enhanced_assistance_scrolled();
        if self.chrome_scrolls() {
            self.chrome_events.push(Happened::Scrolled(Vec2::new(
                (-h).nearest(),
                (-v).nearest(),
            )));
            return;
        }
        let mut frame = AxisFrame::new(time).source(source);
        for (axis, units) in [(Axis::Horizontal, h), (Axis::Vertical, v)] {
            if units != 0.0 {
                frame = frame.value(axis, units);
            }
            // A wheel also turns in steps of 120, the part GPUI goes by.
            if units != 0.0 && source == AxisSource::Wheel {
                frame = frame.v120(axis, (units * 120.0 / 15.0).round().nearest());
            }
        }
        if stop {
            frame = frame.stop(Axis::Horizontal).stop(Axis::Vertical);
        }
        if let Some(pointer) = self.seat.get_pointer() {
            pointer.axis(self, frame);
            pointer.frame(self);
        }
    }

    /// Whether scrolling now moves the chrome and not a client.
    pub(super) fn chrome_scrolls(&mut self) -> bool {
        !self.pointer_on_layer_at_press() && self.chrome_wants_pointer()
    }
}
