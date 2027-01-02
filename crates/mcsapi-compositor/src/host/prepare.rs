//! What the renderer needs before a frame can be drawn.

use std::sync::Arc;

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{Offscreen, Texture, gles::GlesTexture},
    },
    utils::{Buffer as BufferCoord, Physical, Size},
};

use super::{Host, Result};
use mcsapi_gl::Gl;
use mcsapi_scene::paint::Painter;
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
    pub(super) fn gl(&mut self) -> Result<Arc<Gl>> {
        if let Some(gl) = &self.graphics.gl {
            return Ok(gl.clone());
        }
        let gl = Arc::new(Gl::load(self.backend.renderer())?);
        self.graphics.gl = Some(gl.clone());
        Ok(gl)
    }

    /// Hands the painter the pictures that changed since the last frame,
    /// making it the first time.
    pub(super) fn update_painter(&mut self, gl: &Gl) -> Result {
        self.update_helper();
        let gl = gl.outside_frame(self.backend.renderer())?;
        let painter = match &mut self.graphics.painter {
            Some(painter) => painter,
            none => none.insert(Painter::new(&gl)?),
        };
        painter.update(&gl, &std::mem::take(&mut self.graphics.textures));
        #[cfg(feature = "gpui")]
        for layer in [&mut self.gpui, &mut self.enhanced_assistance.overlay]
            .into_iter()
            .flatten()
        {
            self.redraw.dirty |= layer.upload(&gl, painter);
            self.sharing.add(layer.take_drew());
        }
        Ok(())
    }
}
