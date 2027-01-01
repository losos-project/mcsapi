//! Sizes with and without a touchscreen.

use mcsapi_theme::{Density, Theme};

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < f32::EPSILON
}

#[test]
fn a_touchscreen_gets_every_size_as_written() {
    for size in [0.0, 1.0, 12.0, 36.0] {
        assert!(same(Density::Roomy.space(size), size));
        assert!(same(Density::Roomy.text(size), size));
        assert!(same(Density::Roomy.control(size), size));
    }
}

#[test]
fn a_mouse_gets_smaller_ones_it_can_still_hit_and_read() {
    let compact = Density::Compact;
    assert!(same(compact.space(24.0), 16.0));
    assert!(same(compact.control(36.0), 28.0));
    assert!(same(compact.control(28.0), 24.0));
    assert!(same(compact.text(14.0), 13.0));
    assert!(same(compact.text(13.0), 12.0));
    // What is at its smallest stays there.
    assert!(same(compact.space(1.0), 1.0));
    assert!(same(compact.control(16.0), 16.0));
    assert!(same(compact.text(11.0), 11.0));
}

#[test]
fn a_bigger_size_never_becomes_the_smaller_one() {
    let sizes = || (0_u8..100).map(f32::from);
    for (small, big) in sizes().zip(sizes().skip(1)) {
        for size in [Density::space, Density::text, Density::control] {
            assert!(size(Density::Compact, small) <= size(Density::Compact, big));
        }
    }
}

#[test]
fn a_compact_theme_has_smaller_letters_once() {
    let theme = Theme::dark().compact();
    assert_eq!(theme.density, Density::Compact);
    assert!(same(theme.fonts.size, 13.0));
    assert!(same(theme.fonts.small_size, 12.0));
    assert_eq!(theme.clone().compact(), theme);
}

#[test]
fn a_density_reads_back_from_its_name() {
    for density in [Density::Compact, Density::Roomy] {
        assert_eq!(Density::parse(density.as_str()), Some(density));
    }
    assert_eq!(Density::parse("cosy"), None);
}
