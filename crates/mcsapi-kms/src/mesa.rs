//! Mesa on the GPU or the processor: the choice, and what it opened.

use smithay::backend::{
    allocator::{format::FormatSet, gbm::GbmDevice},
    drm::DrmDeviceFd,
    renderer::gles::GlesRenderer,
};

use super::Result;
use mcsapi_scene::Renderer as Rendering;

/// What drew the first frame: the GL renderer string, to log and to check
/// the choice was honoured.
pub(super) fn renderer_name(renderer: &mut GlesRenderer) -> String {
    mcsapi_gl::renderer_name(renderer).unwrap_or_default()
}

/// The GBM device on `fd`, and the GLES renderer over EGL on it, with the
/// scanout formats it can draw into. The clients this compositor starts and
/// the GPU that copies for the processor ([`super::Copier`]) choose their
/// drivers themselves, whatever `rendering` says.
pub(super) fn open_gl(
    fd: &DrmDeviceFd,
    rendering: Rendering,
) -> Result<(GbmDevice<DrmDeviceFd>, GlesRenderer, FormatSet)> {
    let open = || -> Result<_> {
        let gbm = GbmDevice::new(fd.clone())?;
        let (renderer, formats) = mcsapi_gl::open(gbm.clone())?;
        Ok((gbm, renderer, formats))
    };
    match rendering {
        Rendering::Software => rendering.loading(open)?,
        Rendering::Both | Rendering::Gpu => open(),
    }
}
