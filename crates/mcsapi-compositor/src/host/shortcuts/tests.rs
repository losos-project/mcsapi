use smithay::wayland::keyboard_shortcuts_inhibit::KeyboardShortcutsInhibitorSeat as _;

use super::{super::testing::Session, Shortcuts};

#[test]
fn only_the_window_with_the_keyboard_holds_the_shortcuts() {
    let (mut session, mut app) = Session::with_app();
    let greedy = app.window(&mut session, (100, 100));
    app.window(&mut session, (100, 100));
    app.inhibit_shortcuts(&mut session, greedy);

    let compositor = &session.compositor;
    let surface = |i: usize| compositor.windows[i].toplevel().unwrap().wl_surface();
    // The inhibitor is in force, and Smithay counts it whoever is focused.
    assert!(compositor.seat.keyboard_shortcuts_inhibited());
    assert!(!Shortcuts::held_by(&compositor.seat, surface(1)));
    assert!(Shortcuts::held_by(&compositor.seat, surface(0)));
}
