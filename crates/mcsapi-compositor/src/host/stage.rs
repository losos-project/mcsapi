//! The layers of a frame, and the order they are drawn in.

use smithay::{
    backend::renderer::{
        element::RenderElement,
        gles::{GlesFrame, GlesRenderer},
    },
    utils::{Physical, Rectangle, Scale},
};

use super::{
    Result,
    blurs::{blur_behind, blur_rect},
    elements::ClientElements,
};
use crate::frames::Laps;
use mcsapi_scene::{
    blurrer, paint,
    pass::Pass,
    surfaces::{draw_moved_surfaces, draw_surfaces},
};
use mcsapi_shell::{Blur, Placement};

/// Everything a frame's layers are drawn with, bottom to top, while the
/// frame itself has the renderer.
pub(super) struct Stage<'a> {
    pub(super) layers: Layers<'a>,
    pub(super) painter: &'a mut paint::Painter,
    pub(super) blurrer: &'a mut Option<blurrer::Blurrer>,
    pub(super) blur_unavailable: &'a mut bool,
    pub(super) scale: Scale<f64>,
    pub(super) laps: Laps,
}

impl Stage<'_> {
    /// Notes the time the pass named `name` took.
    pub(super) fn lap(&mut self, name: &'static str) {
        self.laps.lap(self.layers.gl, name);
    }

    pub(super) fn paint(&self, pass: &mut Pass) {
        self.layers.draw(self.painter, pass);
    }

    pub(super) fn surfaces(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        elements: &[impl RenderElement<GlesRenderer>],
    ) -> Result {
        draw_surfaces(frame, elements, self.scale, self.layers.area)
    }

    /// Blurs what the frame holds so far where `blurs` say. Only the blurs
    /// inside the area being drawn are drawn again; the rest are already
    /// right.
    pub(super) fn blur(&mut self, blurs: &[Blur]) {
        let area = self.layers.area;
        let redrawn: Vec<Blur> = blurs
            .iter()
            .filter(|b| area.is_none_or(|a| a.overlaps(blur_rect(b))))
            .copied()
            .collect();
        blur_behind(
            self.blurrer,
            self.blur_unavailable,
            self.layers.gl,
            self.layers.screen,
            &redrawn,
        );
    }

    /// The wallpaper, and the layer-shell surfaces under the windows.
    pub(super) fn below_windows(
        &mut self,
        frame: &mut GlesFrame<'_, '_>,
        background: &mut Pass,
        elements: &ClientElements,
    ) -> Result {
        self.paint(background);
        self.lap("wallpaper");
        for (behind, elements) in &elements.wlr_below {
            self.blur(behind);
            self.surfaces(frame, elements)?;
        }
        Ok(())
    }

    /// Each window: its decoration, then its content.
    pub(super) fn windows(
        &mut self,
        frame: &mut GlesFrame<'_, '_>,
        placements: &[Placement],
        decorations: Vec<Pass>,
        elements: &ClientElements,
    ) -> Result {
        for ((p, mut decoration), (behind, elements)) in
            placements.iter().zip(decorations).zip(&elements.windows)
        {
            let motion = p.motion.map(|m| (p.frame, m));
            if let Some((frame, m)) = motion {
                decoration.follow(frame, m);
            }
            self.paint(&mut decoration);
            // What a client blurs behind it is where it will be; while it
            // moves there is nothing steady to blur.
            if motion.is_none() {
                self.blur(behind);
            }
            draw_moved_surfaces(frame, elements, self.scale, motion, self.layers.area)?;
            self.lap("window");
        }
        Ok(())
    }

    /// The chrome with its blurs, and the panels and overlays around it.
    pub(super) fn above_windows(
        &mut self,
        frame: &mut GlesFrame<'_, '_>,
        blurs: &[Blur],
        chrome: &mut Pass,
        elements: &ClientElements,
    ) -> Result {
        self.blur(blurs);
        self.lap("blur");
        for elements in &elements.panels {
            self.surfaces(frame, elements)?;
        }
        for (behind, elements) in &elements.wlr_top {
            self.blur(behind);
            self.surfaces(frame, elements)?;
        }
        self.paint(chrome);
        self.lap("chrome");
        for elements in &elements.overlays {
            self.surfaces(frame, elements)?;
        }
        for (behind, elements) in &elements.wlr_overlay {
            self.blur(behind);
            self.surfaces(frame, elements)?;
        }
        // An input method's candidates go over everything but the lock.
        self.surfaces(frame, &elements.input_popups)
    }
}

/// How the layers of a frame are drawn into it.
pub(super) struct Layers<'a> {
    pub(super) gl: &'a glow::Context,
    pub(super) screen: [u32; 2],
    /// Only within this, when given.
    pub(super) area: Option<Rectangle<i32, Physical>>,
}

impl Layers<'_> {
    /// Draws one, then restores the GL state Smithay's renderer relies on.
    pub(super) fn draw(&self, painter: &paint::Painter, pass: &mut Pass) {
        if let Some(area) = self.area {
            pass.keep(&[area]);
        }
        painter.draw(self.screen, pass);
        reset_gl(self.gl, self.screen);
    }
}

pub(super) fn reset_gl(gl: &glow::Context, screen: [u32; 2]) {
    use glow::HasContext as _;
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
        gl.viewport(0, 0, screen[0] as i32, screen[1] as i32);
    }
}
