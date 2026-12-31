//! Compositor primitives for real-time desktop computer-use overlays:
//! click-through hit-test regions, a secondary visible agent cursor, clean
//! overlay-excluded frame capture requests, and a human-only kill-switch.

mod cursor;
mod hit_regions;
mod kill_switch;

pub use cursor::AgentCursorState;
pub use cursor::Arrow;
pub use hit_regions::HitRegions;
pub use kill_switch::{DOUBLE_ESC_WINDOW, KillSwitch, KillSwitchAction};

/// Why an active Enhanced Assistance session was stopped by the compositor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopReason {
    /// Two physical Escape presses within [`DOUBLE_ESC_WINDOW`].
    DoubleEsc,
    /// The user clicked the overlay's Stop button.
    StopButton,
    /// The user pressed the global Enhanced Assistance toggle hotkey.
    Hotkey,
    /// Stopped explicitly through a compositor command.
    Api,
}

/// A frame capture request queued for the next rendered frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CaptureRequest {
    /// Caller-chosen request identifier passed back to [`crate::Shell::captured`].
    pub id: u64,
    /// When `true`, read back the frame before compositing the Enhanced Assistance
    /// overlay and agent cursor so the capture shows only the underlying
    /// desktop and applications.
    pub exclude_overlay: bool,
}

impl CaptureRequest {
    /// Creates a new capture request.
    #[must_use]
    pub const fn new(id: u64, exclude_overlay: bool) -> Self {
        Self {
            id,
            exclude_overlay,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_request_preserves_exclude_overlay_flag() {
        let clean = CaptureRequest::new(7, true);
        let full = CaptureRequest::new(8, false);
        assert_eq!(clean.id, 7);
        assert!(clean.exclude_overlay);
        assert_eq!(full.id, 8);
        assert!(!full.exclude_overlay);
    }
}
