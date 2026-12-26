//! What every label can be told: its size, line height and other text styles.

use gpui::{FontWeight, Rems};

use crate::prelude::*;

/// Sets the size of a label
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum LabelSize {
    /// The default size of a label.
    #[default]
    Default,
    /// The large size of a label.
    Large,
    /// The small size of a label.
    Small,
    /// The extra small size of a label.
    XSmall,
    /// An arbitrary custom size specified in rems.
    Custom(Rems),
}

/// Sets the line height of a label
#[derive(Default, PartialEq, Copy, Clone)]
pub enum LineHeightStyle {
    /// The default line height style of a label,
    /// set by either the UI's default line height,
    /// or the developer's default buffer line height.
    #[default]
    TextLabel,
    /// Sets the line height to 1.
    UiLabel,
}

/// A common set of traits all labels must implement.
pub trait LabelCommon {
    /// Sets the size of the label using a [`LabelSize`].
    #[must_use]
    fn size(self, size: LabelSize) -> Self;

    /// Sets the font weight of the label.
    #[must_use]
    fn weight(self, weight: FontWeight) -> Self;

    /// Sets the line height style of the label using a [`LineHeightStyle`].
    #[must_use]
    fn line_height_style(self, line_height_style: LineHeightStyle) -> Self;

    /// Sets the color of the label using a [`Color`].
    #[must_use]
    fn color(self, color: Color) -> Self;

    /// Sets the strikethrough property of the label.
    #[must_use]
    fn strikethrough(self) -> Self;

    /// Sets the italic property of the label.
    #[must_use]
    fn italic(self) -> Self;

    /// Sets the underline property of the label
    #[must_use]
    fn underline(self) -> Self;

    /// Sets the alpha property of the label, overwriting the alpha value of the color.
    #[must_use]
    fn alpha(self, alpha: f32) -> Self;

    /// Truncates overflowing text with an ellipsis (`…`) at the end if needed.
    #[must_use]
    fn truncate(self) -> Self;

    /// Sets the label to render as a single line.
    #[must_use]
    fn single_line(self) -> Self;

    /// Sets the font to the buffer's
    #[must_use]
    fn buffer_font(self, cx: &App) -> Self;

    /// Styles the label to look like inline code.
    #[must_use]
    fn inline_code(self, cx: &App) -> Self;
}
