use mcsapi_ui::egui::{self, Modifiers, Vec2};
use mcsapi_ui::gesture::{EguiBridge, GestureEvent};

#[test]
fn bridge_marks_gesture_boundaries_and_relative_zoom() {
    let mut bridge = EguiBridge::default();
    let mods = Modifiers::NONE;
    let phase = |first: Option<egui::Event>| match first {
        Some(egui::Event::MouseWheel { phase, .. }) => Some(phase),
        _ => None,
    };
    assert_eq!(
        phase(
            bridge
                .events(GestureEvent::HoldBegin { fingers: 3 }, mods)
                .next()
        ),
        Some(egui::TouchPhase::Start)
    );
    assert_eq!(
        phase(
            bridge
                .events(GestureEvent::HoldEnd { cancelled: false }, mods)
                .next()
        ),
        Some(egui::TouchPhase::Cancel),
        "resting fingers never start momentum"
    );
    // Only the bridge's state matters here; it moves on without the events.
    let _ = bridge.events(GestureEvent::PinchBegin { fingers: 2 }, mods);
    let zoom = |event| match event {
        egui::Event::Zoom(z) => Some(z),
        _ => None,
    };
    let update = |scale| GestureEvent::PinchUpdate {
        delta: Vec2::ZERO,
        scale,
        rotation: 0.0,
    };
    assert_eq!(bridge.events(update(2.0), mods).find_map(zoom), Some(2.0));
    assert_eq!(bridge.events(update(3.0), mods).find_map(zoom), Some(1.5));
}
