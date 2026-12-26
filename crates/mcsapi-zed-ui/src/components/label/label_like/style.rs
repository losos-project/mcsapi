//! The style methods of [`LabelLike`].

use gpui::{FontWeight, StyleRefinement};

use super::{LabelCommon, LabelLike, LabelSize, LineHeightStyle, Truncation};
use crate::prelude::*;

// Style methods.
impl LabelLike {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }

    gpui::margin_style_methods!({
        visibility: pub
    });

    /// Truncates overflowing text with an ellipsis (`…`) at the start if needed.
    #[must_use]
    pub fn truncate_start(self) -> Self {
        self.truncated(Truncation::Start)
    }

    /// Truncates overflowing text with an ellipsis (`…`) in the middle if needed.
    /// Preserves the start and end of the text. Useful for filenames.
    #[must_use]
    pub fn truncate_middle(self) -> Self {
        self.truncated(Truncation::Middle)
    }

    fn truncated(mut self, truncation: Truncation) -> Self {
        self.truncation = self.truncation.max(Some(truncation));
        self
    }

    /// Wraps the text and truncates it with an ellipsis (`…`) at the end of
    /// the last visible line if it exceeds the given number of lines.
    #[must_use]
    pub fn line_clamp(mut self, lines: usize) -> Self {
        // `line_clamp` alone hard-cuts the text; the ellipsis on the last
        // visible line is only rendered when a text overflow style is set.
        self.base = self.base.line_clamp(lines).text_ellipsis();
        self
    }
}

impl LabelCommon for LabelLike {
    fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    fn line_height_style(mut self, line_height_style: LineHeightStyle) -> Self {
        self.line_height_style = line_height_style;
        self
    }

    fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    fn strikethrough(mut self) -> Self {
        self.glyphs.strikethrough = true;
        self
    }

    fn italic(mut self) -> Self {
        self.glyphs.italic = true;
        self
    }

    fn underline(mut self) -> Self {
        self.glyphs.underline = true;
        self
    }

    fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = Some(alpha);
        self
    }

    /// Truncates overflowing text with an ellipsis (`…`) at the end if needed.
    fn truncate(self) -> Self {
        self.truncated(Truncation::End)
    }

    fn single_line(mut self) -> Self {
        self.single_line = true;
        self
    }

    fn buffer_font(mut self, cx: &App) -> Self {
        let font = theme::theme_settings(cx).buffer_font(cx).clone();
        self.weight = Some(font.weight);
        self.base = self.base.font(font);
        self
    }

    fn inline_code(mut self, cx: &App) -> Self {
        self.base = self
            .base
            .font(theme::theme_settings(cx).buffer_font(cx).clone())
            .bg(cx.theme().colors().element_background)
            .rounded_sm()
            .px_0p5();
        self
    }
}
