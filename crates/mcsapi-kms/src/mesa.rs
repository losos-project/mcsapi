//! Mesa on the GPU or the processor: the choice, and what it opened.

use smithay::backend::{
    allocator::{format::FormatSet, gbm::GbmDevice},
    drm::DrmDeviceFd,
    egl::{EGLContext, EGLDisplay},
    renderer::gles::{GlesRenderer, ffi},
};

use super::Result;
use mcsapi_scene::Renderer as Rendering;

/// Mesa's own switches for drawing on the processor: GBM's allocates the
/// scanout buffers as dumb buffers, and EGL then runs on llvmpipe.
const SOFTWARE_MESA: [&str; 2] = ["GBM_ALWAYS_SOFTWARE", "LIBGL_ALWAYS_SOFTWARE"];

/// Runs `open`, which loads Mesa's drivers, with Mesa told to draw in
/// software when `rendering` says so. The switches are for this one
/// load: they are put back after it, so the clients this compositor starts
/// choose their own drivers (a client on the GPU still draws on it, and
/// reaches the screen through shared memory).
fn with_mesa<T>(rendering: Rendering, open: impl FnOnce() -> T) -> T {
    if rendering == Rendering::Gpu {
        return open();
    }
    let before = SOFTWARE_MESA.map(|name| (name, std::env::var_os(name)));
    for name in SOFTWARE_MESA {
        // SAFETY: nothing else here reads or writes the environment while
        // the compositor opens its display, which is first thing it does,
        // before it starts a thread of its own.
        unsafe { std::env::set_var(name, "1") };
    }
    let opened = open();
    for (name, value) in before {
        // SAFETY: as above.
        unsafe {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
    opened
}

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
    with_mesa(rendering, || {
        let gbm = GbmDevice::new(fd.clone())?;
        // SAFETY: the GBM device lives as long as the display, which keeps a
        // clone of it.
        let egl = unsafe { EGLDisplay::new(gbm.clone())? };
        let context = EGLContext::new(&egl)?;
        let formats = context.dmabuf_render_formats().clone();
        // SAFETY: the context is new and used by nothing else.
        let renderer = unsafe { GlesRenderer::new(context)? };
        Ok((gbm, renderer, formats))
    })
}
