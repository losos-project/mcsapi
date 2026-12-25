//! The colours of One Dark's elements.

use gpui::hsla;

use super::OneDark;
use crate::{PlayerColors, SystemColors, ThemeColors};

impl OneDark {
    /// The theme colours, with selections as `player` draws them.
    pub(super) fn colors(&self, player: &PlayerColors) -> ThemeColors {
        let Self {
            bg,
            editor,
            elevated_surface,
            hover,
            blue,
            red,
            ..
        } = *self;
        let transparent = SystemColors::default().transparent;

        ThemeColors {
            border: hsla(225. / 360., 13. / 100., 12. / 100., 1.),
            border_variant: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            border_focused: hsla(223. / 360., 78. / 100., 65. / 100., 1.),
            border_selected: hsla(222.6 / 360., 77.5 / 100., 65.1 / 100., 1.0),
            border_transparent: transparent,
            border_disabled: hsla(222.0 / 360., 11.6 / 100., 33.7 / 100., 1.0),
            elevated_surface_background: elevated_surface,
            surface_background: bg,
            background: bg,
            element_background: hsla(223.0 / 360., 13. / 100., 21. / 100., 1.0),
            element_hover: hover,
            element_active: hsla(220.0 / 360., 11.8 / 100., 20.0 / 100., 1.0),
            element_selected: hsla(224.0 / 360., 11.3 / 100., 26.1 / 100., 1.0),
            element_disabled: transparent,
            element_selection_background: player.local().selection.alpha(0.25),
            drop_target_background: hsla(220.0 / 360., 8.3 / 100., 21.4 / 100., 1.0),
            drop_target_border: hsla(221. / 360., 11. / 100., 86. / 100., 1.0),
            ghost_element_background: transparent,
            ghost_element_hover: hover,
            ghost_element_active: hsla(220.0 / 360., 11.8 / 100., 20.0 / 100., 1.0),
            ghost_element_selected: hsla(224.0 / 360., 11.3 / 100., 26.1 / 100., 1.0),
            ghost_element_disabled: transparent,
            text: hsla(221. / 360., 11. / 100., 86. / 100., 1.0),
            text_muted: hsla(218.0 / 360., 7. / 100., 46. / 100., 1.0),
            text_placeholder: hsla(220.0 / 360., 6.6 / 100., 44.5 / 100., 1.0),
            text_disabled: hsla(220.0 / 360., 6.6 / 100., 44.5 / 100., 1.0),
            text_accent: hsla(222.6 / 360., 77.5 / 100., 65.1 / 100., 1.0),
            icon: hsla(222.9 / 360., 9.9 / 100., 86.1 / 100., 1.0),
            icon_muted: hsla(220.0 / 360., 12.1 / 100., 66.1 / 100., 1.0),
            icon_disabled: hsla(220.0 / 360., 6.4 / 100., 45.7 / 100., 1.0),
            icon_placeholder: hsla(220.0 / 360., 6.4 / 100., 45.7 / 100., 1.0),
            icon_accent: blue,
            debugger_accent: red,
            status_bar_background: bg,
            title_bar_background: bg,
            title_bar_inactive_background: bg,
            toolbar_background: editor,
            tab_bar_background: bg,
            tab_inactive_background: bg,
            tab_active_background: editor,
            search_match_background: bg,
            search_active_match_background: bg,
            panel_background: bg,
            panel_focused_border: blue,
            panel_indent_guide: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            panel_indent_guide_hover: hsla(225. / 360., 13. / 100., 12. / 100., 1.),
            panel_indent_guide_active: hsla(225. / 360., 13. / 100., 12. / 100., 1.),
            panel_overlay_background: bg,
            panel_overlay_hover: hover,
            pane_focused_border: blue,
            pane_group_border: hsla(225. / 360., 13. / 100., 12. / 100., 1.),
            scrollbar_thumb_background: gpui::transparent_black(),
            scrollbar_thumb_hover_background: hover,
            scrollbar_thumb_active_background: hsla(225.0 / 360., 11.8 / 100., 26.7 / 100., 1.0),
            scrollbar_thumb_border: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            scrollbar_track_background: gpui::transparent_black(),
            scrollbar_track_border: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            minimap_thumb_background: hsla(225.0 / 360., 11.8 / 100., 26.7 / 100., 0.7),
            minimap_thumb_hover_background: hsla(225.0 / 360., 11.8 / 100., 26.7 / 100., 0.7),
            minimap_thumb_active_background: hsla(225.0 / 360., 11.8 / 100., 26.7 / 100., 0.7),
            minimap_thumb_border: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            ..self.editor_colors()
        }
    }
}
