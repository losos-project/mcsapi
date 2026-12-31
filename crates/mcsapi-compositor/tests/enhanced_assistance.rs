//! The Enhanced Assistance part of the public API.

mod common;

use common::Empty;

#[test]
fn enhanced_assistance_compositor_commands_and_kill_switch_api() {
    use std::time::{Duration, Instant};

    use mcsapi::Geometry;
    use mcsapi_compositor::{
        AgentCursorState, CaptureRequest, Command, Compositor, HitRegions, Keysym, KillSwitch,
        KillSwitchAction, Modifier, Modifiers, StopReason, canvas::Pos2,
    };

    let hotkey_mods = Modifiers::default()
        .with(Modifier::Logo)
        .with(Modifier::Shift);
    let compositor = Compositor::new(Empty).enhanced_assistance_hotkey(Keysym::space, hotkey_mods);
    drop(compositor);

    let clean = Command::CaptureWith {
        id: 42,
        exclude_overlay: true,
    };
    assert_eq!(
        clean,
        Command::CaptureWith {
            id: 42,
            exclude_overlay: true
        }
    );

    let req = CaptureRequest::new(42, true);
    assert!(req.exclude_overlay);

    let hit_cmd = Command::SetEnhancedAssistanceHitRegions(vec![Geometry::new(
        (10, 10).into(),
        (120, 40).into(),
    )]);
    assert!(matches!(
        hit_cmd,
        Command::SetEnhancedAssistanceHitRegions(_)
    ));

    let cursor_cmd = Command::SetAgentCursor {
        active: true,
        x: 320,
        y: 180,
        clicking: true,
        label: Some("Clicking Save".into()),
    };
    assert!(matches!(
        cursor_cmd,
        Command::SetAgentCursor { active: true, .. }
    ));

    let regions = HitRegions::from_geometries(&[Geometry::new((10, 10).into(), (120, 40).into())]);
    assert!(regions.contains(Pos2::new(50.0, 25.0)));
    assert!(!regions.contains(Pos2::new(400.0, 400.0)));

    let mut cursor = AgentCursorState::default();
    cursor.activate(Pos2::new(10.0, 20.0), Some("Agent".into()));
    assert!(cursor.active);
    cursor.deactivate();
    assert!(!cursor.active);

    let mut ks = KillSwitch::new(Some((Keysym::space, hotkey_mods)));
    let now = Instant::now();
    assert_eq!(
        ks.on_key(Keysym::space, hotkey_mods, true, false, false, now),
        KillSwitchAction::Start
    );
    assert_eq!(
        ks.on_key(Keysym::Escape, Modifiers::default(), true, false, true, now),
        KillSwitchAction::None
    );
    assert_eq!(
        ks.on_key(
            Keysym::Escape,
            Modifiers::default(),
            true,
            false,
            true,
            now + Duration::from_millis(200)
        ),
        KillSwitchAction::Stop(StopReason::DoubleEsc)
    );
}
