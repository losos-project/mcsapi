//! The colours of One Dark's editors, terminals, version control and Vim modes.

use gpui::hsla;

use super::{
    ADDED_COLOR, MODIFIED_COLOR, OneDark, REMOVED_COLOR, WORD_ADDED_COLOR, WORD_DELETED_COLOR,
};
use crate::{SystemColors, ThemeColors};

impl OneDark {
    /// The colours of editors, on top of the terminal's.
    pub(super) fn editor_colors(&self) -> ThemeColors {
        let Self { bg, editor, .. } = *self;

        ThemeColors {
            editor_foreground: hsla(218. / 360., 14. / 100., 71. / 100., 1.),
            editor_code_lens_foreground: None,
            editor_background: editor,
            editor_gutter_background: editor,
            editor_subheader_background: bg,
            editor_active_line_background: hsla(222.9 / 360., 13.5 / 100., 20.4 / 100., 1.0),
            editor_highlighted_line_background: hsla(207.8 / 360., 81. / 100., 66. / 100., 0.1),
            editor_debugger_active_line_background: hsla(207.8 / 360., 81. / 100., 66. / 100., 0.2),
            editor_line_number: hsla(222.0 / 360., 11.5 / 100., 34.1 / 100., 1.0),
            editor_active_line_number: hsla(216.0 / 360., 5.9 / 100., 49.6 / 100., 1.0),
            editor_hover_line_number: hsla(216.0 / 360., 5.9 / 100., 56.7 / 100., 1.0),
            editor_invisible: hsla(222.0 / 360., 11.5 / 100., 34.1 / 100., 1.0),
            editor_wrap_guide: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            editor_active_wrap_guide: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            editor_indent_guide: hsla(228. / 360., 8. / 100., 25. / 100., 1.),
            editor_indent_guide_active: hsla(225. / 360., 13. / 100., 12. / 100., 1.),
            editor_document_highlight_read_background: hsla(
                207.8 / 360.,
                81. / 100.,
                66. / 100.,
                0.2,
            ),
            editor_document_highlight_write_background: gpui::red(),
            editor_document_highlight_bracket_background: gpui::green(),
            editor_diff_hunk_added_background: ADDED_COLOR.opacity(0.12),
            editor_diff_hunk_added_hollow_background: ADDED_COLOR.opacity(0.06),
            editor_diff_hunk_added_hollow_border: ADDED_COLOR.opacity(0.36),
            editor_diff_hunk_deleted_background: REMOVED_COLOR.opacity(0.12),
            editor_diff_hunk_deleted_hollow_background: REMOVED_COLOR.opacity(0.06),
            editor_diff_hunk_deleted_hollow_border: REMOVED_COLOR.opacity(0.36),
            ..self.terminal_colors()
        }
    }

    /// The colours of terminals, on top of version control's.
    fn terminal_colors(&self) -> ThemeColors {
        ThemeColors {
            terminal_background: self.bg,
            // todo("Use one colors for terminal")
            terminal_ansi_background: crate::black().dark().step_12(),
            terminal_foreground: crate::white().dark().step_12(),
            terminal_bright_foreground: crate::white().dark().step_11(),
            terminal_dim_foreground: crate::white().dark().step_10(),
            terminal_ansi_black: crate::black().dark().step_12(),
            terminal_ansi_red: crate::red().dark().step_11(),
            terminal_ansi_green: crate::green().dark().step_11(),
            terminal_ansi_yellow: crate::yellow().dark().step_11(),
            terminal_ansi_blue: crate::blue().dark().step_11(),
            terminal_ansi_magenta: crate::violet().dark().step_11(),
            terminal_ansi_cyan: crate::cyan().dark().step_11(),
            terminal_ansi_white: crate::neutral().dark().step_12(),
            terminal_ansi_bright_black: crate::black().dark().step_11(),
            terminal_ansi_bright_red: crate::red().dark().step_10(),
            terminal_ansi_bright_green: crate::green().dark().step_10(),
            terminal_ansi_bright_yellow: crate::yellow().dark().step_10(),
            terminal_ansi_bright_blue: crate::blue().dark().step_10(),
            terminal_ansi_bright_magenta: crate::violet().dark().step_10(),
            terminal_ansi_bright_cyan: crate::cyan().dark().step_10(),
            terminal_ansi_bright_white: crate::neutral().dark().step_11(),
            terminal_ansi_dim_black: crate::black().dark().step_10(),
            terminal_ansi_dim_red: crate::red().dark().step_9(),
            terminal_ansi_dim_green: crate::green().dark().step_9(),
            terminal_ansi_dim_yellow: crate::yellow().dark().step_9(),
            terminal_ansi_dim_blue: crate::blue().dark().step_9(),
            terminal_ansi_dim_magenta: crate::violet().dark().step_9(),
            terminal_ansi_dim_cyan: crate::cyan().dark().step_9(),
            terminal_ansi_dim_white: crate::neutral().dark().step_10(),
            ..self.version_control_colors()
        }
    }

    /// The colours of links and version control, on top of Vim's.
    fn version_control_colors(&self) -> ThemeColors {
        ThemeColors {
            link_text_hover: self.blue,
            version_control_added: ADDED_COLOR,
            version_control_deleted: REMOVED_COLOR,
            version_control_modified: MODIFIED_COLOR,
            version_control_renamed: MODIFIED_COLOR,
            version_control_conflict: crate::orange().light().step_12(),
            version_control_ignored: crate::gray().light().step_12(),
            version_control_word_added: WORD_ADDED_COLOR,
            version_control_word_deleted: WORD_DELETED_COLOR,
            version_control_conflict_marker_ours: crate::green().light().step_12().alpha(0.5),
            version_control_conflict_marker_theirs: crate::blue().light().step_12().alpha(0.5),
            ..self.vim_colors()
        }
    }

    /// The colours of Vim's modes. What no part names stays transparent.
    fn vim_colors(&self) -> ThemeColors {
        let transparent = SystemColors::default().transparent;

        ThemeColors {
            vim_normal_background: transparent,
            vim_insert_background: transparent,
            vim_replace_background: transparent,
            vim_visual_background: transparent,
            vim_visual_line_background: transparent,
            vim_visual_block_background: transparent,
            vim_yank_background: hsla(207.8 / 360., 81. / 100., 66. / 100., 0.2),
            vim_helix_jump_label_foreground: self.red,
            vim_helix_normal_background: transparent,
            vim_helix_select_background: transparent,
            vim_normal_foreground: transparent,
            vim_insert_foreground: transparent,
            vim_replace_foreground: transparent,
            vim_visual_foreground: transparent,
            vim_visual_line_foreground: transparent,
            vim_visual_block_foreground: transparent,
            vim_helix_normal_foreground: transparent,
            vim_helix_select_foreground: transparent,
            ..ThemeColors::default()
        }
    }
}
