//! The desktop's colours, as the canvas paints them.

use crate::Color32;

impl From<mcsapi_theme::Color> for Color32 {
    fn from(color: mcsapi_theme::Color) -> Self {
        Self::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
    }
}

impl From<Color32> for mcsapi_theme::Color {
    fn from(color: Color32) -> Self {
        let [r, g, b, a] = color.to_srgba_unmultiplied();
        Self::rgba(r, g, b, a)
    }
}

/// The five shell colours.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Theme {
    /// Background of the page.
    pub background: Color32,
    /// Background of raised surfaces.
    pub surface: Color32,
    /// Text.
    pub foreground: Color32,
    /// Borders and separators.
    pub border: Color32,
    /// The accent: what is selected or focused.
    pub accent: Color32,
}

impl Default for Theme {
    /// The shell colours of the default theme, `derisk-dark`.
    fn default() -> Self {
        Self::from(&mcsapi_theme::Theme::dark())
    }
}

impl From<&mcsapi_theme::Theme> for Theme {
    /// The shell colours of a full theme. Fonts, icons, the radius and the
    /// destructive colour are not among them; read those from the theme.
    fn from(theme: &mcsapi_theme::Theme) -> Self {
        let palette = &theme.palette;
        Self {
            background: palette.background.into(),
            surface: palette.surface.into(),
            foreground: palette.foreground.into(),
            border: palette.border.into(),
            accent: palette.accent.into(),
        }
    }
}

impl Theme {
    /// The theming engine's palette for these colours, with the default
    /// destructive one.
    #[must_use]
    pub fn palette(&self) -> mcsapi_theme::Palette {
        mcsapi_theme::Palette {
            background: self.background.into(),
            surface: self.surface.into(),
            foreground: self.foreground.into(),
            border: self.border.into(),
            accent: self.accent.into(),
            destructive: mcsapi_theme::Theme::dark().palette.destructive,
        }
    }
}
