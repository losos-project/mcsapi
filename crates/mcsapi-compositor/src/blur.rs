//! Backdrop blur with the dual Kawase filter.
//!
//! Each region is copied out of the framebuffer (with a margin, so the edge
//! of the region still sees what lies around it), halved a few times with a
//! five-tap filter, doubled back with an eight-tap filter, and the last pass
//! is drawn straight into the framebuffer, clipped to the region's rounded
//! rectangle. All levels live in screen-sized textures; each region uses
//! their lower-left corner.
//!
//! Where the processor draws, the passes at the region's full and half size
//! are the cost: they take five and eight taps for every pixel, and for a
//! panel over the screen that is most of the frame. There (see
//! [`Blurrer::cheap`]) the first pass takes the region down to a quarter at
//! once, with four bilinear taps, the last pass is one bilinear tap, and a
//! region with square corners is drawn without the corner arithmetic.

use glow::HasContext as _;

use self::{
    program::{DOWN, DOWN4, LAST, PLAIN, Program, UP},
    region::regions,
};

mod levels;
mod passes;
mod program;
mod region;

pub use region::Blur;

/// GL objects for the filter; textures follow the screen size.
pub(crate) struct Blurrer {
    down: Program,
    up: Program,
    last: Program,
    down4: Program,
    plain: Program,
    /// Whether the last pass is [`LAST`]'s: on where the processor draws,
    /// and for blurs of two passes or more, whose half-size level is
    /// already smooth. `MCSAPI_BLUR=full` or `cheap` decides.
    cheap: bool,
    quad: glow::Buffer,
    fbo: glow::Framebuffer,
    levels: Vec<glow::Texture>,
    size: [u32; 2],
}

impl Blurrer {
    /// # Safety
    ///
    /// A GL context must be current.
    pub(crate) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let down = Program::new(gl, DOWN)?;
            let up = match Program::new(gl, UP) {
                Ok(up) => up,
                Err(e) => {
                    gl.delete_program(down.program);
                    return Err(e);
                }
            };
            // The programs only the processor's path uses.
            let mut extra = Vec::new();
            for source in [LAST, DOWN4, PLAIN] {
                match Program::new(gl, source) {
                    Ok(program) => extra.push(program),
                    Err(e) => {
                        gl.delete_program(down.program);
                        gl.delete_program(up.program);
                        for program in extra {
                            gl.delete_program(program.program);
                        }
                        return Err(e);
                    }
                }
            }
            let [last, down4, plain]: [Program; 3] = extra.try_into().ok().expect("three programs");
            let fail = |e: String, quad: Option<glow::Buffer>| {
                gl.delete_program(down.program);
                gl.delete_program(up.program);
                gl.delete_program(last.program);
                gl.delete_program(down4.program);
                gl.delete_program(plain.program);
                if let Some(quad) = quad {
                    gl.delete_buffer(quad);
                }
                Err(e)
            };
            let quad = match gl.create_buffer() {
                Ok(quad) => quad,
                Err(e) => return fail(e, None),
            };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(quad));
            let corners: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
            let bytes: Vec<u8> = corners.iter().flat_map(|f| f.to_ne_bytes()).collect();
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            let fbo = match gl.create_framebuffer() {
                Ok(fbo) => fbo,
                Err(e) => return fail(e, Some(quad)),
            };
            let cheap = match std::env::var("MCSAPI_BLUR").as_deref() {
                Ok("full") => false,
                Ok("cheap") => true,
                _ => crate::rasterizer::drawing_in_software(gl),
            };
            Ok(Self {
                down,
                up,
                last,
                down4,
                plain,
                cheap,
                quad,
                fbo,
                levels: Vec::new(),
                size: [0, 0],
            })
        }
    }

    /// Blurs the framebuffer under each region, in order.
    ///
    /// # Safety
    ///
    /// A GL context must be current with the frame's framebuffer bound.
    pub(crate) unsafe fn apply(
        &mut self,
        gl: &glow::Context,
        screen: [u32; 2],
        blurs: &[Blur],
    ) -> Result<(), String> {
        if blurs.is_empty() || screen[0] == 0 || screen[1] == 0 {
            return Ok(());
        }
        // SAFETY: the caller guarantees a current context; every object used
        // below was created on it.
        unsafe {
            self.ensure_levels(gl, screen)?;
            let target = gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING);
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.quad));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
            for blur in blurs {
                if blur.strength == 0 {
                    continue;
                }
                if let Some((region, sample)) = regions(blur, screen) {
                    self.blur_one(gl, target, screen, blur, region, sample);
                }
            }
            gl.disable_vertex_attrib_array(0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
        }
        Ok(())
    }
}
