//! Sizes the components share.

use gpui::Pixels;

use crate::Measure;

/// The measures of a text field.
pub(crate) struct Metrics;

impl Metrics {
    /// One line of text written as `size` px: 1.21 times the letters.
    pub(crate) fn line(size: f32) -> Pixels {
        (Measure::text(size) * 1.21).round()
    }

    /// The font size of the text shown in a field: a hint is
    /// 13 px, whatever size is typed in.
    pub(crate) fn text(size: Pixels, hint: bool) -> Pixels {
        if hint { Measure::text(13.0) } else { size }
    }
}
