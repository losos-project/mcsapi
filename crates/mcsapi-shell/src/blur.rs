//! The areas under translucent chrome the shell wants blurred.

use mcsapi::Geometry;

/// A screen area whose backdrop is blurred before the chrome is painted.
///
/// Paint the panel itself in [`Shell::chrome`](crate::Shell::chrome) with a translucent fill; the
/// fill's alpha sets how much of the blurred backdrop shows through.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Blur {
    /// Area in logical, output-relative coordinates.
    pub area: Geometry,
    /// Corner radius, matching the panel's rounded corners.
    pub corner_radius: u8,
    /// Blur strength from 1 (slight) to 10 (heavy); 0 draws nothing.
    pub strength: u8,
}
