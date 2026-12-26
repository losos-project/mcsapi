//! The surface under what a theme draws over a panel.

use gpui::Hsla;

use super::ThemeColors;

impl ThemeColors {
    #[must_use]
    pub fn surface_overlay_background(&self) -> Hsla {
        if self.background.a >= 1.0 || self.surface_background.a >= 1.0 {
            self.background.blend(self.surface_background)
        } else {
            self.panel_overlay_background
        }
    }
}
