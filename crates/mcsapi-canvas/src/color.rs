//! Colours as they are painted.

use mcsapi_nearest::Nearest;

/// Red, green and blue, already multiplied by the alpha that comes last.
/// Everything is mixed in gamma space, as the web does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color32([u8; 4]);

impl Color32 {
    /// Nothing.
    pub const TRANSPARENT: Self = Self([0; 4]);
    /// Black.
    pub const BLACK: Self = Self::from_gray(0);
    /// White; as a picture's tint, the picture as it is.
    pub const WHITE: Self = Self::from_gray(255);

    /// An opaque colour.
    #[must_use]
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }

    /// An opaque grey.
    #[must_use]
    pub const fn from_gray(level: u8) -> Self {
        Self::from_rgb(level, level, level)
    }

    /// Black that covers this much.
    #[must_use]
    pub const fn from_black_alpha(alpha: u8) -> Self {
        Self([0, 0, 0, alpha])
    }

    /// White that covers this much.
    #[must_use]
    pub const fn from_white_alpha(alpha: u8) -> Self {
        Self([alpha; 4])
    }

    /// A colour whose channels are multiplied by its alpha already.
    #[must_use]
    pub const fn from_rgba_premultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self([r, g, b, a])
    }

    /// A colour whose channels are not multiplied by its alpha.
    #[must_use]
    pub fn from_rgba_unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        let cover = |channel: u8| {
            let covered = (u32::from(channel) * u32::from(a) + 127) / 255;
            u8::try_from(covered).unwrap_or(u8::MAX)
        };
        Self([cover(r), cover(g), cover(b), a])
    }

    /// Its red.
    #[must_use]
    pub const fn r(self) -> u8 {
        self.0[0]
    }

    /// Its green.
    #[must_use]
    pub const fn g(self) -> u8 {
        self.0[1]
    }

    /// Its blue.
    #[must_use]
    pub const fn b(self) -> u8 {
        self.0[2]
    }

    /// How much it covers.
    #[must_use]
    pub const fn a(self) -> u8 {
        self.0[3]
    }

    /// All four channels, multiplied by the alpha.
    #[must_use]
    pub const fn to_array(self) -> [u8; 4] {
        self.0
    }

    /// All four channels, not multiplied by the alpha.
    #[must_use]
    pub fn to_srgba_unmultiplied(self) -> [u8; 4] {
        let [r, g, b, a] = self.0;
        if a == 0 || a == 255 {
            return self.0;
        }
        let scale = 255.0 / f32::from(a);
        let clear = |channel: u8| (f32::from(channel) * scale + 0.5).nearest();
        [clear(r), clear(g), clear(b), a]
    }

    /// The same colour, covering everything.
    #[must_use]
    pub fn to_opaque(self) -> Self {
        let [r, g, b, _] = self.to_srgba_unmultiplied();
        Self::from_rgb(r, g, b)
    }

    /// `factor` times as strong.
    #[must_use]
    pub fn gamma_multiply(self, factor: f32) -> Self {
        Self(self.0.map(|c| (f32::from(c) * factor + 0.5).nearest()))
    }

    /// The colour `t` of the way to `other`.
    #[must_use]
    pub fn lerp_to_gamma(self, other: Self, t: f32) -> Self {
        let mix = |i: usize| {
            let (from, to) = (f32::from(self.0[i]), f32::from(other.0[i]));
            ((1.0 - t) * from + t * to + 0.5).nearest()
        };
        Self(std::array::from_fn(mix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_are_multiplied_by_the_alpha_and_back() {
        let half = Color32::from_rgba_unmultiplied(200, 100, 0, 128);
        assert_eq!(half.to_array(), [100, 50, 0, 128]);
        assert_eq!(half.to_srgba_unmultiplied(), [199, 100, 0, 128]);
        assert_eq!(half.to_opaque(), Color32::from_rgb(199, 100, 0));
        let clear = Color32::from_rgba_unmultiplied(9, 9, 9, 0);
        assert_eq!(clear, Color32::TRANSPARENT);
    }

    #[test]
    fn a_colour_fades_and_mixes() {
        let white = Color32::WHITE;
        assert_eq!(white.gamma_multiply(0.5), Color32::from_white_alpha(128));
        assert_eq!(white.gamma_multiply(2.0), white);
        let grey = white.lerp_to_gamma(Color32::BLACK, 0.6);
        assert_eq!(grey, Color32::from_gray(102));
    }
}
