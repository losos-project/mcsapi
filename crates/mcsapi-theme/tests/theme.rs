//! Colours, derived tokens and the built-in themes.

use mcsapi_theme::{Color, Theme};

#[test]
fn colors_round_trip_through_text() {
    for text in ["#0f172a", "#a3e63580", "#000000"] {
        assert_eq!(text.parse::<Color>().unwrap().to_string(), text);
    }
    assert_eq!("#fff".parse::<Color>(), Ok(Color::WHITE));
    for bad in ["0f172a", "#0f172", "#gggggg", "#", "#0f172a0"] {
        assert!(bad.parse::<Color>().is_err(), "{bad}");
    }
}

#[test]
fn contrast_follows_wcag() {
    assert!((Color::BLACK.contrast(Color::WHITE) - 21.0).abs() < 0.01);
    assert!((Color::WHITE.contrast(Color::WHITE) - 1.0).abs() < 0.01);
}

#[test]
fn default_tokens_match_the_web_interface() {
    // Measured from a screenshot of the LosOS web interface: page, card,
    // card border and accent exactly; secondary text as close as the
    // derivation gets to its slate-400.
    let t = Theme::dark().tokens();
    assert_eq!(t.background, Color::rgb(10, 14, 18));
    assert_eq!(t.card, Color::rgb(20, 27, 34));
    assert_eq!(t.border, Color::rgb(33, 44, 54));
    assert_eq!(t.primary, Color::rgb(72, 179, 192));
    assert_eq!(t.muted_foreground, Color::rgb(148, 155, 164));
    assert_eq!(t.field, Color::rgb(16, 22, 28));
    assert_eq!(t.hover, Color::rgb(31, 41, 51));
    // Dark text on the accent, as on the web interface's selected item.
    assert_eq!(t.primary_foreground, Color::rgb(10, 14, 18));
    assert_eq!(t.destructive_foreground, Color::rgb(254, 242, 242));
    assert_eq!(t.overlay, Color::black_alpha(160));
    assert_eq!(t.radius, 6);

    // The light theme's border is the one the old derivation drew.
    let light = mcsapi_theme::Tokens::derive(&Theme::light().palette, 6);
    assert_eq!(light.card, Color::rgb(237, 241, 246));
    assert_eq!(light.muted_foreground, Color::rgb(99, 107, 121));
    assert_eq!(light.hover, Color::rgb(212, 220, 230));
    assert_eq!(light.border, Color::rgb(187, 198, 212));
}

#[test]
fn every_builtin_theme_keeps_its_accent_legible() {
    for id in Theme::BUILTIN {
        let theme = Theme::builtin(id).unwrap();
        let p = theme.palette;
        assert!(p.accent.contrast(p.background) >= 3.0, "{id} accent");
        assert!(p.foreground.contrast(p.background) >= 7.0, "{id} text");
        // A theme written out reads back identically.
        let parsed = Theme::parse(&theme.to_text(), |_| None).unwrap();
        assert_eq!(parsed.theme, theme, "{id}");
        assert!(parsed.warnings.is_empty());
    }
}

#[test]
fn light_accents_are_darkened_only_as_far_as_needed() {
    let sky = mcsapi_theme::accent("sky").unwrap();
    let light = Theme::light().with_accent(sky);
    assert_ne!(light.palette.accent, sky);
    assert!(light.palette.accent.contrast(light.palette.background) >= 3.0);
    // One step less would not have been enough.
    assert!(
        sky.mix(Color::BLACK, 0.0)
            .contrast(light.palette.background)
            < 3.0
    );
    // On dark, the accents already pass and are kept as they are.
    assert_eq!(Theme::dark().with_accent(sky).palette.accent, sky);
}

#[test]
fn builtin_themes_name_phinger_for_the_cursor() {
    // The light cursors read on the dark page, the dark ones on the light.
    assert_eq!(Theme::dark().icons.cursor, "phinger-cursors-light");
    assert_eq!(Theme::high_contrast().icons.cursor, "phinger-cursors-light");
    assert_eq!(Theme::light().icons.cursor, "phinger-cursors-dark");
    assert!(
        mcsapi_theme::export::environment(&Theme::light())
            .contains(&("XCURSOR_THEME", "phinger-cursors-dark".to_owned()))
    );
}
