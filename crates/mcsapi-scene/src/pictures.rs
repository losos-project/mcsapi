//! The screen copied into a texture for the chrome.

use mcsapi_canvas::TextureId;
use mcsapi_gl::{Current, Edge, Error, Texture};
use mcsapi_nearest::Nearest;
use smithay::utils::Rectangle;

use crate::paint::Painter;

/// The texture behind [`WindowPictures`](mcsapi_shell::WindowPictures), which the
/// painter holds until [`Painter::free`].
pub struct Pictures {
    texture: Texture,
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
    gl: &Current<'_>,
    painter: &mut Painter,
    pictures: &mut Option<Pictures>,
    screen: [u32; 2],
) -> Result<(), Error> {
    let texture = match pictures {
        Some(Pictures { texture, size, .. }) if *size == screen => *texture,
        old => {
            // Without alpha, as the blur's: GLES can't copy a framebuffer
            // without alpha into an RGBA texture, and windows are opaque
            // anyway.
            let texture = Texture::opaque(gl, screen, Edge::Clamp)?;
            let id = old.take().map_or_else(TextureId::unique, |old| old.id);
            painter.keep(gl, id, texture);
            *old = Some(Pictures {
                texture,
                id,
                size: screen,
            });
            texture
        }
    };
    let [w, h] = screen.map(Nearest::nearest);
    gl.copy_into(texture, Rectangle::from_size((w, h).into()));
    Ok(())
}
