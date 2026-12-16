//! The screen copied into a texture for the chrome.

use crate::egui;

/// The texture behind [`WindowPictures`], registered with the chrome's
/// painter (which deletes it with [`egui_glow::Painter::free_texture`]).
pub(super) struct Pictures {
    texture: glow::Texture,
    /// What the chrome paints it by.
    pub(super) id: egui::TextureId,
    /// In pixels; a resize makes a new texture under the same ID.
    size: [u32; 2],
}

/// Copies the bound framebuffer into `pictures`, making the texture first
/// when there is none of the screen's size.
pub(super) fn copy_windows(
    gl: &glow::Context,
    painter: &mut egui_glow::Painter,
    pictures: &mut Option<Pictures>,
    screen: [u32; 2],
) -> std::result::Result<(), String> {
    use glow::HasContext as _;
    let [w, h] = [screen[0] as i32, screen[1] as i32];
    // SAFETY: the frame's context is current with its framebuffer bound;
    // the texture is made on that context.
    unsafe {
        if pictures.as_ref().is_none_or(|p| p.size != screen) {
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
            // RGB, as the blur's: GLES can't copy a framebuffer without
            // alpha into an RGBA texture, and windows are opaque anyway.
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGB as i32,
                w,
                h,
                0,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            let id = match pictures.take() {
                Some(old) => {
                    painter.replace_native_texture(old.id, texture);
                    old.id
                }
                None => painter.register_native_texture(texture),
            };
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
