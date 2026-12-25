//! How One Dark highlights code and shows a file's state.

use gpui::{FontStyle, FontWeight, HighlightStyle};

use super::OneDark;
use crate::{StatusColors, SyntaxTheme};

impl OneDark {
    /// The colours of each status.
    pub(super) fn status(&self) -> StatusColors {
        let Self {
            blue,
            gray,
            green,
            red,
            yellow,
            ..
        } = *self;
        StatusColors {
            conflict: yellow,
            conflict_background: yellow,
            conflict_border: yellow,
            created: green,
            created_background: green,
            created_border: green,
            deleted: red,
            deleted_background: red,
            deleted_border: red,
            error: red,
            error_background: red,
            error_border: red,
            hidden: gray,
            hidden_background: gray,
            hidden_border: gray,
            hint: blue,
            hint_background: blue,
            hint_border: blue,
            ignored: gray,
            ignored_background: gray,
            ignored_border: gray,
            info: blue,
            info_background: blue,
            info_border: blue,
            modified: yellow,
            modified_background: yellow,
            modified_border: yellow,
            predictive: gray,
            predictive_background: gray,
            predictive_border: gray,
            renamed: blue,
            renamed_background: blue,
            renamed_border: blue,
            success: green,
            success_background: green,
            success_border: green,
            unreachable: gray,
            unreachable_background: gray,
            unreachable_border: gray,
            warning: yellow,
            warning_background: yellow,
            warning_border: yellow,
        }
    }

    /// The colours of each kind of token.
    pub(super) fn syntax(&self) -> SyntaxTheme {
        let Self {
            blue,
            gray,
            green,
            orange,
            purple,
            red,
            teal,
            yellow,
            ..
        } = *self;
        SyntaxTheme::new(vec![
            ("attribute".into(), purple.into()),
            ("boolean".into(), orange.into()),
            ("comment".into(), gray.into()),
            ("comment.doc".into(), gray.into()),
            ("constant".into(), yellow.into()),
            ("constructor".into(), blue.into()),
            ("embedded".into(), HighlightStyle::default()),
            (
                "emphasis".into(),
                HighlightStyle {
                    font_style: Some(FontStyle::Italic),
                    ..HighlightStyle::default()
                },
            ),
            (
                "emphasis.strong".into(),
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    ..HighlightStyle::default()
                },
            ),
            ("enum".into(), teal.into()),
            ("function".into(), blue.into()),
            ("function.method".into(), blue.into()),
            ("function.definition".into(), blue.into()),
            ("hint".into(), blue.into()),
            ("keyword".into(), purple.into()),
            ("label".into(), HighlightStyle::default()),
            ("link_text".into(), blue.into()),
            (
                "link_uri".into(),
                HighlightStyle {
                    color: Some(teal),
                    font_style: Some(FontStyle::Italic),
                    ..HighlightStyle::default()
                },
            ),
            ("number".into(), orange.into()),
            ("operator".into(), HighlightStyle::default()),
            ("predictive".into(), HighlightStyle::default()),
            ("preproc".into(), purple.into()),
            ("primary".into(), HighlightStyle::default()),
            ("property".into(), red.into()),
            ("punctuation".into(), HighlightStyle::default()),
            ("punctuation.bracket".into(), HighlightStyle::default()),
            ("punctuation.delimiter".into(), HighlightStyle::default()),
            ("punctuation.list_marker".into(), HighlightStyle::default()),
            ("punctuation.special".into(), HighlightStyle::default()),
            ("string".into(), green.into()),
            ("string.escape".into(), HighlightStyle::default()),
            ("string.regex".into(), red.into()),
            ("string.special".into(), HighlightStyle::default()),
            ("string.special.symbol".into(), HighlightStyle::default()),
            ("tag".into(), HighlightStyle::default()),
            ("text.literal".into(), HighlightStyle::default()),
            ("title".into(), HighlightStyle::default()),
            ("type".into(), teal.into()),
            ("variable".into(), HighlightStyle::default()),
            ("variable.special".into(), red.into()),
            ("variant".into(), HighlightStyle::default()),
            ("diff.plus".into(), green.into()),
            ("diff.minus".into(), red.into()),
        ])
    }
}
