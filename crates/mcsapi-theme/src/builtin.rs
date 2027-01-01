//! The themes built into this crate.

use crate::{Color, Density, Fonts, Icons, Palette, Scheme, Theme};

impl Theme {
    /// IDs of the themes built into this crate, for [`Theme::builtin`].
    pub const BUILTIN: [&str; 3] = ["derisk-dark", "derisk-light", "derisk-high-contrast"];

    /// The default dark theme, the LosOS web interface's colors: a
    /// near-black navy page, slightly lighter cards with a low-contrast
    /// border, slate text and a teal accent. Desktop and web look alike
    /// because both start from these values.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            name: "Derisk Dark".to_owned(),
            scheme: Scheme::Dark,
            palette: Palette {
                background: Color::rgb(10, 14, 18),
                // Chosen so cards, half way to it, land on the web
                // interface's #141b22.
                surface: Color::rgb(30, 40, 50),
                foreground: Color::rgb(226, 232, 240),
                border: Color::rgb(33, 44, 54),
                accent: Color::rgb(72, 179, 192),
                destructive: Color::rgb(220, 38, 38),
            },
            fonts: Fonts::default(),
            icons: Icons::default(),
            radius: 6,
            density: Density::default(),
        }
    }

    /// The default light theme, with the same accent darkened for contrast.
    #[must_use]
    pub fn light() -> Self {
        Self {
            name: "Derisk Light".to_owned(),
            scheme: Scheme::Light,
            palette: Palette {
                background: Color::rgb(248, 250, 252),
                surface: Color::rgb(226, 232, 240),
                foreground: Color::rgb(15, 23, 42),
                // The border the old derivation drew, half way from the
                // surface to slate-400, now that borders are drawn as chosen.
                border: Color::rgb(187, 198, 212),
                accent: Color::rgb(72, 179, 192),
                destructive: Color::rgb(220, 38, 38),
            },
            // Papirus's and Phinger's variants drawn for light backgrounds.
            icons: Icons {
                theme: "Papirus".to_owned(),
                cursor: "phinger-cursors-dark".to_owned(),
                ..Icons::default()
            },
            ..Self::dark()
        }
        .with_accent(Color::rgb(72, 179, 192))
    }

    /// Black and white with a yellow accent, for low vision.
    #[must_use]
    pub fn high_contrast() -> Self {
        Self {
            name: "Derisk High Contrast".to_owned(),
            scheme: Scheme::Dark,
            palette: Palette {
                background: Color::BLACK,
                surface: Color::rgb(26, 26, 26),
                foreground: Color::WHITE,
                border: Color::WHITE,
                accent: Color::rgb(255, 214, 0),
                destructive: Color::rgb(255, 92, 92),
            },
            ..Self::dark()
        }
    }

    /// One of the built-in themes by ID (see [`Theme::BUILTIN`]).
    #[must_use]
    pub fn builtin(id: &str) -> Option<Self> {
        match id {
            "derisk-dark" => Some(Self::dark()),
            "derisk-light" => Some(Self::light()),
            "derisk-high-contrast" => Some(Self::high_contrast()),
            _ => None,
        }
    }
}
