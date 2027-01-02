//! Smithay's renderer on a graphics card, or on the processor.

#[cfg(feature = "gbm")]
use std::os::fd::AsFd;

#[cfg(feature = "gbm")]
use smithay::backend::allocator::{format::FormatSet, gbm::GbmDevice};
use smithay::backend::{
    egl::{EGLContext, EGLDevice, EGLDisplay},
    renderer::gles::GlesRenderer,
};

/// Opens Mesa on `device`: the renderer, and the formats of the buffers it
/// can draw into.
/// # Errors
/// When EGL cannot use the device, or GL is too old for the renderer.
#[cfg(feature = "gbm")]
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

/// Mesa's llvmpipe, which draws on the processor.
#[derive(Clone, Copy, Debug)]
pub struct Llvmpipe;

impl Llvmpipe {
    /// Opens it beside whatever else this process draws with. It shows
    /// nothing by itself.
    /// # Errors
    /// When EGL has no such device, or GL is too old for the renderer.
    pub fn open() -> Result<GlesRenderer, Box<dyn std::error::Error>> {
        let device = EGLDevice::enumerate()?
            .find(EGLDevice::is_software)
            .ok_or("EGL has no device that draws on the processor")?;
        // SAFETY: as in `open`.
        let display = unsafe { EGLDisplay::new(device)? };
        let context = EGLContext::new(&display)?;
        // SAFETY: the context is new, so no other thread uses it.
        Ok(unsafe { GlesRenderer::new(context)? })
    }
}
