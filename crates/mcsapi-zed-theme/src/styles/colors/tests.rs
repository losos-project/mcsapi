//! Overriding theme colours, and the overlay surface.

use gpui::Rgba;
use serde_json::json;

use super::*;

#[test]
fn surface_overlay_background() {
    let mut colors = ThemeColors::light();
    colors.panel_overlay_background = Hsla::from(gpui::rgb(0xff_0000));

    for (surface, background, expected) in [
        (0x5858_5a00, 0xdcdc_ddff, 0xdcdc_ddff),
        (0x0000_0080, 0xdcdc_ddff, 0x6d6d_6eff),
        (0xebeb_ecff, 0x2425_2900, 0xebeb_ecff),
        (0xebeb_ec00, 0x2425_2900, 0xff00_00ff),
        (0xebeb_ec00, 0x2425_2980, 0xff00_00ff),
        (0x2425_2980, 0x2425_2980, 0xff00_00ff),
    ] {
        colors.surface_background = Hsla::from(gpui::rgba(surface));
        colors.background = Hsla::from(gpui::rgba(background));
        assert_eq!(
            u32::from(Rgba::from(colors.surface_overlay_background())),
            expected,
            "surface {surface:#010x}, background {background:#010x}"
        );
    }
}

#[test]
fn override_a_single_theme_color() {
    let mut colors = ThemeColors::light();

    let magenta: Hsla = gpui::rgb(0xff_00ff).into();

    assert_ne!(colors.text, magenta);

    let overrides = ThemeColorsRefinement {
        text: Some(magenta),
        ..Default::default()
    };

    colors.refine(&overrides);

    assert_eq!(colors.text, magenta);
}

#[test]
fn override_multiple_theme_colors() {
    let mut colors = ThemeColors::light();

    let magenta: Hsla = gpui::rgb(0xff_00ff).into();
    let green: Hsla = gpui::rgb(0x00_ff00).into();

    assert_ne!(colors.text, magenta);
    assert_ne!(colors.background, green);

    let overrides = ThemeColorsRefinement {
        text: Some(magenta),
        background: Some(green),
        ..Default::default()
    };

    colors.refine(&overrides);

    assert_eq!(colors.text, magenta);
    assert_eq!(colors.background, green);
}

#[test]
fn deserialize_theme_colors_refinement_from_json() {
    let colors: ThemeColorsRefinement = serde_json::from_value(json!({
        "background": "#ff00ff",
        "text": "#ff0000"
    }))
    .unwrap();

    assert_eq!(colors.background, Some(gpui::rgb(0xff_00ff).into()));
    assert_eq!(colors.text, Some(gpui::rgb(0xff_0000).into()));
}
