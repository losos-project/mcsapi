use mcsapi::{Geometry, WindowId};
use mcsapi_compositor::{Compositor, Placement, Shell};

struct Empty;

impl Shell for Empty {
    fn map_window(&mut self, _app_id: &str, _title: &str) -> WindowId {
        WindowId::new(1).unwrap()
    }
    fn unmap_window(&mut self, _window: WindowId) {}
    fn set_output(&mut self, _size: (i32, i32)) {}
    fn focused(&self) -> Option<WindowId> {
        None
    }
    fn placements(&self) -> Vec<Placement> {
        Vec::new()
    }
}

#[test]
fn undecorated_content_fills_the_frame() {
    let frame = Geometry::new((10, 20).into(), (300, 200).into());
    let p = Placement::undecorated(WindowId::new(3).unwrap(), frame, true);
    assert_eq!(p.client, frame);
    assert!(p.focused);
}

#[test]
fn remote_jobs_fail_once_the_compositor_is_gone() {
    let mut compositor = Compositor::new(Empty).launch("foot");
    let remote = compositor.remote();
    let clone = remote.clone();
    drop(compositor);
    assert!(!remote.run(|_shell: &mut Empty| {}));
    assert!(!clone.run(|_shell: &mut Empty| {}));
}

#[test]
fn frames_follow_the_refresh_rate() {
    use std::time::Duration;

    use mcsapi_compositor::OutputTiming;

    let hz = |hz: u32, vrr: bool| OutputTiming {
        refresh_mhz: hz * 1000,
        vrr,
    };
    assert_eq!(OutputTiming::default(), hz(60, false));
    assert_eq!(
        hz(144, false).refresh_interval(),
        Duration::from_nanos(6_944_444)
    );
    // Never faster than the display refreshes.
    assert_eq!(
        hz(60, true).interval_for(240),
        hz(60, true).refresh_interval()
    );
    // Without VRR, a whole number of refreshes at or under the target rate.
    assert_eq!(
        hz(60, false).interval_for(30),
        hz(60, false).refresh_interval() * 2
    );
    assert_eq!(
        hz(120, false).interval_for(30),
        hz(120, false).refresh_interval() * 4
    );
    assert_eq!(
        hz(144, false).interval_for(30),
        hz(144, false).refresh_interval() * 5
    );
    assert_eq!(
        hz(165, false).interval_for(30),
        hz(165, false).refresh_interval() * 6
    );
    // With VRR, exactly the target.
    assert_eq!(
        hz(144, true).interval_for(30),
        Duration::from_nanos(33_333_333)
    );
    // At least the target: as few refreshes as keep it, never fewer frames.
    for (refresh, periods) in [(60, 1), (90, 1), (120, 2), (144, 2), (165, 2), (240, 4)] {
        assert_eq!(
            hz(refresh, false).interval_at_least(60),
            hz(refresh, false).refresh_interval() * periods
        );
    }
    assert_eq!(
        hz(48, false).interval_at_least(60),
        hz(48, false).refresh_interval()
    );
    assert_eq!(
        hz(144, true).interval_at_least(60),
        Duration::from_nanos(16_666_666)
    );
    // Nonsense refresh rates fall back to something sane.
    assert!(hz(0, false).refresh_interval() <= Duration::from_secs(1));
}

#[test]
fn window_pictures_map_screen_areas_onto_their_rows() {
    use mcsapi_compositor::{WindowPictures, egui};
    let pictures = WindowPictures {
        texture: egui::TextureId::User(1),
        size: egui::vec2(1000.0, 500.0),
    };
    // GL rows run bottom to top: the screen's top is v = 1.
    let uv = pictures.uv(egui::Rect::from_min_max(
        egui::pos2(100.0, 0.0),
        egui::pos2(600.0, 250.0),
    ));
    assert_eq!(uv.min, egui::pos2(0.1, 1.0));
    assert_eq!(uv.max, egui::pos2(0.6, 0.5));
}

#[test]
fn a_motion_stretches_the_frame_onto_where_it_is_shown() {
    use mcsapi::Geometry;
    use mcsapi_compositor::Motion;
    let frame = Geometry::new((100, 100).into(), (400, 200).into());
    let m = Motion {
        shown: Geometry::new((0, 50).into(), (200, 100).into()),
        opacity: 128,
    };
    assert_eq!(m.stretch(frame), (0.5, 0.5));
    assert_eq!(m.map(frame, (100.0, 100.0)), (0.0, 50.0));
    assert_eq!(m.map(frame, (500.0, 300.0)), (200.0, 150.0));
}

#[test]
fn skydive_compositor_commands_and_kill_switch_api() {
    use std::time::{Duration, Instant};

    use mcsapi::Geometry;
    use mcsapi_compositor::{
        AgentCursorState, CaptureRequest, Command, Compositor, HitRegions, Keysym, KillSwitch,
        KillSwitchAction, Modifiers, StopReason, egui,
    };

    let hotkey_mods = Modifiers {
        logo: true,
        shift: true,
        ctrl: false,
        alt: false,
    };
    let compositor = Compositor::new(Empty).skydive_hotkey(Keysym::space, hotkey_mods);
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

    let hit_cmd =
        Command::SetSkydiveHitRegions(vec![Geometry::new((10, 10).into(), (120, 40).into())]);
    assert!(matches!(hit_cmd, Command::SetSkydiveHitRegions(_)));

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
    assert!(regions.contains(egui::pos2(50.0, 25.0)));
    assert!(!regions.contains(egui::pos2(400.0, 400.0)));

    let mut cursor = AgentCursorState::default();
    cursor.activate(egui::pos2(10.0, 20.0), Some("Agent".into()));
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
