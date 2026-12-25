//! Theme files: inheritance, warnings and errors.

use mcsapi_theme::{Color, Scheme, Theme};

#[test]
fn a_theme_can_inherit_and_override() {
    let parsed = Theme::parse(
        "name = \"Paper\"\ninherits = \"derisk-light\"\n[colors]\naccent = \"rose\"\n[shape]\nradius = 10\n",
        Theme::builtin,
    )
    .unwrap();
    let theme = parsed.theme;
    assert_eq!(theme.name, "Paper");
    assert_eq!(theme.scheme, Scheme::Light);
    assert_eq!(theme.palette.background, Theme::light().palette.background);
    // An accent the file names is taken as written.
    assert_eq!(Some(theme.palette.accent), mcsapi_theme::accent("rose"));
    assert_eq!(theme.tokens().radius, 10);
}

#[test]
fn an_inherited_accent_is_rechecked_against_a_new_background() {
    let theme = Theme::parse(
        "inherits = \"derisk-dark\"\nscheme = \"light\"\n[colors]\nbackground = \"#ffffff\"\n",
        Theme::builtin,
    )
    .unwrap()
    .theme;
    assert!(theme.palette.accent.contrast(Color::WHITE) >= 3.0);
}

#[test]
fn unknown_keys_warn_and_bad_values_fail() {
    let parsed = Theme::parse("[colors]\nsparkle = \"#ffffff\"\n[future]\nx = 1\n", |_| {
        None
    })
    .unwrap();
    assert_eq!(parsed.warnings.len(), 2);
    assert_eq!(parsed.warnings[0].line, 2);

    for (text, line) in [
        ("[colors]\naccent = \"chartreuse\"", 2),
        ("scheme = \"sepia\"", 1),
        ("[shape]\nradius = 2.5", 2),
        ("[shape]\nradius = 99", 2),
        ("[fonts]\nsize = \"big\"", 2),
        ("inherits = \"nope\"", 1),
        ("name = \"a\"\nname = \"b\"", 2),
        ("[colors\n", 1),
        ("just words", 1),
        ("name = \"unterminated", 1),
    ] {
        let error = Theme::parse(text, Theme::builtin).unwrap_err();
        assert_eq!(error.line, line, "{text}: {error}");
    }
}

#[test]
fn comments_and_escapes_parse() {
    let theme = Theme::parse(
        "# a theme\nname = \"Say \\\"hi\\\" # not a comment\" # a comment\n[shape] # shape\nradius = 4 # px\n",
        |_| None,
    )
    .unwrap()
    .theme;
    assert_eq!(theme.name, "Say \"hi\" # not a comment");
    assert_eq!(theme.radius, 4);
}
