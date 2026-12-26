//! The names of the theme colours that can be looked up, and the colour of each one.

use gpui::Hsla;
use strum::{AsRefStr, EnumIter};

use super::ThemeColors;

/// Writes [`ThemeColorField`] and [`ThemeColors::color`] from one list, so that
/// every name has its colour.
macro_rules! theme_color_fields {
    (|$colors:ident| $($name:ident => $color:expr,)*) => {
        #[derive(EnumIter, Debug, Clone, Copy, AsRefStr)]
        #[strum(serialize_all = "snake_case")]
        pub enum ThemeColorField {
            $($name,)*
        }

        impl ThemeColors {
            #[must_use]
            pub fn color(&self, field: ThemeColorField) -> Hsla {
                let $colors = self;
                match field {
                    $(ThemeColorField::$name => $color,)*
                }
            }
        }
    };
}

theme_color_fields! {
    |colors|
    Border => colors.border,
    BorderVariant => colors.border_variant,
    BorderFocused => colors.border_focused,
    BorderSelected => colors.border_selected,
    BorderTransparent => colors.border_transparent,
    BorderDisabled => colors.border_disabled,
    ElevatedSurfaceBackground => colors.elevated_surface_background,
    SurfaceBackground => colors.surface_background,
    Background => colors.background,
    ElementBackground => colors.element_background,
    ElementHover => colors.element_hover,
    ElementActive => colors.element_active,
    ElementSelected => colors.element_selected,
    ElementDisabled => colors.element_disabled,
    DropTargetBackground => colors.drop_target_background,
    DropTargetBorder => colors.drop_target_border,
    GhostElementBackground => colors.ghost_element_background,
    GhostElementHover => colors.ghost_element_hover,
    GhostElementActive => colors.ghost_element_active,
    GhostElementSelected => colors.ghost_element_selected,
    GhostElementDisabled => colors.ghost_element_disabled,
    Text => colors.text,
    TextMuted => colors.text_muted,
    TextPlaceholder => colors.text_placeholder,
    TextDisabled => colors.text_disabled,
    TextAccent => colors.text_accent,
    Icon => colors.icon,
    IconMuted => colors.icon_muted,
    IconDisabled => colors.icon_disabled,
    IconPlaceholder => colors.icon_placeholder,
    IconAccent => colors.icon_accent,
    StatusBarBackground => colors.status_bar_background,
    TitleBarBackground => colors.title_bar_background,
    TitleBarInactiveBackground => colors.title_bar_inactive_background,
    ToolbarBackground => colors.toolbar_background,
    TabBarBackground => colors.tab_bar_background,
    TabInactiveBackground => colors.tab_inactive_background,
    TabActiveBackground => colors.tab_active_background,
    SearchMatchBackground => colors.search_match_background,
    SearchActiveMatchBackground => colors.search_active_match_background,
    PanelBackground => colors.panel_background,
    PanelFocusedBorder => colors.panel_focused_border,
    PanelIndentGuide => colors.panel_indent_guide,
    PanelIndentGuideHover => colors.panel_indent_guide_hover,
    PanelIndentGuideActive => colors.panel_indent_guide_active,
    PanelOverlayBackground => colors.panel_overlay_background,
    PanelOverlayHover => colors.panel_overlay_hover,
    PaneFocusedBorder => colors.pane_focused_border,
    PaneGroupBorder => colors.pane_group_border,
    ScrollbarThumbBackground => colors.scrollbar_thumb_background,
    ScrollbarThumbHoverBackground => colors.scrollbar_thumb_hover_background,
    ScrollbarThumbActiveBackground => colors.scrollbar_thumb_active_background,
    ScrollbarThumbBorder => colors.scrollbar_thumb_border,
    ScrollbarTrackBackground => colors.scrollbar_track_background,
    ScrollbarTrackBorder => colors.scrollbar_track_border,
    MinimapThumbBackground => colors.minimap_thumb_background,
    MinimapThumbHoverBackground => colors.minimap_thumb_hover_background,
    MinimapThumbActiveBackground => colors.minimap_thumb_active_background,
    MinimapThumbBorder => colors.minimap_thumb_border,
    EditorForeground => colors.editor_foreground,
    EditorCodeLensForeground => colors.editor_code_lens_foreground.unwrap_or(colors.text_muted),
    EditorBackground => colors.editor_background,
    EditorGutterBackground => colors.editor_gutter_background,
    EditorSubheaderBackground => colors.editor_subheader_background,
    EditorActiveLineBackground => colors.editor_active_line_background,
    EditorHighlightedLineBackground => colors.editor_highlighted_line_background,
    EditorLineNumber => colors.editor_line_number,
    EditorActiveLineNumber => colors.editor_active_line_number,
    EditorInvisible => colors.editor_invisible,
    EditorWrapGuide => colors.editor_wrap_guide,
    EditorActiveWrapGuide => colors.editor_active_wrap_guide,
    EditorIndentGuide => colors.editor_indent_guide,
    EditorIndentGuideActive => colors.editor_indent_guide_active,
    EditorDocumentHighlightReadBackground => colors.editor_document_highlight_read_background,
    EditorDocumentHighlightWriteBackground => colors.editor_document_highlight_write_background,
    EditorDocumentHighlightBracketBackground => colors.editor_document_highlight_bracket_background,
    TerminalBackground => colors.terminal_background,
    TerminalForeground => colors.terminal_foreground,
    TerminalBrightForeground => colors.terminal_bright_foreground,
    TerminalDimForeground => colors.terminal_dim_foreground,
    TerminalAnsiBackground => colors.terminal_ansi_background,
    TerminalAnsiBlack => colors.terminal_ansi_black,
    TerminalAnsiBrightBlack => colors.terminal_ansi_bright_black,
    TerminalAnsiDimBlack => colors.terminal_ansi_dim_black,
    TerminalAnsiRed => colors.terminal_ansi_red,
    TerminalAnsiBrightRed => colors.terminal_ansi_bright_red,
    TerminalAnsiDimRed => colors.terminal_ansi_dim_red,
    TerminalAnsiGreen => colors.terminal_ansi_green,
    TerminalAnsiBrightGreen => colors.terminal_ansi_bright_green,
    TerminalAnsiDimGreen => colors.terminal_ansi_dim_green,
    TerminalAnsiYellow => colors.terminal_ansi_yellow,
    TerminalAnsiBrightYellow => colors.terminal_ansi_bright_yellow,
    TerminalAnsiDimYellow => colors.terminal_ansi_dim_yellow,
    TerminalAnsiBlue => colors.terminal_ansi_blue,
    TerminalAnsiBrightBlue => colors.terminal_ansi_bright_blue,
    TerminalAnsiDimBlue => colors.terminal_ansi_dim_blue,
    TerminalAnsiMagenta => colors.terminal_ansi_magenta,
    TerminalAnsiBrightMagenta => colors.terminal_ansi_bright_magenta,
    TerminalAnsiDimMagenta => colors.terminal_ansi_dim_magenta,
    TerminalAnsiCyan => colors.terminal_ansi_cyan,
    TerminalAnsiBrightCyan => colors.terminal_ansi_bright_cyan,
    TerminalAnsiDimCyan => colors.terminal_ansi_dim_cyan,
    TerminalAnsiWhite => colors.terminal_ansi_white,
    TerminalAnsiBrightWhite => colors.terminal_ansi_bright_white,
    TerminalAnsiDimWhite => colors.terminal_ansi_dim_white,
    LinkTextHover => colors.link_text_hover,
    VersionControlAdded => colors.version_control_added,
    VersionControlDeleted => colors.version_control_deleted,
    VersionControlModified => colors.version_control_modified,
    VersionControlRenamed => colors.version_control_renamed,
    VersionControlConflict => colors.version_control_conflict,
    VersionControlIgnored => colors.version_control_ignored,
}
