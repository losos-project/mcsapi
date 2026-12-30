//! Mesa on the GPU or the processor: the choice, and what it opened.

use smithay::backend::{
    allocator::{format::FormatSet, gbm::GbmDevice},
    drm::DrmDeviceFd,
    egl::{EGLContext, EGLDisplay},
    renderer::gles::{GlesRenderer, ffi},
};

use super::Result;
use mcsapi_scene::Renderer as Rendering;

/// What drew the first frame: the GL renderer string, to log and to check
/// the choice was honoured.
pub(super) fn renderer_name(renderer: &mut GlesRenderer) -> String {
    renderer
        .with_context(|gl| {
            // SAFETY: GetString returns a NUL-terminated string owned by
            // the driver, or null.
            unsafe {
                let name = gl.GetString(ffi::RENDERER);
                (!name.is_null()).then(|| {
                    std::ffi::CStr::from_ptr(name.cast())
                        .to_string_lossy()
                        .into_owned()
                })
            }
        })
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// The GBM device on `fd`, and the GLES renderer over EGL on it, with the
/// scanout formats it can draw into.
pub(super) fn open_gl(
    fd: &DrmDeviceFd,
    rendering: Rendering,
) -> Result<(GbmDevice<DrmDeviceFd>, GlesRenderer, FormatSet)> {
    let open = || {
        let gbm = GbmDevice::new(fd.clone())?;
        // SAFETY: the GBM device lives as long as the display, which keeps a
        // clone of it.
        let egl = unsafe { EGLDisplay::new(gbm.clone())? };
        let context = EGLContext::new(&egl)?;
        let formats = context.dmabuf_render_formats().clone();
        // SAFETY: the context is new and used by nothing else.
        let renderer = unsafe { GlesRenderer::new(context)? };
        Ok((gbm, renderer, formats))
    };
    // SAFETY: the compositor opens its display first of all, before it
    // starts a thread of its own.
    unsafe { rendering.loading(open) }
}
