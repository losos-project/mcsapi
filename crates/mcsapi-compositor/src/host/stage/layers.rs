//! How a pass is drawn into the frame.

use mcsapi_gl::Gl;
use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::gles::GlesFrame,
    utils::{Physical, Rectangle},
};

use super::super::Result;
use mcsapi_scene::{paint, pass::Pass};

/// How the layers of a frame are drawn into it.
pub(in crate::host) struct Layers<'a> {
    pub(in crate::host) gl: &'a Gl,
    pub(in crate::host) screen: [u32; 2],
    /// Only within this, when given.
    pub(in crate::host) area: Option<Rectangle<i32, Physical>>,
}

impl Layers<'_> {
    /// Draws one, then restores the GL state Smithay's renderer relies on.
    pub(in crate::host) fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        painter: &paint::Painter,
        pass: &mut Pass,
    ) -> Result {
        if let Some(area) = self.area {
            pass.keep(&[area]);
        }
        let gl = self.gl.in_frame(frame)?;
        painter.draw(&gl, self.screen, pass)?;
        let [w, h] = self.screen.map(Nearest::nearest);
        gl.back_to_smithay((w, h).into());
        Ok(())
    }
}
