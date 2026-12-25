//! The copy from the frame being drawn into a dma-buf's texture.

use super::dmabuf::Blit;

/// Copies `rect` of the frame being drawn into `blit`'s texture, top row
/// first as a dma-buf's rows run, where GL's run from the bottom.
///
/// # Safety
///
/// The frame's context must be current, with the frame bound.
pub(super) unsafe fn blit(gl: &glow::Context, blit: &Blit, frame_height: i32) -> bool {
    use glow::HasContext as _;
    let Some(id) = std::num::NonZeroU32::new(blit.texture.tex_id()) else {
        return false;
    };
    let r = blit.rect;
    // SAFETY: the caller's context is current; everything bound or
    // enabled here is put back before returning.
    unsafe {
        let frame = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
        let scissor = gl.is_enabled(glow::SCISSOR_TEST);
        let Ok(fbo) = gl.create_framebuffer() else {
            return false;
        };
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::DRAW_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(glow::NativeTexture(id)),
            0,
        );
        let complete =
            gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        if complete {
            // A scissor the frame left set would cut the copy short.
            gl.disable(glow::SCISSOR_TEST);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, frame);
            let bottom = frame_height - r.loc.y - r.size.h;
            gl.blit_framebuffer(
                r.loc.x,
                bottom,
                r.loc.x + r.size.w,
                bottom + r.size.h,
                0,
                r.size.h,
                r.size.w,
                0,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
            if scissor {
                gl.enable(glow::SCISSOR_TEST);
            }
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, frame);
        gl.delete_framebuffer(fbo);
        complete
    }
}
