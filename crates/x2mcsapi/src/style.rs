//! The style foreign apps are given, taken from the current components.

use std::fmt;

use mcsapi_theme::{Color, Fonts as ThemeFonts, Scheme, Theme, Tokens};
use mcsapi_ui::controls::ButtonSize;

/// Everything needed to restyle a foreign app.
///
/// Nothing here is a separate design: colors and radii come from the theme's
/// [`Tokens`], button sizes from [`ButtonSize`], which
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
    pub fn from_spec(theme: &Theme) -> Self {
        let tokens = theme.tokens();
        Self {
            tokens,
            geometry: Geometry::of(&tokens),
            fonts: Fonts::of(&theme.fonts),
            scheme: theme.scheme,
        }
    }

    /// Component colors by role, shared by every target.
    pub fn palette(&self) -> Palette {
        let t = &self.tokens;
        Palette {
            background: t.background.into(),
            foreground: t.foreground.into(),
            card: t.card.into(),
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
}

/// Sizes of the rendered components, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// Height of a default button.
    pub control_height: f32,
    /// Horizontal padding of a default button.
    pub control_padding_x: f32,
    /// Height of a small button, used for compact controls.
    pub small_control_height: f32,
    /// Horizontal padding of a small button.
    pub small_padding_x: f32,
    /// Horizontal padding inside a text field.
    pub input_padding_x: f32,
    /// Vertical padding inside a text field.
    pub input_padding_y: f32,
    /// Padding inside a card.
    pub card_padding: f32,
    /// Corner radius of controls.
    pub control_radius: f32,
    /// Corner radius of cards, dialogs and menus.
    pub card_radius: f32,
    /// Width of borders.
    pub border_width: f32,
    /// Width of the focus ring.
    pub ring_width: f32,
}

impl Geometry {
    /// The sizes the components have with `tokens`.
    pub fn of(tokens: &Tokens) -> Self {
        let (control, small) = (ButtonSize::Default, ButtonSize::Sm);
        let radius = f32::from(tokens.radius);
        Self {
            control_height: control.height(),
            control_padding_x: control.padding_x(),
            small_control_height: small.height(),
            small_padding_x: small.padding_x(),
            input_padding_x: 12.0,
            input_padding_y: 8.0,
            card_padding: 16.0,
            control_radius: radius,
            card_radius: radius + 2.0,
            border_width: 1.0,
            ring_width: 2.0,
        }
    }
}

/// Font families and sizes, most preferred family first.
#[derive(Clone, Debug, PartialEq)]
pub struct Fonts {
    /// Proportional families, ending with a generic CSS family.
    pub proportional: Vec<String>,
    /// Weight of the first proportional family, for example 300 for light.
    pub weight: u16,
    /// Monospace families, ending with a generic CSS family.
    pub monospace: Vec<String>,
    /// Body text size, in pixels.
    pub body_size: f32,
    /// Small text size, in pixels.
    pub small_size: f32,
    /// Monospace text size, in pixels.
    pub monospace_size: f32,
}

impl Fonts {
    /// The theme's families, then an emoji font and a generic CSS family
    /// for what those lack.
    pub fn of(fonts: &ThemeFonts) -> Self {
        let families = |family: &str, generic: &str| {
            [family, "Noto Emoji", generic].map(str::to_owned).to_vec()
        };
        Self {
            proportional: families(&fonts.sans, "sans-serif"),
            weight: fonts.sans_weight,
            monospace: families(&fonts.monospace, "monospace"),
            body_size: fonts.size,
            small_size: fonts.small_size,
            monospace_size: fonts.monospace_size,
        }
    }
}

/// An sRGB color with alpha, formatted as `#rrggbb` or `#rrggbbaa`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgba {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha; 255 is opaque.
    pub a: u8,
}

impl Rgba {
    /// Returns this color with a different alpha.
    pub fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Formats as `rgba(r, g, b, a)`, which Qt and GTK 3 accept.
    pub fn css_rgba(self) -> String {
        format!(
            "rgba({}, {}, {}, {})",
            self.r,
            self.g,
            self.b,
            f32::from(self.a) / 255.0
        )
    }
}

impl From<Color> for Rgba {
    fn from(c: Color) -> Self {
        let [r, g, b, a] = c.to_array();
        Self { r, g, b, a }
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)?;
        if self.a != 255 {
            write!(f, "{:02x}", self.a)?;
        }
        Ok(())
    }
}
