use super::*;

fn mode(width: i32, height: i32, refresh_mhz: u32) -> DisplayMode {
    DisplayMode::new((width, height), refresh_mhz)
}

fn display(connector: &str, modes: &[DisplayMode]) -> Display {
    Display::new(connector.into(), DisplayIdentity::default(), modes.to_vec())
}

/// A laptop with a monitor beside it.
fn two() -> Vec<Display> {
    vec![
        display(
            "eDP-1",
            &[mode(1920, 1200, 60_000), mode(1280, 800, 60_000)],
        ),
        display(
            "DP-1",
            &[
                mode(2560, 1440, 59_951),
                mode(2560, 1440, 143_912),
                mode(1920, 1080, 60_000),
            ],
        ),
    ]
}

fn choice(connector: &str, at: Option<(i32, i32)>) -> DisplayChoice {
    DisplayChoice::new(connector).at(at)
}

fn extended(displays: Vec<DisplayChoice>) -> DisplayLayout {
    DisplayLayout::new(false, displays)
}

/// A display's corner and size.
type Area = (i32, i32, i32, i32);

fn areas(displays: &[Display]) -> Vec<(&str, Option<Area>)> {
    displays
        .iter()
        .map(|d| {
            let area = d.area.map(|a| (a.loc.x, a.loc.y, a.size.w, a.size.h));
            (d.connector.as_str(), area)
        })
        .collect()
}

#[test]
fn a_session_starts_mirrored() {
    let done = DisplayLayout::default().arrange(two());
    let whole = Some((0, 0, 1920, 1200));
    assert_eq!(areas(&done), [("eDP-1", whole), ("DP-1", whole)]);
    // Each at its own preferred mode.
    assert_eq!(done[1].mode, mode(2560, 1440, 59_951));
}

#[test]
fn displays_nobody_placed_go_in_a_row() {
    let done = extended(Vec::new()).arrange(two());
    assert_eq!(
        areas(&done),
        [
            ("eDP-1", Some((0, 0, 1920, 1200))),
            ("DP-1", Some((1920, 0, 2560, 1440))),
        ]
    );
    assert_eq!(DisplayLayout::bounds(&done).size, (4480, 1440).into());
}

#[test]
fn the_screen_starts_at_its_top_left_corner() {
    // The monitor is the main display, and the laptop sits left of it.
    let layout = extended(vec![
        choice("DP-1", Some((0, 0))),
        choice("eDP-1", Some((-1920, 240))),
    ]);
    assert_eq!(
        areas(&layout.arrange(two())),
        [
            ("DP-1", Some((1920, 0, 2560, 1440))),
            ("eDP-1", Some((0, 240, 1920, 1200))),
        ]
    );
}

#[test]
fn displays_never_overlap() {
    let layout = extended(vec![
        choice("eDP-1", Some((0, 0))),
        choice("DP-1", Some((1000, 0))),
    ]);
    assert_eq!(layout.arrange(two())[1].area.unwrap().loc, (1920, 0).into());
}

#[test]
fn displays_leave_no_gap() {
    // The one between them is unplugged.
    let layout = extended(vec![
        choice("eDP-1", Some((0, 0))),
        choice("HDMI-A-1", Some((1920, 0))),
        choice("DP-1", Some((4480, 100))),
    ]);
    assert_eq!(layout.arrange(two())[1].area.unwrap().loc, (1920, 0).into());
    // With it, the last one touches it and stays, wherever it is listed.
    let layout = extended(vec![
        choice("eDP-1", Some((0, 0))),
        choice("DP-1", Some((3200, 100))),
        choice("HDMI-A-1", Some((1920, 0))),
    ]);
    let mut displays = two();
    displays.push(display("HDMI-A-1", &[mode(1280, 1024, 60_000)]));
    assert_eq!(
        areas(&layout.arrange(displays)),
        [
            ("eDP-1", Some((0, 0, 1920, 1200))),
            ("DP-1", Some((3200, 100, 2560, 1440))),
            ("HDMI-A-1", Some((1920, 0, 1280, 1024))),
        ]
    );
}

#[test]
fn a_dropped_display_goes_beside_the_nearest_one() {
    let other = Geometry::new((0, 0).into(), (1920, 1080).into());
    let dropped = |x, y| {
        let wanted = Geometry::new((x, y).into(), (1280, 1024).into());
        let at = DisplayLayout::beside(wanted, &[other]).loc;
        (at.x, at.y)
    };
    // Level with the top or the bottom when it nearly is.
    assert_eq!(dropped(1700, 50), (1920, 56));
    assert_eq!(dropped(1700, 20), (1920, 0));
    assert_eq!(dropped(2300, -40), (1920, 0));
    assert_eq!(dropped(-1400, 300), (-1280, 300));
    // Above and below it.
    assert_eq!(dropped(300, 900), (300, 1080));
    assert_eq!(dropped(620, -1300), (640, -1024));
    // Never only at a corner.
    assert_eq!(dropped(1920, 1500), (1600, 1080));
    // Where it touches it stays.
    assert_eq!(dropped(1920, 77), (1920, 77));
}

#[test]
fn the_last_display_stays_on() {
    let off = |connector| choice(connector, None).off(true);
    let done = extended(vec![off("eDP-1")]).arrange(two());
    assert_eq!(
        areas(&done),
        [("DP-1", Some((0, 0, 2560, 1440))), ("eDP-1", None)]
    );
    let done = extended(vec![off("eDP-1"), off("DP-1")]).arrange(two());
    assert_eq!(
        areas(&done),
        [("eDP-1", Some((0, 0, 1920, 1200))), ("DP-1", None)]
    );
}

#[test]
fn a_mode_is_one_the_display_has() {
    let monitor = two().remove(1);
    let found = |w, h, mhz| monitor.mode_for(Some(mode(w, h, mhz)));
    assert_eq!(found(2560, 1440, 144_000), mode(2560, 1440, 143_912));
    assert_eq!(found(640, 480, 60_000), mode(2560, 1440, 59_951));
    assert!(two()[0].is_built_in() && !monitor.is_built_in());
}
