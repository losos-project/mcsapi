//! The colours a theme chooses and the roles derived from them.

use crate::Color;

/// Light or dark.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Scheme {
    /// Dark surfaces with light text.
    #[default]
    Dark,
    /// Light surfaces with dark text.
    Light,
}

impl Scheme {
    /// `"dark"` or `"light"`, as written in theme files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// Parses `"dark"` or `"light"`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// The colors a theme chooses; everything else is derived from them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Palette {
    /// Page and panel background.
    pub background: Color,
    /// Raised surfaces: inactive controls, tracks, secondary buttons.
    pub surface: Color,
    /// Text.
    pub foreground: Color,
    /// Borders of cards, fields and inactive controls, drawn as chosen.
    pub border: Color,
    /// Highlight for active controls, the focused workspace and selections.
    pub accent: Color,
    /// Fill of destructive controls.
    pub destructive: Color,
}

/// shadcn/ui's semantic color roles, derived from a [`Palette`].
///
/// Components name colors by role instead of by hue, so a theme only chooses
/// six colors and every component, in every toolkit, follows it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Tokens {
    /// Page background.
    pub background: Color,
    /// Default text.
    pub foreground: Color,
    /// Card and popover background.
    pub card: Color,
    /// Subtle fill for secondary controls, skeletons, and tracks.
    pub muted: Color,
    /// De-emphasized text such as descriptions and placeholders.
    pub muted_foreground: Color,
    /// Fill of primary controls.
    pub primary: Color,
    /// Text on a primary fill.
    pub primary_foreground: Color,
    /// Fill of secondary controls.
    pub secondary: Color,
    /// Fill shown under hovered ghost and outline controls.
    pub hover: Color,
    /// Fill of destructive controls and the text of destructive alerts.
    pub destructive: Color,
    /// Text on a destructive fill.
    pub destructive_foreground: Color,
    /// Borders and separators.
    pub border: Color,
    /// Focus ring.
    pub ring: Color,
    /// Backdrop behind dialogs.
    pub overlay: Color,
    /// Text selection: the primary color, translucent.
    pub selection: Color,
    /// Fill of text fields, switch tracks that are off and sunken panels
    /// such as a sidebar: a step down from the card toward the page.
    pub field: Color,
    /// Corner radius of controls in logical pixels; cards use two more.
    pub radius: u8,
}

impl Tokens {
    /// Derives the roles from `palette`, with controls rounded by `radius`.
    #[must_use]
    pub fn derive(palette: &Palette, radius: u8) -> Self {
        let p = palette;
        let destructive_foreground = if p.destructive.is_light() {
            Color::rgb(69, 10, 10)
        } else {
            Color::rgb(254, 242, 242)
        };
        let card = p.background.mix(p.surface, 0.5);
        Self {
            background: p.background,
            foreground: p.foreground,
            card,
            muted: p.surface,
            // Toward the surface rather than the border: borders are drawn as
            // chosen and are often faint, which would make this unreadable.
            muted_foreground: p.foreground.mix(p.surface, 0.4),
            primary: p.accent,
            primary_foreground: p.background,
            secondary: p.surface,
            hover: p.surface.mix(p.border, 0.35),
            destructive: p.destructive,
            destructive_foreground,
            border: p.border,
            ring: p.accent,
            overlay: Color::black_alpha(160),
            selection: p.accent.with_alpha(0x55),
            field: p.background.mix(card, 0.6),
            radius,
        }
    }
}
