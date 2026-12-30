//! The textures the filter halves and doubles a region through.

use mcsapi_gl::{Current, Edge, Error, Texture};
use mcsapi_nearest::Nearest;

use super::{
    Blurrer,
    region::{GlRect, MAX_PASSES},
};

/// The lower-left corner of each level's texture, where a region is halved
/// and doubled.
#[derive(Clone, Copy, Debug)]
pub(super) struct Corner {
    /// The size of the screen, which level 0's texture has too.
    pub screen: [u32; 2],
    /// What is sampled for the region.
    pub sample: GlRect,
}

/// Where a program reads a level, in the coordinates of its texture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Taps {
    /// How much of the texture is used.
    pub scale: [f32; 2],
    /// Half a pixel.
    pub half: [f32; 2],
    /// The middle of the last pixel used.
    pub max: [f32; 2],
}

impl Corner {
    /// How many pixels it is wide and high at `level`.
    pub fn pixels(self, level: u32) -> [i32; 2] {
        [self.sample.w, self.sample.h].map(|side| (side >> level).max(1))
    }

    /// Where a program reads `level`.
    pub fn taps(self, level: u32) -> Taps {
        let texture = self.screen.map(|side| (side >> level).max(1));
        let [texture_w, texture_h]: [f32; 2] = texture.map(Nearest::nearest);
        let [w, h]: [f32; 2] = self.pixels(level).map(Nearest::nearest);
        let scale = [w / texture_w, h / texture_h];
        let half = [0.5 / texture_w, 0.5 / texture_h];
        let max = [scale[0] - half[0], scale[1] - half[1]];
        Taps { scale, half, max }
    }
}

impl Blurrer {
    /// Makes the textures again when the screen has another size.
    pub(super) fn ensure_levels(
        &mut self,
        gl: &Current<'_>,
        screen: [u32; 2],
    ) -> Result<(), Error> {
        if self.size == screen && !self.levels.is_empty() {
            return Ok(());
        }
        for texture in self.levels.drain(..) {
            texture.delete(gl);
        }
        for level in 0..=MAX_PASSES {
            let size = screen.map(|side| (side >> level).max(1));
            self.levels.push(Texture::opaque(gl, size, Edge::Clamp)?);
        }
        self.size = screen;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_read_up_to_the_last_pixel_used() {
        let sample = GlRect {
            x: 0,
            y: 760,
            w: 44,
            h: 40,
        };
        let corner = Corner {
            screen: [1280, 800],
            sample,
        };
        assert_eq!(corner.pixels(1), [sample.w / 2, sample.h / 2]);
        let taps = corner.taps(1);
        assert_eq!(
            taps.half.map(f32::to_bits),
            [0.5 / 640.0, 0.5 / 400.0].map(f32::to_bits)
        );
    }
}
