//! The textures the filter halves and doubles a region through.

use glow::HasContext as _;

use super::{Blurrer, region::MAX_PASSES};

impl Blurrer {
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn ensure_levels(
        &mut self,
        gl: &glow::Context,
        screen: [u32; 2],
    ) -> Result<(), String> {
        if self.size == screen && !self.levels.is_empty() {
            return Ok(());
        }
        // SAFETY: the caller guarantees a current context.
        unsafe {
            for texture in self.levels.drain(..) {
                gl.delete_texture(texture);
            }
            for level in 0..=MAX_PASSES {
                let texture = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                for (param, value) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
                }
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGB as i32,
                    (screen[0] >> level).max(1) as i32,
                    (screen[1] >> level).max(1) as i32,
                    0,
                    glow::RGB,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(None),
                );
                self.levels.push(texture);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
        self.size = screen;
        Ok(())
    }
}
