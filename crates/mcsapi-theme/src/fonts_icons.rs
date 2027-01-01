//! The fonts, icons and cursors a theme names.

/// Font families and sizes. Sizes are logical pixels.
///
/// Families are names of installed fonts, which GPUI, GTK, Qt and web content
/// resolve through fontconfig.
#[derive(Clone, Debug, PartialEq)]
pub struct Fonts {
    /// Family for interface text.
    pub sans: String,
    /// CSS weight of interface text, for example 300 for light.
    pub sans_weight: u16,
    /// Family for code and terminals.
    pub monospace: String,
    /// Body text size.
    pub size: f32,
    /// Small text size: captions, badges, descriptions.
    pub small_size: f32,
    /// Monospace text size.
    pub monospace_size: f32,
}

impl Default for Fonts {
    /// The LosOS web interface's letters: Slop Sans at its regular weight, an
    /// Inter that draws a red line under stock English phrases. derisk has
    /// the build of it that GPUI can draw. The monospace family is Hack,
    /// which the desktop's terminal draws in its Nerd Font build.
    fn default() -> Self {
        Self {
            sans: "Slop Sans".to_owned(),
            sans_weight: 400,
            monospace: "Hack".to_owned(),
            size: 14.0,
            small_size: 12.0,
            monospace_size: 12.0,
        }
    }
}

/// Icon and cursor themes, by their freedesktop theme directory names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Icons {
    /// Icon theme, a directory under `icons/` in an XDG data directory.
    pub theme: String,
    /// Cursor theme, likewise.
    pub cursor: String,
    /// Cursor size in logical pixels.
    pub cursor_size: u16,
}

impl Default for Icons {
    /// Papirus for icons, the theme derisk is designed around and the one
    /// LosOS ships; its dark variant, since the default theme is dark. Phinger
    /// for the cursor, likewise shipped by LosOS: its light variant, the
    /// white cursors that read on a dark page.
    fn default() -> Self {
        Self {
            theme: "Papirus-Dark".to_owned(),
            cursor: "phinger-cursors-light".to_owned(),
            cursor_size: 24,
        }
    }
}
