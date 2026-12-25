//! What the renderer needs before a frame can be drawn.

use std::sync::Arc;

use smithay::{
    backend::{
        allocator::Fourcc,
        egl,
        renderer::{Offscreen, Texture, gles::GlesTexture},
    },
    utils::{Buffer as BufferCoord, Physical, Size},
};

use super::{Host, Result};
use mcsapi_scene::paint;
use mcsapi_shell::Shell;

impl<S: Shell> Host<S> {
    /// Makes the offscreen scene, where the backend draws one, at `size`.
    pub(super) fn make_scene(&mut self, size: Size<i32, Physical>) -> Result {
        let buffer_size = Size::<i32, BufferCoord>::from((size.w, size.h));
        if self.backend.offscreen()
            && self
                .last_frame
                .scene
                .as_ref()
                .is_none_or(|t| t.size() != buffer_size)
        {
            self.last_frame.scene = Some(Offscreen::<GlesTexture>::create_buffer(
                self.backend.renderer(),
                Fourcc::Abgr8888,
                buffer_size,
            )?);
        }
        Ok(())
    }

    /// Asks the renderer, once, which dma-bufs captures can be drawn into.
    pub(super) fn learn_capture_formats(&mut self) {
        if self.screen_capture.dmabuf_unknown() {
            let device = self.backend.capture_device();
            let renderable = self
                .backend
                .renderer()
                .egl_context()
                .dmabuf_render_formats()
                .clone();
            self.screen_capture.set_dmabuf(device, &renderable);
        }
    }

    /// The renderer's GL, for what is painted without Smithay.
    pub(super) fn gl(&mut self) -> Result<Arc<glow::Context>> {
        if let Some(gl) = &self.graphics.gl {
            return Ok(gl.clone());
        }
        // SAFETY: the renderer's EGL context is current inside
        // with_context; symbols are resolved through EGL.
        let gl = self.backend.renderer().with_context(|_| unsafe {
            glow::Context::from_loader_function(|s| egl::get_proc_address(s))
        })?;
        let gl = Arc::new(gl);
        self.graphics.gl = Some(gl.clone());
        Ok(gl)
    }

    /// Hands the painter the pictures that changed since the last frame,
    /// making it the first time.
    pub(super) fn update_painter(&mut self, gl: &Arc<glow::Context>) -> Result {
        self.backend.renderer().with_context(|_| {
            if self.graphics.painter.is_none() {
                // SAFETY: the renderer's context is current inside
                // with_context, and nothing is painted outside a frame.
                self.graphics.painter = Some(unsafe { paint::Painter::new(gl.clone()) }?);
            }
            if let Some(painter) = &mut self.graphics.painter {
                painter.update(self.graphics.textures.drain(..));
                #[cfg(feature = "gpui")]
                for layer in [&mut self.gpui, &mut self.skydive.overlay]
                    .into_iter()
                    .flatten()
                {
                    self.redraw.dirty |= layer.upload(gl, painter);
                }
            }
            Ok::<_, String>(())
        })??;
        Ok(())
    }
}
