//! The settings GL keeps between calls.

use glow::HasContext as _;
use smithay::utils::{Physical, Rectangle, Size};

use crate::Current;

/// How what is drawn mixes with what is there. Colours are premultiplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    /// It replaces it.
    Off,
    /// It goes over it.
    Over,
    /// It goes over it, and the alpha there only grows by what was free.
    OverKeepingAlpha,
}

impl Current<'_> {
    /// Draws into this much of the target, from its bottom left corner.
    pub fn viewport(&self, area: Rectangle<i32, Physical>) {
        let Ok(gl) = self.gl() else { return };
        // SAFETY: the context is current.
        unsafe { gl.viewport(area.loc.x, area.loc.y, area.size.w, area.size.h) };
    }

    /// Draws only within `area`, counted from the bottom left, or everywhere.
    pub fn scissor(&self, area: Option<Rectangle<i32, Physical>>) {
        let Ok(gl) = self.gl() else { return };
        // SAFETY: the context is current.
        unsafe {
            let Some(area) = area else {
                return gl.disable(glow::SCISSOR_TEST);
            };
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(area.loc.x, area.loc.y, area.size.w, area.size.h);
        }
    }

    /// Mixes what is drawn next this way.
    pub fn blend(&self, blend: Blend) {
        let Ok(gl) = self.gl() else { return };
        let (one, rest) = (glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        // SAFETY: the context is current.
        unsafe {
            match blend {
                Blend::Off => return gl.disable(glow::BLEND),
                Blend::Over => gl.blend_func(one, rest),
                Blend::OverKeepingAlpha => {
                    gl.blend_func_separate(one, rest, glow::ONE_MINUS_DST_ALPHA, one);
                }
            }
            gl.enable(glow::BLEND);
        }
    }

    /// Puts back what Smithay's renderer relies on, for a target of `size`.
    pub fn back_to_smithay(&self, size: Size<i32, Physical>) {
        self.scissor(None);
        self.blend(Blend::Over);
        self.viewport(Rectangle::from_size(size));
        let Ok(gl) = self.gl() else { return };
        // SAFETY: the context is current.
        unsafe {
            gl.use_program(None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// Waits until everything asked for so far is drawn.
    pub fn finish(&self) {
        let Ok(gl) = self.gl() else { return };
        // SAFETY: the context is current.
        unsafe { gl.finish() };
    }
}
