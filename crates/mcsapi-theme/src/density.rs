//! How much room the desktop gives a finger.

use crate::Theme;

/// How close together everything is. Sizes are written down as a finger
/// needs them, and a [`Density::Compact`] desktop makes them smaller.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Density {
    /// For a mouse or a touchpad, which hit small targets.
    Compact,
    /// For a touchscreen: every size as it is written.
    #[default]
    Roomy,
}

impl Density {
    /// The smallest height of something to press that compact sizes reach:
    /// WCAG 2.2's minimum for a target (success criterion 2.5.8).
    const TARGET: f32 = 24.0;
    /// The smallest letters compact sizes reach.
    const LETTERS: f32 = 12.0;

    /// `"compact"` or `"roomy"`, as the published theme says it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Roomy => "roomy",
        }
    }

    /// Parses `"compact"` or `"roomy"`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Compact, Self::Roomy]
            .into_iter()
            .find(|density| density.as_str() == text)
    }

    /// A gap, a margin or a padding of `pixels`, a third smaller when
    /// compact. Hairlines stay.
    #[must_use]
    pub fn space(self, pixels: f32) -> f32 {
        self.shrink(pixels, 2.0 / 3.0, 2.0)
    }

    /// Letters of `pixels`, a little smaller when compact: 14 become 13.
    #[must_use]
    pub fn text(self, pixels: f32) -> f32 {
        self.shrink(pixels, 0.92, Self::LETTERS)
    }

    /// The height of a row, a field or a button of `pixels`, about a fifth
    /// smaller when compact: 36 become 28.
    #[must_use]
    pub fn control(self, pixels: f32) -> f32 {
        self.shrink(pixels, 0.78, Self::TARGET)
    }

    /// The height of a line in a paragraph, as a multiple of its letters.
    #[must_use]
    pub fn leading(self) -> f32 {
        match self {
            Self::Compact => 1.4,
            // The golden ratio, which GPUI draws lines with otherwise.
            Self::Roomy => std::f32::consts::GOLDEN_RATIO,
        }
    }

    /// `pixels` times `by` in whole pixels when compact, but no smaller than
    /// `least`. What is smaller than that already stays as it is.
    fn shrink(self, pixels: f32, by: f32, least: f32) -> f32 {
        match self {
            Self::Compact if pixels > least => (pixels * by).round().max(least),
            Self::Compact | Self::Roomy => pixels,
        }
    }
}

impl Theme {
    /// This theme for a screen nobody touches: [`Density::Compact`], with its
    /// fonts at the sizes that go with it.
    #[must_use]
    pub fn compact(mut self) -> Self {
        if self.density == Density::Roomy {
            self.density = Density::Compact;
            let fonts = &mut self.fonts;
            for size in [
                &mut fonts.size,
                &mut fonts.small_size,
                &mut fonts.monospace_size,
            ] {
                *size = self.density.text(*size);
            }
        }
        self
    }
}
