//! Sizes the egui components have and the GPUI ones copy.

use gpui::{Pixels, px};

/// The measures of a text field.
pub(crate) struct Metrics;

impl Metrics {
    /// One line of text: egui's row height for a 14 px font.
    pub(crate) const LINE: f32 = 17.0;

    /// One line of text in a font of `size` px: 1.21 times it, as egui.
    pub(crate) fn line(size: f32) -> Pixels {
        px((size * 1.21).round())
    }

    /// The font size of the text shown in a field: egui sets a field's hint
    /// in its body style, 13 px, whatever size is typed in.
    pub(crate) fn text(size: Pixels, hint: bool) -> Pixels {
        if hint { px(13.0) } else { size }
    }
}
