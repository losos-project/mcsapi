use mcsapi_shell::{DisplayChoice, DisplayIdentity, DisplayMode};

use super::*;

/// A laptop's display on the left of a taller monitor, the main one.
fn desk() -> Displays {
    let display = |connector: &str, width, height| {
        let modes = vec![DisplayMode::new((width, height), 60_000)];
        Display::new(connector.to_owned(), DisplayIdentity::default(), modes)
    };
    let choice = |connector, left| DisplayChoice::new(connector).at(Some((left, 0)));
    let layout = DisplayLayout::new(false, vec![choice("DP-1", 1000), choice("eDP-1", 0)]);
    let mut displays = Displays::new((1, 1).into());
    displays.all = layout.arrange(vec![
        display("eDP-1", 1000, 600),
        display("DP-1", 1600, 900),
    ]);
    displays
}

#[test]
fn the_pointer_stays_on_a_display() {
    let desk = desk();
    let at = |x: f64, y: f64| {
        let on = desk.nearest((x, y).into());
        (on.x, on.y)
    };
    assert_eq!(at(500.0, 300.0), (500.0, 300.0));
    // Below the shorter display there is nothing.
    assert_eq!(at(500.0, 700.0), (500.0, 599.0));
    assert_eq!(at(990.0, 800.0), (1000.0, 800.0));
    assert_eq!(at(9000.0, -5.0), (2599.0, 0.0));
}

#[test]
fn touches_land_on_the_display_that_is_part_of_the_computer() {
    let desk = desk();
    assert_eq!(desk.main().size, (1600, 900).into());
    assert_eq!(desk.touch().size, (1000, 600).into());
    assert_eq!(desk.at((20.0, 20.0).into()), desk.touch());
}

#[test]
fn mirrored_displays_are_one() {
    let mut desk = desk();
    desk.all = DisplayLayout::default().arrange(desk.all);
    assert_eq!(desk.apart().count(), 1);
}
