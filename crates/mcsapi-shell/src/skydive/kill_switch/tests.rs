use super::*;

#[test]
fn double_esc_triggers_only_for_physical_presses_within_window() {
    let mut ks = KillSwitch::new(None);
    let t0 = Instant::now();
    let none = Modifiers::default();

    // Synthetic Escape presses never trigger the kill-switch.
    assert_eq!(
        ks.on_key(Keysym::Escape, none, true, true, true, t0),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            true,
            true,
            true,
            t0 + Duration::from_millis(50)
        ),
        KillSwitchAction::None
    );

    // First physical Escape arms the detector; release is ignored.
    assert_eq!(
        ks.on_key(Keysym::Escape, none, true, false, true, t0),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            false,
            false,
            true,
            t0 + Duration::from_millis(20)
        ),
        KillSwitchAction::None
    );
    // Second physical Escape within a second triggers DoubleEsc stop.
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            true,
            false,
            true,
            t0 + Duration::from_millis(900)
        ),
        KillSwitchAction::Stop(StopReason::DoubleEsc)
    );

    // After stopping, a slow pair (over a second apart) does not trigger.
    let t1 = t0 + Duration::from_secs(2);
    assert_eq!(
        ks.on_key(Keysym::Escape, none, true, false, true, t1),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            true,
            false,
            true,
            t1 + Duration::from_millis(1100)
        ),
        KillSwitchAction::None
    );

    // An intervening key cancels the pending first Escape.
    let t2 = t1 + Duration::from_secs(5);
    assert_eq!(
        ks.on_key(Keysym::Escape, none, true, false, true, t2),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::a,
            none,
            true,
            false,
            true,
            t2 + Duration::from_millis(50)
        ),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            true,
            false,
            true,
            t2 + Duration::from_millis(100)
        ),
        KillSwitchAction::None
    );

    // Inactive sessions ignore double-Esc.
    let t3 = t2 + Duration::from_secs(2);
    assert_eq!(
        ks.on_key(Keysym::Escape, none, true, false, false, t3),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            none,
            true,
            false,
            false,
            t3 + Duration::from_millis(100)
        ),
        KillSwitchAction::None
    );
}

#[test]
fn toggle_hotkey_starts_and_stops_for_physical_input_only() {
    let hotkey_mods = Modifiers {
        logo: true,
        shift: true,
        ctrl: false,
        alt: false,
    };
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
