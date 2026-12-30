//! Smithay's renderer on a GBM device.

use std::os::fd::AsFd;

use smithay::backend::{
    allocator::{format::FormatSet, gbm::GbmDevice},
    egl::{EGLContext, EGLDisplay},
    renderer::gles::GlesRenderer,
};

/// Opens Mesa on `device`: the renderer, and the formats of the buffers it
/// can draw into.
/// # Errors
/// When EGL cannot use the device, or GL is too old for the renderer.
pub fn open<Fd: AsFd + Send + 'static>(
    device: GbmDevice<Fd>,
) -> Result<(GlesRenderer, FormatSet), Box<dyn std::error::Error>> {
    // SAFETY: Smithay's display keeps the device it is made of, and nothing
    // here ends a display behind its back.
    let display = unsafe { EGLDisplay::new(device)? };
    let context = EGLContext::new(&display)?;
    let formats = context.dmabuf_render_formats().clone();
    // SAFETY: the context is new, so no other thread uses it.
    let renderer = unsafe { GlesRenderer::new(context)? };
    Ok((renderer, formats))
}
