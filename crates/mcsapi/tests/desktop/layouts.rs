//! Where layouts place windows.

use mcsapi::{Error, Geometry, Layout};

use super::{bounds, desktop, window, windows};

#[test]
fn tall_layout_is_lazy_and_distributes_all_pixels() {
    let mut placements = Layout::Tall.arrange(bounds(101, 101), windows(4)).unwrap();
    assert_eq!(placements.len(), 4);
    assert_eq!(placements.next().unwrap().geometry, bounds(50, 101));
    for (index, (y, height)) in [(10, 34), (44, 34), (78, 33)].into_iter().enumerate() {
        let placement = placements.next().unwrap();
        assert_eq!(placement.window, window(index as u64 + 2));
        assert_eq!(
            placement.geometry,
            Geometry::new((30, y).into(), (51, height).into())
        );
    }
    assert_eq!(placements.len(), 0);
    assert_eq!(placements.next(), None);
    assert_eq!(placements.next(), None);
}

#[test]
fn empty_single_and_monocle_layouts_are_well_defined() {
    assert_eq!(Layout::Tall.arrange(bounds(1, 1), []).unwrap().count(), 0);
    assert_eq!(
        Layout::Tall
            .arrange(bounds(1, 1), [window(1)])
            .unwrap()
            .next()
            .unwrap()
            .geometry,
        bounds(1, 1)
    );
    assert!(
        Layout::Monocle
            .arrange(bounds(1, 1), windows(20))
            .unwrap()
            .all(|p| p.geometry == bounds(1, 1))
    );
    let mut desktop = desktop();
    desktop.insert(window(1)).unwrap();
    desktop.set_layout(Layout::Monocle);
    assert_eq!(desktop.active().layout(), Layout::Monocle);
}

#[test]
fn invalid_bounds_and_too_small_tiles_are_rejected() {
    assert!(matches!(
        Layout::Tall.arrange(bounds(0, 10), []),
        Err(Error::InvalidGeometry)
    ));
    assert!(matches!(
        Layout::Tall.arrange(bounds(1, 10), [window(1), window(2)]),
        Err(Error::InsufficientSpace)
    ));
    assert!(matches!(
        Layout::Tall.arrange(bounds(10, 1), windows(3)),
        Err(Error::InsufficientSpace)
    ));
    let overflowing = Geometry::new((i32::MAX, 0).into(), (1, 1).into());
    assert!(matches!(
        Layout::Tall.arrange(overflowing, []),
        Err(Error::InvalidGeometry)
    ));
    let overflowing = Geometry::new((0, i32::MAX).into(), (1, 1).into());
    assert!(matches!(
        Layout::Tall.arrange(overflowing, []),
        Err(Error::InvalidGeometry)
    ));
}

#[test]
fn extreme_valid_coordinates_do_not_overflow() {
    let bounds = Geometry::new((i32::MIN, i32::MIN).into(), (i32::MAX, i32::MAX).into());
    assert_eq!(Layout::Tall.arrange(bounds, windows(4)).unwrap().count(), 4);
}
