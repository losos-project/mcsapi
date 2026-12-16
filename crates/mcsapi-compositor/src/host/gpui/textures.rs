//! The textures GPUI frames go in.

use glow::HasContext as _;
use smithay_gpui::Frame;

/// Makes and fills the textures GPUI frames go in.
pub(super) struct Textures<'a>(pub(super) &'a glow::Context);

impl Textures<'_> {
    /// A texture of the frame's size, filled with it.
    ///
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn make(&self, frame: &Frame) -> Result<glow::Texture, String> {
        let gl = self.0;
        // SAFETY: the caller guarantees a current context.
        unsafe {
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
            self.fill(texture, frame, true);
            Ok(texture)
        }
    }

    /// Uploads the frame, reallocating the texture when `allocate`.
    ///
    /// # Safety
    ///
    /// A GL context must be current, and `texture` its own.
    pub(super) unsafe fn fill(&self, texture: glow::Texture, frame: &Frame, allocate: bool) {
        let gl = self.0;
        let [w, h] = [frame.width as i32, frame.height as i32];
        let data = glow::PixelUnpackData::Slice(Some(&frame.rgba));
        // SAFETY: the caller guarantees a current context and its texture.
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            if allocate {
                gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    w,
                    h,
                    0,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    data,
                );
            } else {
                gl.tex_sub_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    0,
                    0,
                    w,
                    h,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    data,
                );
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }
}
