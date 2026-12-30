//! What happens to a frame between its layers.

use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::gles::{GlesFrame, GlesRenderer},
    utils::{Physical, Rectangle},
};

use super::{super::Result, Layers, Stage};
use mcsapi_protocols::capture::{Blit, Captures};
use mcsapi_scene::{pictures::copy_windows, readback::read_frame};
use mcsapi_shell::Capture;

impl Stage<'_> {
    /// Copies the windows as they are now, if the shell asked for them, and
    /// lets go of the copy if it no longer does.
    pub(in crate::host) fn copy_windows(&mut self, frame: &mut GlesFrame<'_, '_>) -> Result {
        if self.wants_pictures {
            let Layers { gl, screen, .. } = self.layers;
            copy_windows(&gl.in_frame(frame)?, self.painter, self.pictures, screen)?;
        } else if let Some(pictures) = self.pictures.take() {
            let gl = self.layers.gl.in_frame(frame)?;
            self.painter.free(&gl, pictures.id);
        }
        Ok(())
    }

    /// The frame as it is now, if `wanted`, and in the dma-buf captures of
    /// `blits` that show it so (with the `cursor` or without).
    pub(in crate::host) fn capture(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        captures: &mut Captures,
        blits: &[Blit],
        cursor: bool,
        wanted: bool,
    ) -> Result<Option<Capture>> {
        let Layers { gl, screen, .. } = self.layers;
        let gl = gl.in_frame(frame)?;
        let read = wanted.then(|| read_frame(&gl, screen)).transpose()?;
        captures.draw_dmabuf(&gl, blits, cursor, screen[1].nearest());
        Ok(read)
    }

    /// Forgets the pictures nobody holds, once the layers are drawn.
    pub(in crate::host) fn forget_pictures(&mut self, frame: &mut GlesFrame<'_, '_>) -> Result {
        self.painter.forget(&self.layers.gl.in_frame(frame)?);
        Ok(())
    }

    /// Notes the time the pass named `name` took.
    pub(in crate::host) fn lap(
        &mut self,
        frame: &mut GlesFrame<'_, '_>,
        name: &'static str,
    ) -> Result {
        if self.laps.on() {
            self.laps.lap(&self.layers.gl.in_frame(frame)?, name);
        }
        Ok(())
    }

    /// Logs the time each pass took, for a finished frame of `renderer` that
    /// drew `clip`.
    pub(in crate::host) fn end(
        mut self,
        renderer: &mut GlesRenderer,
        clip: Rectangle<i32, Physical>,
    ) -> Result {
        if self.laps.on() {
            self.laps
                .lap(&self.layers.gl.outside_frame(renderer)?, "end");
            self.laps
                .log(i64::from(clip.size.w) * i64::from(clip.size.h));
        }
        Ok(())
    }
}
