//! Setting Zed's colour roles from an mcsapi theme's tokens.

use std::sync::Arc;

use gpui::{Hsla, Rgba, WindowBackgroundAppearance};
use mcsapi_theme::{Color, Scheme, Tokens};

use crate::{
    Appearance, PlayerColors, StatusColors, SyntaxTheme, SystemColors, Theme, ThemeColors,
    ThemeStyles,
};

mod roles;
#[cfg(test)]
mod tests;

use roles::TokenRoles;

fn hsla(color: Color) -> Hsla {
    let [r, g, b, a] = color.to_f32();
    Rgba { r, g, b, a }.into()
}

/// The [`Theme`] for an mcsapi theme, named after it.
#[must_use]
pub fn theme_from_mcsapi(theme: &mcsapi_theme::Theme) -> Theme {
    let appearance = match theme.scheme {
        Scheme::Dark => Appearance::Dark,
        Scheme::Light => Appearance::Light,
    };
    theme_from_tokens(&theme.name, appearance, &theme.tokens())
}

/// The [`Theme`] for a set of mcsapi tokens, for callers that hold tokens
/// without the theme they were derived from.
#[must_use]
pub fn theme_from_tokens(name: &str, appearance: Appearance, tokens: &Tokens) -> Theme {
    // Zed's defaults cover the roles mcsapi has no token for, in the same
    // appearance so they sit naturally next to the mapped ones.
    let (mut colors, mut status, mut player) = match appearance {
        Appearance::Dark => (
            ThemeColors::dark(),
            StatusColors::dark(),
            PlayerColors::dark(),
        ),
        Appearance::Light => (
            ThemeColors::light(),
            StatusColors::light(),
            PlayerColors::light(),
        ),
    };
    let roles = TokenRoles::new(tokens);
    roles.color_elements(&mut colors);
    roles.color_text(&mut colors);
    roles.color_bars_and_panels(&mut colors);
    roles.color_scrollbars(&mut colors);
    roles.color_content(&mut colors);
    roles.color_status(&mut status);
    roles.color_local_player(&mut player);

    // Zed only ships a dark syntax theme without its registry; light themes
    // highlight nothing until mcsapi themes carry syntax colors.
    let syntax = match appearance {
        Appearance::Dark => crate::fallback_themes::zed_default_dark().styles.syntax,
        Appearance::Light => Arc::new(SyntaxTheme::default()),
    };

    Theme {
        id: name.to_lowercase().replace(' ', "-"),
        name: name.to_owned().into(),
        appearance,
        styles: ThemeStyles {
            window_background_appearance: WindowBackgroundAppearance::Opaque,
            system: SystemColors::default(),
            accents: roles.accents(),
            colors,
            status,
            player,
            syntax,
        },
    }
}
