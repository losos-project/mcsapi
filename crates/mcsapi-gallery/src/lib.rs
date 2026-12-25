//! A gallery of every widget mcsapi apps can use, with its variants and states.
//!
//! The library is the catalogue: each [`Specimen`] by [`Category`], and the
//! theme [`PRESETS`]. With the `gpui` feature `gpui_gallery` draws them live.
//!
//! To add a component, list it in the `SPECIMENS` slice of the matching
//! module under `src/specimens/` and give it a renderer in `gpui_gallery`.
//! The tests fail while a component `mcsapi-components-gpui` exports has none.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "gpui")]
pub mod gpui_gallery;
#[cfg(feature = "gpui")]
mod sample;
mod specimens;

use mcsapi_ui::theme::{Color, Palette, Theme};

/// The group a [`Specimen`] is listed under.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Category {
    /// Buttons, badges, toggles, and keys.
    Actions,
    /// Text inputs and selection controls.
    Forms,
    /// Cards, alerts, avatars, typography, and loading states.
    Display,
    /// Tabs, breadcrumbs, pagination, disclosure, and tables.
    Navigation,
    /// Dialogs, tooltips, and toasts.
    Overlays,
    /// Widgets the desktop shell itself draws.
    Shell,
}

impl Category {
    /// Every category, in sidebar order.
    pub const ALL: [Self; 6] = [
        Self::Actions,
        Self::Forms,
        Self::Display,
        Self::Navigation,
        Self::Overlays,
        Self::Shell,
    ];

    /// Display name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Forms => "Forms",
            Self::Display => "Display",
            Self::Navigation => "Navigation",
            Self::Overlays => "Overlays",
            Self::Shell => "Shell",
        }
    }
}

/// One widget in the gallery.
#[derive(Clone, Copy, Debug)]
pub struct Specimen {
    /// Display name, for example `"Button"`.
    pub name: &'static str,
    /// Sidebar group.
    pub category: Category,
    /// Where the design comes from, for example `"shadcn/ui"`.
    pub source: &'static str,
    /// One sentence on what the widget is for.
    pub summary: &'static str,
    /// The public Rust items this specimen demonstrates.
    pub api: &'static [&'static str],
}

impl Specimen {
    /// Whether its name, category or an API item contains `query`.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.name.to_lowercase().contains(&query)
            || self.category.name().to_lowercase().contains(&query)
            || self
                .api
                .iter()
                .any(|item| item.to_lowercase().contains(&query))
    }
}

/// Every specimen, grouped by category in sidebar order.
pub fn specimens() -> impl Iterator<Item = &'static Specimen> {
    let mut all: Vec<&'static Specimen> = specimens::ALL.iter().flat_map(|s| s.iter()).collect();
    all.sort_by_key(|specimen| specimen.category);
    all.into_iter()
}

/// The specimen called `name`, ignoring case.
#[must_use]
pub fn find(name: &str) -> Option<&'static Specimen> {
    specimens().find(|specimen| specimen.name.eq_ignore_ascii_case(name))
}

/// A theme the gallery can switch to, to check widgets against more than the
/// desktop's colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    /// Display name.
    pub name: &'static str,
    /// Its colors, or `None` for the desktop's.
    pub palette: Option<Palette>,
}

impl Preset {
    /// The default theme in the preset's colors.
    #[must_use]
    pub fn theme(&self) -> Theme {
        let theme = Theme::dark();
        Theme {
            palette: self.palette.unwrap_or(theme.palette),
            ..theme
        }
    }
}

/// The theme presets, starting with the desktop's.
pub const PRESETS: [Preset; 3] = [
    Preset {
        name: "Desktop",
        palette: None,
    },
    Preset {
        name: "Light",
        palette: Some(Palette {
            background: Color::rgb(255, 255, 255),
            surface: Color::rgb(241, 245, 249),
            foreground: Color::rgb(15, 23, 42),
            // Borders are drawn as chosen, so a faint one, like shadcn's.
            border: Color::rgb(226, 232, 240),
            accent: Color::rgb(37, 99, 235),
            destructive: Color::rgb(220, 38, 38),
        }),
    },
    Preset {
        name: "Violet",
        palette: Some(Palette {
            background: Color::rgb(24, 16, 38),
            surface: Color::rgb(44, 33, 66),
            foreground: Color::rgb(245, 243, 255),
            border: Color::rgb(61, 47, 90),
            accent: Color::rgb(196, 181, 253),
            destructive: Color::rgb(220, 38, 38),
        }),
    },
];
