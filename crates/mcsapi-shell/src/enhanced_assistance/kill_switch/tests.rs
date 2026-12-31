use super::*;
use crate::Modifier;

/// A kill-switch without a hotkey, and the moment its test began.
struct Escapes {
    switch: KillSwitch,
    start: Instant,
}

impl Escapes {
    fn new() -> Self {
        Self {
            switch: KillSwitch::new(None),
            start: Instant::now(),
        }
    }

    /// A person presses `sym` some milliseconds in, while Enhanced Assistance is active.
    fn press(&mut self, sym: Keysym, millis: u64) -> KillSwitchAction {
        let now = self.start + Duration::from_millis(millis);
        self.switch
            .on_key(sym, Modifiers::default(), true, false, true, now)
    }

    /// Escape some milliseconds in, as no person presses it while Enhanced Assistance is
    /// active: released, injected, or with Enhanced Assistance not active.
    fn escape(&mut self, [pressed, synthetic, active]: [bool; 3], millis: u64) -> KillSwitchAction {
        let now = self.start + Duration::from_millis(millis);
        let none = Modifiers::default();
        self.switch
            .on_key(Keysym::Escape, none, pressed, synthetic, active, now)
    }
}

#[test]
fn double_esc_triggers_only_for_physical_presses_within_window() {
    let mut keys = Escapes::new();
    // Synthetic Escape presses never trigger the kill-switch.
    let synthetic = [true, true, true];
    assert_eq!(keys.escape(synthetic, 0), KillSwitchAction::None);
    assert_eq!(keys.escape(synthetic, 50), KillSwitchAction::None);

    // First physical Escape arms the detector; release is ignored.
    assert_eq!(keys.press(Keysym::Escape, 0), KillSwitchAction::None);
    let released = [false, false, true];
    assert_eq!(keys.escape(released, 20), KillSwitchAction::None);
    // Second physical Escape within a second triggers DoubleEsc stop.
    assert_eq!(
        keys.press(Keysym::Escape, 900),
        KillSwitchAction::Stop(StopReason::DoubleEsc)
    );

    // After stopping, a slow pair (over a second apart) does not trigger.
    assert_eq!(keys.press(Keysym::Escape, 2000), KillSwitchAction::None);
    assert_eq!(keys.press(Keysym::Escape, 3100), KillSwitchAction::None);
}

#[test]
fn another_key_cancels_the_pending_escape() {
    let mut keys = Escapes::new();
    assert_eq!(keys.press(Keysym::Escape, 0), KillSwitchAction::None);
    assert_eq!(keys.press(Keysym::a, 50), KillSwitchAction::None);
    assert_eq!(keys.press(Keysym::Escape, 100), KillSwitchAction::None);
}

#[test]
fn inactive_sessions_ignore_double_esc() {
    let mut keys = Escapes::new();
    let inactive = [true, false, false];
    assert_eq!(keys.escape(inactive, 0), KillSwitchAction::None);
    assert_eq!(keys.escape(inactive, 100), KillSwitchAction::None);
}

#[test]
fn toggle_hotkey_starts_and_stops_for_physical_input_only() {
    let hotkey_mods = Modifiers::default()
        .with(Modifier::Logo)
        .with(Modifier::Shift);
    let mut ks = KillSwitch::new(Some((Keysym::space, hotkey_mods)));
    let now = Instant::now();

    // Synthetic hotkey is ignored.
    assert_eq!(
        ks.on_key(Keysym::space, hotkey_mods, true, true, false, now),
        KillSwitchAction::None
    );
    // Physical hotkey starts when inactive and stops when active.
    assert_eq!(
        ks.on_key(Keysym::space, hotkey_mods, true, false, false, now),
        KillSwitchAction::Start
    );
    assert_eq!(
        ks.on_key(Keysym::space, hotkey_mods, true, false, true, now),
        KillSwitchAction::Stop(StopReason::Hotkey)
    );
}
