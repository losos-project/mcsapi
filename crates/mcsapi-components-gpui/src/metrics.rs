//! Sizes the egui components have and the GPUI ones copy.

use gpui::{Pixels, px};

/// The measures of a text field.
pub(crate) struct Metrics;

impl Metrics {
    /// One line of text: egui's row height for a 14 px font.
    pub(crate) const LINE: f32 = 17.0;

    /// The font size of the text shown in a field: egui sets a field's hint
    /// in its body style, a point under what is typed.
    pub(crate) fn text(size: Pixels, hint: bool) -> Pixels {
        if hint { size - px(1.0) } else { size }
    }
}
