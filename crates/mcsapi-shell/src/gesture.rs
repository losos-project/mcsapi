//! Touchpad gestures, as libinput and `zwp_pointer_gestures_v1` report them.

use mcsapi_canvas::Vec2;

/// A touchpad gesture event, shaped like libinput's and
/// `zwp_pointer_gestures_v1`'s.
///
/// Distances are logical points, rotations radians clockwise. Every gesture
/// is a begin, any number of updates, and an end.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    #[must_use]
    pub fn is_begin(&self) -> bool {
        matches!(
            self,
            Self::SwipeBegin { .. } | Self::PinchBegin { .. } | Self::HoldBegin { .. }
        )
    }

    /// Whether this ends a gesture.
    #[must_use]
    pub fn is_end(&self) -> bool {
        matches!(
            self,
            Self::SwipeEnd { .. } | Self::PinchEnd { .. } | Self::HoldEnd { .. }
        )
    }
}
