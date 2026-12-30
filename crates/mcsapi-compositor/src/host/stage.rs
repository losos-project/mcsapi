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
    graphics::Graphics,
};
use crate::frames::Laps;
pub(super) use layers::Layers;
use mcsapi_gl::Gl;
use mcsapi_scene::{
    blurrer, paint,
    pass::Pass,
    pictures::Pictures,
    surfaces::{draw_moved_surfaces, draw_surfaces},
};
use mcsapi_shell::{Blur, Placement};

mod layers;
mod steps;

/// Everything a frame's layers are drawn with, bottom to top, while the
/// frame itself has the renderer.
pub(super) struct Stage<'a> {
    pub(super) layers: Layers<'a>,
    pub(super) painter: &'a mut paint::Painter,
    blurrer: &'a mut Option<blurrer::Blurrer>,
    blur_unavailable: &'a mut bool,
    /// Where the windows are copied for the shell, and whether it asked.
    pictures: &'a mut Option<Pictures>,
    wants_pictures: bool,
    scale: Scale<f64>,
    laps: Laps,
}

impl<'a> Stage<'a> {
    /// A stage of `screen` pixels, drawn only within `area`, when given.
    pub(super) fn new(
        gl: &'a Gl,
        frame: &mut GlesFrame<'_, '_>,
        screen: [u32; 2],
        area: Option<Rectangle<i32, Physical>>,
        graphics: &'a mut Graphics,
    ) -> Result<Self> {
        let laps = Laps::start(&gl.in_frame(frame)?);
        Ok(Self {
            layers: Layers { gl, screen, area },
            painter: graphics.painter.as_mut().expect("made by update_painter"),
            blurrer: &mut graphics.blurrer,
            blur_unavailable: &mut graphics.blur_unavailable,
            pictures: &mut graphics.pictures,
            wants_pictures: graphics.wants_pictures,
            scale: Scale::from(1.0),
            laps,
        })
    }

    pub(super) fn paint(&self, frame: &mut GlesFrame<'_, '_>, pass: &mut Pass) -> Result {
        self.layers.draw(frame, self.painter, pass)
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
    pub(super) fn blur(&mut self, frame: &mut GlesFrame<'_, '_>, blurs: &[Blur]) -> Result {
        let area = self.layers.area;
        let redrawn: Vec<Blur> = blurs
            .iter()
            .filter(|b| area.is_none_or(|a| a.overlaps(blur_rect(b))))
            .copied()
            .collect();
        if redrawn.is_empty() {
            return Ok(());
        }
        blur_behind(
            self.blurrer,
            self.blur_unavailable,
            &self.layers.gl.in_frame(frame)?,
            self.layers.screen,
            &redrawn,
        );
        Ok(())
    }

    /// The wallpaper, and the layer-shell surfaces under the windows.
    pub(super) fn below_windows(
        &mut self,
        frame: &mut GlesFrame<'_, '_>,
        background: &mut Pass,
        elements: &ClientElements,
    ) -> Result {
        self.paint(frame, background)?;
        self.lap(frame, "wallpaper")?;
        for (behind, elements) in &elements.wlr_below {
            self.blur(frame, behind)?;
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
            if let Some((window, m)) = motion {
                decoration.follow(window, m);
            }
            self.paint(frame, &mut decoration)?;
            // What a client blurs behind it is where it will be; while it
            // moves there is nothing steady to blur.
            if motion.is_none() {
                self.blur(frame, behind)?;
            }
            draw_moved_surfaces(frame, elements, self.scale, motion, self.layers.area)?;
            self.lap(frame, "window")?;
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
        self.blur(frame, blurs)?;
        self.lap(frame, "blur")?;
        for elements in &elements.panels {
            self.surfaces(frame, elements)?;
        }
        for (behind, elements) in &elements.wlr_top {
            self.blur(frame, behind)?;
            self.surfaces(frame, elements)?;
        }
        self.paint(frame, chrome)?;
        self.lap(frame, "chrome")?;
        for elements in &elements.overlays {
            self.surfaces(frame, elements)?;
        }
        for (behind, elements) in &elements.wlr_overlay {
            self.blur(frame, behind)?;
            self.surfaces(frame, elements)?;
        }
        // An input method's candidates go over everything but the lock.
        self.surfaces(frame, &elements.input_popups)
    }
}
