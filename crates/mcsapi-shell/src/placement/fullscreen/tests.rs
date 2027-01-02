use mcsapi::{Geometry, WindowId};

use crate::{Edges, Extent, Motion, Placement};

fn display() -> Geometry {
    Geometry::new((0, 0).into(), (1920, 1080).into())
}

fn tile(id: u64) -> Placement {
    let frame = Geometry::new((0, 30).into(), (960, 1050).into());
    Placement::undecorated(WindowId::new(id).unwrap(), frame, false)
}

fn dialog(id: u64) -> Placement {
    Placement {
        tiled: Edges::NONE,
        ..tile(id)
    }
}

fn film(id: u64) -> Placement {
    Placement {
        extent: Extent::Fullscreen,
        ..Placement::undecorated(WindowId::new(id).unwrap(), display(), true)
    }
}

fn ids(windows: &[Placement]) -> Vec<WindowId> {
    windows.iter().map(|p| p.window).collect()
}

#[test]
fn a_fullscreen_window_hides_what_is_under_it() {
    let windows = [tile(1), dialog(2), film(3), dialog(4)];
    assert_eq!(Placement::hidden(&windows), ids(&windows[..2]));
}

#[test]
fn it_hides_nothing_on_its_way_there() {
    let moving = Placement {
        motion: Some(Motion {
            shown: tile(3).frame,
            opacity: 255,
        }),
        ..film(3)
    };
    let windows = [tile(1), moving];
    assert_eq!(Placement::hidden(&windows), []);
    assert_eq!(Placement::fullscreen_on(&windows, display()), None);
}

#[test]
fn it_leaves_other_displays_alone() {
    let beside = Geometry::new((1920, 0).into(), (1920, 1080).into());
    let other = Placement::undecorated(WindowId::new(1).unwrap(), beside, false);
    let windows = [other, film(2)];
    assert_eq!(Placement::hidden(&windows), []);
    assert_eq!(Placement::fullscreen_on(&windows, beside), None);
}

#[test]
fn a_dialog_over_it_leaves_it_in_front_and_a_tile_does_not() {
    let front = |windows: &[Placement]| Placement::fullscreen_on(windows, display());
    assert_eq!(front(&[tile(1), film(2)]), WindowId::new(2));
    assert_eq!(front(&[film(2), dialog(3)]), WindowId::new(2));
    assert_eq!(front(&[film(2), tile(3)]), None);
    let maximized = Placement {
        extent: Extent::Maximized,
        ..dialog(3)
    };
    assert_eq!(front(&[film(2), maximized]), None);
    assert_eq!(front(&[]), None);
}
