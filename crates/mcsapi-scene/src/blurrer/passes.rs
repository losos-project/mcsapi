//! Blurring one region: down through the levels, and back up to the screen.

use glow::HasContext as _;

use super::{
    Blurrer,
    levels::Corner,
    program::Program,
    region::{GlRect, Shape, passes},
};
use mcsapi_shell::Blur;

impl Blurrer {
    /// # Safety
    ///
    /// As for [`Blurrer::apply`], with the quad bound to attribute 0.
    pub(super) unsafe fn blur_one(
        &self,
        gl: &glow::Context,
        target: Option<glow::Framebuffer>,
        screen: [u32; 2],
        blur: &Blur,
        region: GlRect,
        sample: GlRect,
    ) {
        let (passes, offset) = passes(blur.strength);
        let corner = Corner { screen, sample };
        let shape = Shape::of(blur, screen[1]);
        // SAFETY: forwarded from the caller.
        unsafe {
            // Copy the backdrop into the corner of level 0.
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[0]));
            gl.copy_tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                sample.x,
                sample.y,
                sample.w,
                sample.h,
            );

            let set = |p: &Program, from: u32| {
                let taps = corner.taps(from);
                gl.uniform_2_f32(p.scale.as_ref(), taps.scale[0], taps.scale[1]);
                gl.uniform_2_f32(p.half.as_ref(), taps.half[0], taps.half[1]);
                gl.uniform_2_f32(p.max.as_ref(), taps.max[0], taps.max[1]);
                gl.uniform_1_f32(p.offset.as_ref(), offset);
            };

            // Where the processor draws, a blur of three passes or more
            // starts a quarter of the way down, and ends by doubling the
            // quarter-size level twice over in one step.
            let quick = self.cheap && passes >= 3;
            let (first, lowest) = if quick { (2, 2) } else { (0, 1) };

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            let target_level = |level: u32| {
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(self.levels[level as usize]),
                    0,
                );
                let [w, h] = corner.pixels(level);
                gl.viewport(0, 0, w, h);
            };
            if quick {
                gl.use_program(Some(self.down4.linked));
                target_level(2);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[0]));
                set(&self.down4, 0);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
            gl.use_program(Some(self.down.linked));
            for level in first..passes {
                target_level(level + 1);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[level as usize]));
                set(&self.down, level);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }

            gl.use_program(Some(self.up.linked));
            gl.uniform_1_f32(self.up.clip.as_ref(), 0.0);
            for level in (lowest + 1..=passes).rev() {
                target_level(level - 1);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[level as usize]));
                set(&self.up, level);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                None,
                0,
            );

            // The last doubling lands in the framebuffer, clipped to the
            // region's rounded rectangle.
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.viewport(sample.x, sample.y, sample.w, sample.h);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(region.x, region.y, region.w, region.h);
            let square = self.cheap && passes >= 2 && shape.radius < 0.5;
            if square {
                // Opaque all over: written, not blended.
                gl.disable(glow::BLEND);
            } else {
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            }
            gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[lowest as usize]));
            let last = match (self.cheap && passes >= 2, square) {
                (true, true) => &self.plain,
                (true, false) => &self.last,
                (false, _) => &self.up,
            };
            gl.use_program(Some(last.linked));
            set(last, lowest);
            let [x, y, w, h] = shape.rect;
            gl.uniform_4_f32(last.rect.as_ref(), x, y, w, h);
            gl.uniform_1_f32(last.radius.as_ref(), shape.radius);
            gl.uniform_1_f32(last.clip.as_ref(), 1.0);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
        }
    }
}
