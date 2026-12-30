//! Drawing into the textures of Smithay's renderer.

use std::num::NonZeroU32;

use glow::HasContext as _;
use smithay::{
    backend::renderer::gles::{GlesError, GlesRenderer, GlesTexture, ffi},
    utils::{Buffer, Physical, Rectangle},
};

use crate::Current;

impl Current<'_> {
    /// Copies `area` of what is drawn into, counted from the bottom left,
    /// into `texture` with its top row first, as a dma-buf's rows run. What
    /// is bound and enabled stays as it was. Whether it could.
    #[must_use]
    pub fn copy_top_first(&self, texture: &GlesTexture, area: Rectangle<i32, Physical>) -> bool {
        let (Ok(gl), Some(id)) = (self.gl(), NonZeroU32::new(texture.tex_id())) else {
            return false;
        };
        let (at, size) = (area.loc, area.size);
        let (Some(right), Some(top)) = (at.x.checked_add(size.w), at.y.checked_add(size.h)) else {
            return false;
        };
        let name = Some(glow::NativeTexture(id));
        // SAFETY: the context is current. GL checks the areas and the
        // texture, and refuses what it cannot copy.
        unsafe {
            let frame = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            let scissor = gl.is_enabled(glow::SCISSOR_TEST);
            let Ok(own) = gl.create_framebuffer() else {
                return false;
            };
            let (target, color) = (glow::DRAW_FRAMEBUFFER, glow::COLOR_ATTACHMENT0);
            gl.bind_framebuffer(target, Some(own));
            gl.framebuffer_texture_2d(target, color, glow::TEXTURE_2D, name, 0);
            let complete = gl.check_framebuffer_status(target) == glow::FRAMEBUFFER_COMPLETE;
            if complete {
                // A scissor the frame left set would cut the copy short.
                gl.disable(glow::SCISSOR_TEST);
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, frame);
                let (all, exact) = (glow::COLOR_BUFFER_BIT, glow::NEAREST);
                gl.blit_framebuffer(at.x, at.y, right, top, 0, size.h, size.w, 0, all, exact);
                if scissor {
                    gl.enable(glow::SCISSOR_TEST);
                }
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, frame);
            gl.delete_framebuffer(own);
            complete
        }
    }
}

/// Writes `rgba`, the pixels of `area` alone, into `texture` of `renderer`.
/// Smithay's `update_memory` wants the whole picture's.
/// # Errors
/// When there are fewer than four bytes for each pixel, or the context cannot
/// be made current.
pub fn write_part(
    renderer: &mut GlesRenderer,
    texture: &GlesTexture,
    area: Rectangle<i32, Buffer>,
    rgba: &[u8],
) -> Result<(), GlesError> {
    let (at, size) = (area.loc, area.size);
    let sides = usize::try_from(size.w)
        .ok()
        .zip(usize::try_from(size.h).ok());
    let needs = sides.and_then(|(w, h)| w.checked_mul(h)?.checked_mul(4));
    if needs.is_none_or(|needs| rgba.len() < needs) {
        return Err(GlesError::UnexpectedSize);
    }
    let (target, format, kind) = (ffi::TEXTURE_2D, ffi::RGBA, ffi::UNSIGNED_BYTE);
    let from = rgba.as_ptr().cast();
    // SAFETY: `with_context` made the context current, and `rgba` has all the
    // bytes GL reads, without gaps, as Smithay puts the unpack settings back
    // after its uploads. GL checks the area against the texture.
    renderer.with_context(|gl| unsafe {
        gl.BindTexture(target, texture.tex_id());
        gl.TexSubImage2D(target, 0, at.x, at.y, size.w, size.h, format, kind, from);
        gl.BindTexture(target, 0);
    })
}
