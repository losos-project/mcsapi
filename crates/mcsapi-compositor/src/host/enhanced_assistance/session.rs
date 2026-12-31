//! What the compositor keeps for an Enhanced Assistance session.

use mcsapi_shell::enhanced_assistance::{AgentCursorState, HitRegions, KillSwitch};

use super::{Pill, Takeover};
#[cfg(feature = "gpui")]
use crate::host::gpui;

pub(in crate::host) struct Session {
    /// The topmost click-through overlay, a GPUI app, when started.
    #[cfg(feature = "gpui")]
    pub(in crate::host) overlay: Option<gpui::Layer>,
    /// Whether the overlay and the agent's cursor are shown.
    pub(in crate::host) active: bool,
    /// Interactive hit-test rectangles for the overlay.
    pub(in crate::host) hit_regions: HitRegions,
    /// What the person's pointer and keyboard do in the overlay.
    pub(in crate::host) pill: Pill,
    /// Whether the person or the agent has the pointer and the keyboard.
    pub(in crate::host) takeover: Takeover,
    /// Secondary visible cursor driven by synthetic input.
    pub(in crate::host) cursor: AgentCursorState,
    /// Physical-only double-Escape and toggle hotkey detector.
    pub(in crate::host) kill_switch: KillSwitch,
}
