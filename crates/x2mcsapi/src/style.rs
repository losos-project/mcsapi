//! The style foreign apps are given, taken from the current components.

use mcsapi_theme::{Scheme, Theme, Tokens};

mod rgba;
mod sizes;

pub use rgba::Rgba;
pub use sizes::{Fonts, Geometry};

/// Everything needed to restyle a foreign app.
///
/// Nothing here is a separate design: colors and radii come from the theme's
/// [`Tokens`], button sizes from [`ButtonSize`](mcsapi_ui::controls::ButtonSize), which
/// `mcsapi-components-gpui` draws with, and font families from the theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// Component colors by role, plus the corner radius.
    pub tokens: Tokens,
    /// Sizes of the components.
    pub geometry: Geometry,
    /// Font families the components draw with.
    pub fonts: Fonts,
    /// Light or dark, for the base each foreign toolkit starts from.
    pub scheme: Scheme,
}

impl Default for Style {
    fn default() -> Self {
        Self::from_spec(&Theme::dark())
    }
}

impl Style {
    /// The style of the components drawn with `theme`.
    #[must_use]
    pub fn from_spec(theme: &Theme) -> Self {
        let tokens = theme.tokens();
        Self {
            tokens,
            geometry: Geometry::of(&tokens, theme.density),
            fonts: Fonts::of(&theme.fonts),
            scheme: theme.scheme,
        }
    }

    /// Component colors by role, shared by every target.
    #[must_use]
    pub fn palette(&self) -> Palette {
        let t = &self.tokens;
        Palette {
            background: t.background.into(),
            foreground: t.foreground.into(),
            card: t.card.into(),
            field: t.field.into(),
            muted: t.muted.into(),
            muted_foreground: t.muted_foreground.into(),
            primary: t.primary.into(),
            primary_foreground: t.primary_foreground.into(),
            secondary: t.secondary.into(),
            hover: t.hover.into(),
            destructive: t.destructive.into(),
            destructive_foreground: t.destructive_foreground.into(),
            border: t.border.into(),
            ring: t.ring.into(),
            overlay: t.overlay.into(),
            selection: Rgba::from(t.primary).with_alpha(0x55),
            selected: t.background.mix(t.primary, 1.0 / 3.0).into(),
        }
    }
}

/// Component colors by shadcn role, as [`Rgba`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Palette {
    /// Page background.
    pub background: Rgba,
    /// Default text.
    pub foreground: Rgba,
    /// Cards, menus and popovers.
    pub card: Rgba,
    /// Text fields, lists and documents.
    pub field: Rgba,
    /// Subtle fills such as code and tracks.
    pub muted: Rgba,
    /// Placeholders and secondary text.
    pub muted_foreground: Rgba,
    /// Primary buttons, checked controls and links.
    pub primary: Rgba,
    /// Text on a primary fill.
    pub primary_foreground: Rgba,
    /// Ordinary buttons.
    pub secondary: Rgba,
    /// Hovered buttons.
    pub hover: Rgba,
    /// Destructive buttons.
    pub destructive: Rgba,
    /// Text on a destructive fill.
    pub destructive_foreground: Rgba,
    /// Borders and separators.
    pub border: Rgba,
    /// Focus ring.
    pub ring: Rgba,
    /// Backdrop behind dialogs.
    pub overlay: Rgba,
    /// Text selection: the primary color, translucent.
    pub selection: Rgba,
    /// What `selection` looks like on the page background, opaque, for the
    /// toolkits that draw other things under it.
    pub selected: Rgba,
}
