//! Touchpad gestures, as libinput and `zwp_pointer_gestures_v1` report them,
//! and [`EguiBridge`], which hands them to chrome drawn with egui.

use egui::{Event, Modifiers, MouseWheelUnit, TouchPhase, Vec2};

/// A touchpad gesture event, shaped like libinput's and
/// `zwp_pointer_gestures_v1`'s.
///
/// Distances are logical points, rotations radians clockwise. Every gesture
/// is a begin, any number of updates, and an end.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum GestureEvent {
    /// Fingers started moving together (two-finger scrolling or a
    /// multi-finger swipe).
    SwipeBegin {
        /// Fingers on the touchpad.
        fingers: u32,
    },
    /// The fingers' center moved.
    SwipeUpdate {
        /// Movement since the last event.
        delta: Vec2,
    },
    /// The fingers lifted.
    SwipeEnd {
        /// The gesture was interrupted (for example by another finger) rather
        /// than finished.
        cancelled: bool,
    },
    /// Fingers started pinching or rotating.
    PinchBegin {
        /// Fingers on the touchpad.
        fingers: u32,
    },
    /// The pinch changed.
    PinchUpdate {
        /// Movement of the fingers' center since the last event.
        delta: Vec2,
        /// Finger spread relative to the begin event (1 = unchanged), not to
        /// the previous update, so rounding never accumulates.
        scale: f32,
        /// Rotation since the last event, radians clockwise.
        rotation: f32,
    },
    /// The fingers lifted.
    PinchEnd {
        /// The gesture was interrupted rather than finished.
        cancelled: bool,
    },
    /// Fingers came to rest on the touchpad.
    HoldBegin {
        /// Fingers on the touchpad.
        fingers: u32,
    },
    /// Resting fingers lifted or started moving.
    HoldEnd {
        /// The fingers started a swipe or pinch rather than lifting.
        cancelled: bool,
    },
}

impl GestureEvent {
    /// Whether this starts a gesture.
    pub fn is_begin(&self) -> bool {
        matches!(
            self,
            Self::SwipeBegin { .. } | Self::PinchBegin { .. } | Self::HoldBegin { .. }
        )
    }

    /// Whether this ends a gesture.
    pub fn is_end(&self) -> bool {
        matches!(
            self,
            Self::SwipeEnd { .. } | Self::PinchEnd { .. } | Self::HoldEnd { .. }
        )
    }
}

/// Translates raw gesture events into egui events for chrome drawn with egui.
///
/// Swipes and pinch movement become wheel events (in points, phase `Start`
/// at the begin and `End`/`Cancel` at the end), pinch spread becomes
/// [`Event::Zoom`] and rotation [`Event::Rotate`]. Resting fingers become an
/// empty, cancelled wheel gesture, which stops momentum. Finger counts do not
/// survive, so hosts should keep swipes of three or more fingers for
/// themselves.
#[derive(Clone, Debug, Default)]
pub struct EguiBridge {
    pinch_scale: f32,
}

impl EguiBridge {
    /// The egui events for one gesture event, in order.
    ///
    /// The bridge's state moves on when this is called, not when the events
    /// are read, so dropping them unread loses only those events.
    pub fn events(
        &mut self,
        event: GestureEvent,
        modifiers: Modifiers,
    ) -> impl Iterator<Item = Event> + use<> {
        let wheel = |delta: Vec2, phase| Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase,
            modifiers,
        };
        let end = |cancelled: bool| {
            wheel(
                Vec2::ZERO,
                if cancelled {
                    TouchPhase::Cancel
                } else {
                    TouchPhase::End
                },
            )
        };
        // At most a pan, a zoom and a rotation, so a fixed array holds them
        // without allocating.
        let events = match event {
            GestureEvent::SwipeBegin { .. }
            | GestureEvent::PinchBegin { .. }
            | GestureEvent::HoldBegin { .. } => {
                self.pinch_scale = 1.0;
                [Some(wheel(Vec2::ZERO, TouchPhase::Start)), None, None]
            }
            GestureEvent::SwipeUpdate { delta } => {
                [Some(wheel(delta, TouchPhase::Move)), None, None]
            }
            GestureEvent::PinchUpdate {
                delta,
                scale,
                rotation,
            } => {
                let pan = (delta != Vec2::ZERO).then(|| wheel(delta, TouchPhase::Move));
                let mut zoom = None;
                if scale > 0.0 && scale.is_finite() && self.pinch_scale > 0.0 {
                    let factor = scale / self.pinch_scale;
                    self.pinch_scale = scale;
                    if factor != 1.0 {
                        zoom = Some(Event::Zoom(factor));
                    }
                }
                let rotate = (rotation != 0.0).then_some(Event::Rotate(rotation));
                [pan, zoom, rotate]
            }
            GestureEvent::SwipeEnd { cancelled } | GestureEvent::PinchEnd { cancelled } => {
                [Some(end(cancelled)), None, None]
            }
            GestureEvent::HoldEnd { .. } => [Some(end(true)), None, None],
        };
        events.into_iter().flatten()
    }
}
