//! Making and filling textures.

use glow::HasContext as _;

/// A picture's rows, top to bottom, four premultiplied bytes to a pixel.
#[derive(Clone, Copy)]
pub(super) struct Pixels<'a> {
    pub(super) size: [u32; 2],
    pub(super) rgba: &'a [u8],
}

/// Makes and fills textures in a context.
pub(super) struct Textures<'a>(pub(super) &'a glow::Context);

impl Textures<'_> {
    /// A texture with nothing in it yet, bound, that is drawn smoothly at
    /// any size, and `past` its edge.
    ///
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn empty(&self, past: u32) -> Result<glow::Texture, String> {
        let gl = self.0;
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let texture = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            for (param, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, past),
                (glow::TEXTURE_WRAP_T, past),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
            }
            Ok(texture)
        }
    }

    /// A texture of the picture's size, filled with it.
    ///
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn make(
        &self,
        pixels: Pixels<'_>,
        past: u32,
    ) -> Result<glow::Texture, String> {
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let texture = self.empty(past)?;
            self.fill(texture, pixels, true);
            Ok(texture)
        }
    }

    /// Uploads the picture, reallocating the texture when `allocate`.
    ///
    /// # Safety
    ///
    /// A GL context must be current, and `texture` its own.
    pub(super) unsafe fn fill(&self, texture: glow::Texture, pixels: Pixels<'_>, allocate: bool) {
        let gl = self.0;
        let [w, h] = pixels.size.map(|side| side as i32);
        let data = glow::PixelUnpackData::Slice(Some(pixels.rgba));
        let (target, format, bytes) = (glow::TEXTURE_2D, glow::RGBA, glow::UNSIGNED_BYTE);
        // SAFETY: the caller guarantees a current context and its texture.
        unsafe {
            gl.bind_texture(target, Some(texture));
            if allocate {
                gl.tex_image_2d(target, 0, format as i32, w, h, 0, format, bytes, data);
            } else {
                gl.tex_sub_image_2d(target, 0, 0, 0, w, h, format, bytes, data);
            }
            gl.bind_texture(target, None);
        }
    }
}
