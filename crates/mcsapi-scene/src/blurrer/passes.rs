//! Blurring one region: down through the levels, and back up to the screen.

use mcsapi_gl::{Blend, Current, Target};

use super::{
    Blurrer,
    levels::Corner,
    program::Program,
    region::{GlRect, Shape, passes},
};
use mcsapi_shell::Blur;

/// One region on its way through the levels.
struct Region<'b> {
    blurrer: &'b Blurrer,
    corner: Corner,
    shape: Shape,
    /// How far from a pixel its neighbours are taken.
    offset: f32,
}

impl Region<'_> {
    /// Fills what is drawn into with `program`'s take on `level`, cut to the
    /// region's shape where `clip` is one and the program has corners.
    fn draw(&self, gl: &Current<'_>, program: &Program, level: u32, clip: f32) {
        let taps = self.corner.taps(level);
        self.blurrer.quad.draw(
            gl,
            &program.linked,
            self.blurrer.levels[level as usize],
            &[
                (&program.scale, &taps.scale),
                (&program.half, &taps.half),
                (&program.max, &taps.max),
                (&program.offset, &[self.offset]),
                (&program.rect, &self.shape.rect),
                (&program.radius, &[self.shape.radius]),
                (&program.clip, &[clip]),
            ],
        );
    }

    /// Draws into `level` from now on.
    fn open_level(&self, gl: &Current<'_>, level: u32) {
        let [w, h] = self.corner.pixels(level);
        gl.draw_into_texture(self.blurrer.levels[level as usize], (w, h).into());
    }
}

impl Blurrer {
    /// Blurs `region` of `target`, reading `sample` of it.
    pub(super) fn blur_one(
        &self,
        gl: &Current<'_>,
        target: Target,
        screen: [u32; 2],
        blur: &Blur,
        region: GlRect,
        sample: GlRect,
    ) {
        let (passes, offset) = passes(blur.strength);
        let on_its_way = Region {
            blurrer: self,
            corner: Corner { screen, sample },
            shape: Shape::of(blur, screen[1]),
            offset,
        };
        // Copy the backdrop into the corner of level 0.
        gl.draw_into(target);
        gl.copy_into(self.levels[0], sample.into());

        // Where the processor draws, a blur of three passes or more
        // starts a quarter of the way down, and ends by doubling the
        // quarter-size level twice over in one step.
        let quick = self.cheap && passes >= 3;
        let (first, lowest) = if quick { (2, 2) } else { (0, 1) };

        gl.draw_into(self.fbo.target());
        if quick {
            on_its_way.open_level(gl, 2);
            on_its_way.draw(gl, &self.down4, 0, 0.0);
        }
        for level in first..passes {
            on_its_way.open_level(gl, level + 1);
            on_its_way.draw(gl, &self.down, level, 0.0);
        }
        for level in (lowest + 1..=passes).rev() {
            on_its_way.open_level(gl, level - 1);
            on_its_way.draw(gl, &self.up, level, 0.0);
        }
        gl.detach();

        // The last doubling lands in the framebuffer, clipped to the
        // region's rounded rectangle.
        gl.draw_into(target);
        gl.viewport(sample.into());
        gl.scissor(Some(region.into()));
        let square = self.cheap && passes >= 2 && on_its_way.shape.radius < 0.5;
        // Opaque all over: written, not blended.
        gl.blend(if square { Blend::Off } else { Blend::Over });
        let last = match (self.cheap && passes >= 2, square) {
            (true, true) => &self.plain,
            (true, false) => &self.last,
            (false, _) => &self.up,
        };
        on_its_way.draw(gl, last, lowest, 1.0);
        gl.scissor(None);
        gl.blend(Blend::Off);
        gl.draw_into(self.fbo.target());
    }
}
