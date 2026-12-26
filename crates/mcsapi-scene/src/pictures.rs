//! The screen copied into a texture for the chrome.

use mcsapi_canvas::TextureId;
use mcsapi_nearest::Nearest;

use crate::{paint::Painter, textures::Textures};

/// The texture behind [`WindowPictures`](mcsapi_shell::WindowPictures), which the
/// painter holds until [`Painter::free`].
pub struct Pictures {
    texture: glow::Texture,
    /// What the chrome paints it by.
    pub id: TextureId,
    /// In pixels; a resize makes a new texture under the same ID.
    size: [u32; 2],
}

/// Copies the bound framebuffer into `pictures`, making the texture first
/// when there is none of the screen's size.
/// # Errors
/// When the context cannot make the texture.
pub fn copy_windows(
    gl: &glow::Context,
    painter: &mut Painter,
    pictures: &mut Option<Pictures>,
    screen: [u32; 2],
) -> std::result::Result<(), String> {
    use glow::HasContext as _;
    let [w, h] = screen.map(Nearest::nearest);
    // SAFETY: the frame's context is current with its framebuffer bound;
    // the texture is made on that context.
    unsafe {
        if pictures.as_ref().is_none_or(|p| p.size != screen) {
            let texture = Textures(gl).empty(glow::CLAMP_TO_EDGE)?;
            // RGB, as the blur's: GLES can't copy a framebuffer without
            // alpha into an RGBA texture, and windows are opaque anyway.
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGB.cast_signed(),
                w,
                h,
                0,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            let id = pictures.take().map_or_else(TextureId::unique, |old| old.id);
            painter.keep(id, texture);
            *pictures = Some(Pictures {
                texture,
                id,
                size: screen,
            });
        }
        let texture = pictures.as_ref().map(|p| p.texture);
        gl.bind_texture(glow::TEXTURE_2D, texture);
        gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 0, 0, w, h);
        gl.bind_texture(glow::TEXTURE_2D, None);
    }
    Ok(())
}
