//! How a pass is drawn into the frame.

use mcsapi_nearest::Nearest;
use smithay::utils::{Physical, Rectangle};

use mcsapi_scene::{paint, pass::Pass};

/// How the layers of a frame are drawn into it.
pub(in crate::host) struct Layers<'a> {
    pub(in crate::host) gl: &'a glow::Context,
    pub(in crate::host) screen: [u32; 2],
    /// Only within this, when given.
    pub(in crate::host) area: Option<Rectangle<i32, Physical>>,
}

impl Layers<'_> {
    /// Draws one, then restores the GL state Smithay's renderer relies on.
    pub(in crate::host) fn draw(&self, painter: &paint::Painter, pass: &mut Pass) {
        if let Some(area) = self.area {
            pass.keep(&[area]);
        }
        painter.draw(self.screen, pass);
        reset_gl(self.gl, self.screen);
    }
}

pub(in crate::host) fn reset_gl(gl: &glow::Context, screen: [u32; 2]) {
    use glow::HasContext as _;
    let [width, height] = screen.map(Nearest::nearest);
    // SAFETY: plain state resets on the current context.
    unsafe {
        gl.disable(glow::SCISSOR_TEST);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.use_program(None);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.viewport(0, 0, width, height);
    }
}
