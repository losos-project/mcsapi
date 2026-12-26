//! The fonts and sizes an mcsapi theme gives `ui`.

use gpui::{App, Font, FontFeatures, FontStyle, FontWeight, Pixels, px};

use crate::{ThemeSettingsProvider, UiDensity};

/// Fonts and sizes for `ui` from an mcsapi theme, as Zed's theme settings
/// would supply them.
#[derive(Clone, Debug)]
pub struct McsapiThemeSettings {
    ui_font: Font,
    buffer_font: Font,
    ui_font_size: Pixels,
    buffer_font_size: Pixels,
    ui_density: UiDensity,
}

impl McsapiThemeSettings {
    /// The fonts of `fonts`, at the default density.
    #[must_use]
    pub fn new(fonts: &mcsapi_theme::Fonts) -> Self {
        let font = |family: &str, weight: f32| Font {
            family: family.to_owned().into(),
            features: FontFeatures::default(),
            fallbacks: None,
            weight: FontWeight(weight),
            style: FontStyle::default(),
        };
        Self {
            ui_font: font(&fonts.sans, f32::from(fonts.sans_weight)),
            buffer_font: font(&fonts.monospace, FontWeight::NORMAL.0),
            ui_font_size: px(fonts.size),
            buffer_font_size: px(fonts.monospace_size),
            ui_density: UiDensity::default(),
        }
    }

    /// These settings at another density.
    #[must_use]
    pub fn with_density(mut self, density: UiDensity) -> Self {
        self.ui_density = density;
        self
    }
}

impl Default for McsapiThemeSettings {
    fn default() -> Self {
        Self::new(&mcsapi_theme::Fonts::default())
    }
}

impl ThemeSettingsProvider for McsapiThemeSettings {
    fn ui_font<'a>(&'a self, _: &'a App) -> &'a Font {
        &self.ui_font
    }

    fn buffer_font<'a>(&'a self, _: &'a App) -> &'a Font {
        &self.buffer_font
    }

    fn ui_font_size(&self, _: &App) -> Pixels {
        self.ui_font_size
    }

    fn buffer_font_size(&self, _: &App) -> Pixels {
        self.buffer_font_size
    }

    fn ui_density(&self, _: &App) -> UiDensity {
        self.ui_density
    }
}
