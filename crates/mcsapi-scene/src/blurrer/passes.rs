//! Blurring one region: down through the levels, and back up to the screen.

use glow::HasContext as _;

use super::{
    Blurrer,
    program::Program,
    region::{GlRect, passes},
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
        let level_size = |level: u32| [(screen[0] >> level).max(1), (screen[1] >> level).max(1)];
        let used = |level: u32| {
            [
                (sample.w >> level).max(1) as f32,
                (sample.h >> level).max(1) as f32,
            ]
        };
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
                let size = level_size(from);
                let used = used(from);
                let (sx, sy) = (used[0] / size[0] as f32, used[1] / size[1] as f32);
                let half = [0.5 / size[0] as f32, 0.5 / size[1] as f32];
                gl.uniform_2_f32(p.scale.as_ref(), sx, sy);
                gl.uniform_2_f32(p.half.as_ref(), half[0], half[1]);
                gl.uniform_2_f32(p.max.as_ref(), sx - half[0], sy - half[1]);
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
                let to = used(level);
                gl.viewport(0, 0, to[0] as i32, to[1] as i32);
            };
            if quick {
                gl.use_program(Some(self.down4.program));
                target_level(2);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[0]));
                set(&self.down4, 0);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
            gl.use_program(Some(self.down.program));
            for level in first..passes {
                target_level(level + 1);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.levels[level as usize]));
                set(&self.down, level);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }

            gl.use_program(Some(self.up.program));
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
            let radius = f32::from(blur.corner_radius)
                .min(blur.area.size.w.max(0) as f32 / 2.0)
                .min(blur.area.size.h.max(0) as f32 / 2.0);
            let square = self.cheap && passes >= 2 && radius < 0.5;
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
            gl.use_program(Some(last.program));
            set(last, lowest);
            gl.uniform_4_f32(
                last.rect.as_ref(),
                blur.area.loc.x as f32,
                screen[1] as f32 - (blur.area.loc.y as f32 + blur.area.size.h as f32),
                blur.area.size.w as f32,
                blur.area.size.h as f32,
            );
            gl.uniform_1_f32(last.radius.as_ref(), radius);
            gl.uniform_1_f32(last.clip.as_ref(), 1.0);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
        }
    }
}
