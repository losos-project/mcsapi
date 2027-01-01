//! The theming engine for mcsapi desktops such as derisk.
//!
//! A [`Theme`] is the one description of how the desktop looks: a light or
//! dark [`Scheme`], five shell colors plus a destructive one ([`Palette`]),
//! [`Fonts`], [`Icons`], a corner radius and a [`Density`]. Everything that draws reads it,
//! whatever toolkit it uses:
//!
//! - GPUI components derive their colors from [`Theme::tokens`],
//!   shadcn/ui-style roles such as `primary` and `muted`;
//! - `x2mcsapi` turns it into CSS, GTK and Qt style sheets;
//! - [`export`] turns it into what other consumers already read: the
//!   freedesktop appearance settings (`org.freedesktop.appearance`), GTK's
//!   `settings.ini`, cursor variables, Android resources for the Android
//!   translation layer, and JSON for anything else.
//!
//! This crate depends only on the derives behind its error types
//! (`thiserror`, and `miette` without its terminal renderer), so a process
//! that never draws (a portal backend, a theme bridge) can read themes
//! without linking a toolkit.
//!
//! Themes are plain text files, a small subset of TOML (see [`mod@file`]), and can
//! inherit from another theme so a variant only lists what it changes:
//!
//! ```
//! use mcsapi_theme::{Color, Scheme, Theme};
//!
//! let parsed = Theme::parse(
//!     r##"
//!     name = "Dusk"
//!     inherits = "derisk-dark"
//!
//!     [colors]
//!     accent = "#38bdf8"
//!     "##,
//!     |id| Theme::builtin(id),
//! )
//! .unwrap();
//! let dusk = parsed.theme;
//! assert_eq!(dusk.scheme, Scheme::Dark);
//! assert_eq!(dusk.tokens().primary, Color::rgb(0x38, 0xbd, 0xf8));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod builtin;
mod color;
mod density;
pub mod export;
pub mod file;
mod fonts_icons;
mod han;
mod library;
mod palette;

pub use color::{Color, ParseColorError};
pub use density::Density;
pub use file::{ParseError, Parsed, Warning};
pub use fonts_icons::{Fonts, Icons};
pub use han::HanShapes;
pub use library::{Library, LoadError};
pub use palette::{Palette, Scheme, Tokens};

/// A complete theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Human-readable name.
    pub name: String,
    /// Light or dark; foreign toolkits pick their own light or dark base
    /// from this.
    pub scheme: Scheme,
    /// The chosen colors.
    pub palette: Palette,
    /// Font families and sizes.
    pub fonts: Fonts,
    /// Icon and cursor themes.
    pub icons: Icons,
    /// Corner radius of controls in logical pixels; cards use two more.
    pub radius: u8,
    /// How close together everything is. It follows the touchscreen, not the
    /// theme file: see [`Theme::compact`].
    pub density: Density,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Built-in accent colors, by the name settings store them under.
///
/// They are tuned for dark backgrounds; [`Theme::with_accent`] darkens them
/// where a light theme needs it.
pub const ACCENTS: [(&str, Color); 6] = [
    // The LosOS web interface's accent, and the default theme's.
    ("teal", Color::rgb(72, 179, 192)),
    ("lime", Color::rgb(163, 230, 53)),
    ("sky", Color::rgb(56, 189, 248)),
    ("violet", Color::rgb(167, 139, 250)),
    ("rose", Color::rgb(251, 113, 133)),
    ("amber", Color::rgb(251, 191, 36)),
];

/// Looks up one of [`ACCENTS`] by name.
#[must_use]
pub fn accent(name: &str) -> Option<Color> {
    ACCENTS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// Contrast an accent needs against the background: WCAG 2's minimum for
/// controls and focus indicators (success criterion 1.4.11).
const ACCENT_CONTRAST: f32 = 3.0;

impl Theme {
    /// This theme with `accent` as its accent color, moved toward black or
    /// white just far enough to keep 3:1 contrast against the background.
    #[must_use]
    pub fn with_accent(mut self, accent: Color) -> Self {
        self.palette.accent = accent.legible_on(self.palette.background, ACCENT_CONTRAST);
        self
    }

    /// The semantic colors components draw with.
    #[must_use]
    pub fn tokens(&self) -> Tokens {
        Tokens::derive(&self.palette, self.radius)
    }

    /// Parses a theme file. `resolve` supplies the theme named by `inherits`,
    /// usually [`Theme::builtin`] or a [`Library`] lookup.
    ///
    /// # Errors
    /// At a line that is malformed, or a value that a known key cannot have.
    pub fn parse(
        text: &str,
        resolve: impl FnMut(&str) -> Option<Theme>,
    ) -> Result<Parsed, ParseError> {
        file::parse(text, resolve)
    }

    /// Writes this theme as a complete theme file, without `inherits`.
    #[must_use]
    pub fn to_text(&self) -> String {
        file::write(self)
    }
}
