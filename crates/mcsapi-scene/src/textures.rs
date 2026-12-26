//! Making and filling textures.

use glow::HasContext as _;
use mcsapi_nearest::Nearest;

/// A picture's rows, top to bottom, four premultiplied bytes to a pixel.
#[derive(Clone, Copy)]
pub struct Pixels<'a> {
    /// Width and height.
    pub size: [u32; 2],
    /// Four bytes a pixel, row by row.
    pub rgba: &'a [u8],
}

/// Makes and fills textures in a context.
pub struct Textures<'a>(pub &'a glow::Context);

impl Textures<'_> {
    /// An empty, bound texture, drawn smoothly at any size and `past` its edge.
    /// # Safety
    /// A GL context must be current.
    /// # Errors
    /// When the context cannot make a texture.
    pub unsafe fn empty(&self, past: u32) -> Result<glow::Texture, String> {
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
                gl.tex_parameter_i32(glow::TEXTURE_2D, param, value.cast_signed());
            }
            Ok(texture)
        }
    }

    /// A texture of the picture's size, filled with it.
    /// # Safety
    /// A GL context must be current.
    /// # Errors
    /// When the context cannot make a texture.
    pub unsafe fn make(&self, pixels: Pixels<'_>, past: u32) -> Result<glow::Texture, String> {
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
    pub unsafe fn fill(&self, texture: glow::Texture, pixels: Pixels<'_>, allocate: bool) {
        let gl = self.0;
        let [w, h] = pixels.size.map(Nearest::nearest);
        let data = glow::PixelUnpackData::Slice(Some(pixels.rgba));
        let (target, format, bytes) = (glow::TEXTURE_2D, glow::RGBA, glow::UNSIGNED_BYTE);
        // SAFETY: the caller guarantees a current context and its texture.
        unsafe {
            gl.bind_texture(target, Some(texture));
            if allocate {
                gl.tex_image_2d(
                    target,
                    0,
                    format.cast_signed(),
                    w,
                    h,
                    0,
                    format,
                    bytes,
                    data,
                );
            } else {
                gl.tex_sub_image_2d(target, 0, 0, 0, w, h, format, bytes, data);
            }
            gl.bind_texture(target, None);
        }
    }
}
