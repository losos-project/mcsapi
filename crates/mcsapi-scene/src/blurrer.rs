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
//! `Blurrer::cheap`) the first pass takes the region down to a quarter at
//! once, with four bilinear taps, the last pass is one bilinear tap, and a
//! region with square corners is drawn without the corner arithmetic.

use mcsapi_gl::{Blend, Current, Error, Framebuffer, Quad, Texture};
use mcsapi_shell::Blur;

use self::{
    program::{DOWN, DOWN4, LAST, PLAIN, Program, UP},
    region::regions,
};

mod levels;
mod passes;
mod program;
mod region;

/// GL objects for the filter; textures follow the screen size.
pub struct Blurrer {
    down: Program,
    up: Program,
    last: Program,
    down4: Program,
    plain: Program,
    /// Whether the last pass is [`LAST`]'s: on where the processor draws,
    /// and for blurs of two passes or more, whose half-size level is
    /// already smooth. `MCSAPI_BLUR=full` or `cheap` decides.
    cheap: bool,
    quad: Quad,
    fbo: Framebuffer,
    levels: Vec<Texture>,
    size: [u32; 2],
}

impl Blurrer {
    /// A filter that draws in the context of `gl`.
    /// # Errors
    /// When the context cannot make one of the filter's objects.
    pub fn new(gl: &Current<'_>) -> Result<Self, Error> {
        let quad = Quad::new(gl)?;
        let fbo = match Framebuffer::new(gl) {
            Ok(fbo) => fbo,
            Err(error) => {
                quad.delete(gl);
                return Err(error);
            }
        };
        // Only the processor's path uses the last three.
        let programs = [DOWN, UP, LAST, DOWN4, PLAIN].map(|fragment| Program::new(gl, fragment));
        let [down, up, last, down4, plain] = match programs {
            [Ok(down), Ok(up), Ok(last), Ok(down4), Ok(plain)] => [down, up, last, down4, plain],
            some_failed => {
                quad.delete(gl);
                fbo.delete(gl);
                return Err(Self::first_error(gl, some_failed));
            }
        };
        let cheap = match std::env::var("MCSAPI_BLUR").as_deref() {
            Ok("full") => false,
            Ok("cheap") => true,
            _ => crate::rasterizer::is_software(gl.renderer_name()),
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

    /// The first error of `programs`, whose others are forgotten.
    fn first_error(gl: &Current<'_>, programs: [Result<Program, Error>; 5]) -> Error {
        let mut first = None;
        for program in programs {
            match program {
                Ok(program) => program.linked.delete(gl),
                Err(error) => first = first.or(Some(error)),
            }
        }
        first.unwrap_or(Error::NotCurrent)
    }

    /// Blurs the framebuffer under each region, in order.
    /// # Errors
    /// When the context cannot make the textures the filter works in.
    pub fn apply(
        &mut self,
        gl: &Current<'_>,
        screen: [u32; 2],
        blurs: &[Blur],
    ) -> Result<(), Error> {
        if blurs.is_empty() || screen[0] == 0 || screen[1] == 0 {
            return Ok(());
        }
        self.ensure_levels(gl, screen)?;
        let target = gl.target()?;
        gl.blend(Blend::Off);
        gl.scissor(None);
        for blur in blurs {
            if blur.strength == 0 {
                continue;
            }
            if let Some((region, sample)) = regions(blur, screen) {
                self.blur_one(gl, target, screen, blur, region, sample);
            }
        }
        gl.draw_into(target);
        Ok(())
    }
}
