//! What GTK 3 themes, GTK 4 themes and libadwaita call each colour.

use std::fmt::Write as _;

use crate::{Palette, Rgba, Style};

impl Style {
    /// Every named colour, as `@define-color` rules.
    pub(super) fn gtk_colors(&self) -> String {
        let p = self.palette();
        let mut css = String::new();
        let names = p.gtk_names().into_iter().chain(p.adwaita_names());
        for (name, color) in names {
            let _ = writeln!(css, "@define-color {name} {};", color.css_rgba());
        }
        css
    }
}

impl Palette {
    /// The names GTK 3 themes have had since before libadwaita.
    fn gtk_names(self) -> [(&'static str, Rgba); 14] {
        let p = self;
        [
            ("theme_bg_color", p.background),
            ("theme_fg_color", p.foreground),
            ("theme_base_color", p.field),
            ("theme_text_color", p.foreground),
            ("theme_selected_bg_color", p.primary),
            ("theme_selected_fg_color", p.primary_foreground),
            ("theme_unfocused_bg_color", p.background),
            ("theme_unfocused_fg_color", p.foreground),
            ("theme_unfocused_base_color", p.field),
            ("insensitive_bg_color", p.background),
            ("insensitive_base_color", p.field),
            ("insensitive_fg_color", p.muted_foreground),
            ("borders", p.border),
            ("unfocused_borders", p.border),
        ]
    }

    /// The names libadwaita has, and the GTK 3 themes made after it.
    fn adwaita_names(self) -> [(&'static str, Rgba); 41] {
        let p = self;
        [
            ("accent_color", p.primary),
            ("accent_bg_color", p.primary),
            ("accent_fg_color", p.primary_foreground),
            ("destructive_bg_color", p.destructive),
            ("destructive_fg_color", p.destructive_foreground),
            ("error_bg_color", p.destructive),
            ("error_fg_color", p.destructive_foreground),
            ("window_bg_color", p.background),
            ("window_fg_color", p.foreground),
            ("view_bg_color", p.field),
            ("view_fg_color", p.foreground),
            ("headerbar_bg_color", p.background),
            ("headerbar_fg_color", p.foreground),
            ("headerbar_border_color", p.border),
            ("headerbar_backdrop_color", p.background),
            ("headerbar_shade_color", p.border),
            ("headerbar_darker_shade_color", p.border),
            ("sidebar_bg_color", p.card),
            ("sidebar_fg_color", p.foreground),
            ("sidebar_backdrop_color", p.card),
            ("sidebar_shade_color", p.border),
            ("sidebar_border_color", p.border),
            ("secondary_sidebar_bg_color", p.field),
            ("secondary_sidebar_fg_color", p.foreground),
            ("secondary_sidebar_backdrop_color", p.field),
            ("secondary_sidebar_shade_color", p.border),
            ("secondary_sidebar_border_color", p.border),
            ("card_bg_color", p.card),
            ("card_fg_color", p.foreground),
            ("card_shade_color", p.border),
            ("dialog_bg_color", p.background),
            ("dialog_fg_color", p.foreground),
            ("popover_bg_color", p.card),
            ("popover_fg_color", p.foreground),
            ("popover_shade_color", p.border),
            ("thumbnail_bg_color", p.card),
            ("thumbnail_fg_color", p.foreground),
            ("panel_bg_color", p.background),
            ("panel_fg_color", p.foreground),
            ("shade_color", p.border),
            ("scrollbar_outline_color", p.background),
        ]
    }
}
