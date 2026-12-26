//! That the mapped roles follow the tokens.

use super::roles::ACCENT_TEXT_CONTRAST;
use super::*;

#[test]
fn mapped_roles_follow_the_tokens() {
    let source = mcsapi_theme::Theme::light();
    let tokens = source.tokens();
    let theme = theme_from_mcsapi(&source);
    assert_eq!(theme.appearance, Appearance::Light);
    assert_eq!(theme.name.as_ref(), "Derisk Light");
    let colors = theme.colors();
    assert_eq!(colors.background, hsla(tokens.background));
    assert_eq!(colors.text, hsla(tokens.foreground));
    assert_eq!(colors.border, hsla(tokens.border));
    assert_eq!(colors.border_focused, hsla(tokens.ring));
    assert_eq!(colors.element_hover, hsla(tokens.hover));
    assert_eq!(colors.elevated_surface_background, hsla(tokens.card));
    assert_eq!(theme.status().error_border, hsla(tokens.destructive));
    assert_eq!(theme.players().local().cursor, hsla(tokens.primary));
}

#[test]
fn accent_text_is_legible() {
    let source = mcsapi_theme::Theme::light();
    let tokens = source.tokens();
    let accent = tokens
        .primary
        .legible_on(tokens.background, ACCENT_TEXT_CONTRAST);
    assert!(accent.contrast(tokens.background) >= ACCENT_TEXT_CONTRAST);
    assert_eq!(
        theme_from_mcsapi(&source).colors().text_accent,
        hsla(accent)
    );
}

#[test]
fn dark_themes_keep_zed_dark_defaults_for_unmapped_roles() {
    let theme = theme_from_mcsapi(&mcsapi_theme::Theme::dark());
    assert_eq!(theme.appearance, Appearance::Dark);
    assert_eq!(
        theme.colors().terminal_ansi_red,
        ThemeColors::dark().terminal_ansi_red
    );
}
