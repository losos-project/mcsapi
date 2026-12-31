//! The keys that stop Enhanced Assistance, which only a person can press.

use std::time::{Duration, Instant};

use smithay::input::keyboard::Keysym;

use super::StopReason;
use crate::Modifiers;

#[cfg(test)]
mod tests;

/// Maximum interval between two physical Escape presses to trigger the
/// double-Escape kill-switch.
pub const DOUBLE_ESC_WINDOW: Duration = Duration::from_secs(1);

/// What the compositor-enforced kill-switch decided for a key event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KillSwitchAction {
    /// Key was not a kill-switch or toggle trigger.
    None,
    /// Physical toggle hotkey pressed while inactive.
    Start,
    /// Physical kill-switch or toggle hotkey pressed while active.
    Stop(StopReason),
}

/// Compositor-enforced human-only kill-switch and toggle detector.
///
/// Only physical seat keyboard events are evaluated; synthetic events injected
/// by automation or accessibility clients are always ignored.
#[derive(Clone, Debug, Default)]
pub struct KillSwitch {
    last_esc: Option<Instant>,
    toggle_hotkey: Option<(Keysym, Modifiers)>,
}

impl KillSwitch {
    /// Creates a kill-switch with an optional global toggle hotkey.
    #[must_use]
    pub const fn new(toggle_hotkey: Option<(Keysym, Modifiers)>) -> Self {
        Self {
            last_esc: None,
            toggle_hotkey,
        }
    }

    /// Updates the global toggle hotkey.
    pub fn set_hotkey(&mut self, hotkey: Option<(Keysym, Modifiers)>) {
        self.toggle_hotkey = hotkey;
    }

    /// Resets any pending double-Escape timing state.
    pub fn reset(&mut self) {
        self.last_esc = None;
    }

    /// Evaluates one keyboard event at `now`.
    ///
    /// Synthetic events always return [`KillSwitchAction::None`].
    pub fn on_key(
        &mut self,
        sym: Keysym,
        mods: Modifiers,
        pressed: bool,
        synthetic: bool,
        active: bool,
        now: Instant,
    ) -> KillSwitchAction {
        if synthetic || !pressed {
            return KillSwitchAction::None;
        }

        if let Some((hotkey_sym, hotkey_mods)) = self.toggle_hotkey
            && sym == hotkey_sym
            && mods == hotkey_mods
        {
            self.last_esc = None;
            return if active {
                KillSwitchAction::Stop(StopReason::Hotkey)
            } else {
                KillSwitchAction::Start
            };
        }

        if active && sym == Keysym::Escape && mods == Modifiers::default() {
            if let Some(prev) = self.last_esc
                && now.saturating_duration_since(prev) <= DOUBLE_ESC_WINDOW
            {
                self.last_esc = None;
                return KillSwitchAction::Stop(StopReason::DoubleEsc);
            }
            self.last_esc = Some(now);
            return KillSwitchAction::None;
        }

        self.last_esc = None;
        KillSwitchAction::None
    }
}
