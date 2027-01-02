//! The layers the processor draws for a frame the graphics card puts
//! together.
//!
//! [`Helper`] is a second renderer, on the processor. It draws the parts of a
//! [`Pass`] that [`Shares`] gives it, and leaves pictures in their place.

use std::time::{Duration, Instant};

use mcsapi_canvas::{TextureChange, TextureId};
use mcsapi_gl::{Current, Edge, Error, Framebuffer, Gl, Pixels, Texture};
use mcsapi_nearest::Nearest;
use smithay::{
    backend::renderer::gles::GlesRenderer,
    utils::{Physical, Rectangle},
};

use crate::{paint::Painter, pass::Pass, shares::Shares};

mod part;
#[cfg(test)]
mod tests;

use part::Part;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Draws layers on the processor.
pub struct Helper {
    renderer: GlesRenderer,
    gl: Gl,
    painter: Painter,
    framebuffer: Framebuffer,
    /// As large as the screen, so a layer is drawn where it will be.
    canvas: Option<(Texture, [u32; 2])>,
    /// The card's textures of earlier frames' layers, to be filled again.
    shown: Vec<Shown>,
}

/// A layer's texture on the card.
struct Shown {
    id: TextureId,
    texture: Option<(Texture, [u32; 2])>,
}

/// The layers of one frame, on their way to the card.
pub struct Drawn {
    since: Instant,
    layers: Vec<([u32; 2], Vec<u8>)>,
}

impl Drawn {
    /// How many there are.
    #[must_use]
    pub fn layers(&self) -> usize {
        self.layers.len()
    }
}

impl Helper {
    /// A helper that draws with Mesa's llvmpipe.
    /// # Errors
    /// When there is none.
    pub fn open() -> Result<Self> {
        Self::with(mcsapi_gl::Llvmpipe::open()?)
    }

    fn with(mut renderer: GlesRenderer) -> Result<Self> {
        let gl = Gl::load(&mut renderer)?;
        let current = gl.outside_frame(&mut renderer)?;
        let painter = Painter::new(&current)?;
        let framebuffer = Framebuffer::new(&current)?;
        Ok(Self {
            renderer,
            gl,
            painter,
            framebuffer,
            canvas: None,
            shown: Vec::new(),
        })
    }

    /// Brings its pictures up to date, as [`Painter::update`] does.
    /// # Errors
    /// When its context cannot be made current.
    pub fn update(&mut self, changes: &[TextureChange]) -> Result {
        if !changes.is_empty() {
            let gl = self.gl.outside_frame(&mut self.renderer)?;
            self.painter.forget(&gl);
            self.painter.update(&gl, changes);
        }
        Ok(())
    }

    /// Draws what `shares` gives the processor of `passes`, within `clip` of
    /// the `screen` and in no longer than `spare`. The card's context has to
    /// be made current again after it.
    /// # Errors
    /// When the processor cannot draw or read back a layer.
    pub fn draw(
        &mut self,
        passes: &mut [&mut Pass],
        (screen, clip): ([u32; 2], Rectangle<i32, Physical>),
        shares: &Shares,
        spare: Duration,
    ) -> Result<Option<Drawn>> {
        let since = Instant::now();
        let parts: Vec<(usize, Part)> = (0..passes.len())
            .flat_map(|pass| {
                let parts = Part::of(passes[pass], clip, |mesh| self.painter.can_draw(mesh));
                parts.into_iter().map(move |part| (pass, part))
            })
            .collect();
        let pixels: Vec<u64> = parts.iter().map(|(_, part)| part.pixels()).collect();
        // From the last on, so that the places of the others stay right.
        let taken: Vec<_> = parts
            .into_iter()
            .zip(shares.for_processor(&pixels, spare))
            .rev()
            .filter_map(|((pass, part), pixels)| Some((pass, part.first(pixels)?)))
            .collect();
        if taken.is_empty() {
            return Ok(None);
        }
        let gl = self.gl.outside_frame(&mut self.renderer)?;
        gl.draw_into(self.framebuffer.target());
        let canvas = match self.canvas {
            Some((canvas, size)) if size == screen => canvas,
            old => {
                if let Some((old, _)) = old {
                    old.delete(&gl);
                }
                let canvas = Texture::transparent(&gl, screen, Edge::Clamp)?;
                self.canvas.insert((canvas, screen)).0
            }
        };
        let [width, height]: [i32; 2] = screen.map(Nearest::nearest);
        gl.draw_into_texture(canvas, (width, height).into());
        let mut layers = Vec::with_capacity(taken.len());
        for (layer, (pass, part)) in taken.into_iter().enumerate() {
            if layer == self.shown.len() {
                self.shown.push(Shown {
                    id: TextureId::unique(),
                    texture: None,
                });
            }
            let meshes = part.replace(passes[pass], self.shown[layer].id);
            let area = part.upwards(height);
            gl.clear(area);
            self.painter.draw(&gl, screen, &meshes)?;
            layers.push((part.size(), gl.read_part(area)?));
        }
        Ok(Some(Drawn { since, layers }))
    }

    /// Hands the card, whose context `gl` is and whose painter `painter` is,
    /// the layers drawn for it, and tells `shares` what they took.
    /// # Errors
    /// When the card cannot make a texture for one.
    pub fn show(
        &mut self,
        gl: &Current<'_>,
        painter: &mut Painter,
        drawn: &Drawn,
        shares: &mut Shares,
    ) -> std::result::Result<(), Error> {
        let mut pixels = 0;
        for (shown, (size, rgba)) in self.shown.iter_mut().zip(&drawn.layers) {
            pixels += u64::from(size[0]) * u64::from(size[1]);
            let picture = Pixels { size: *size, rgba };
            match shown.texture {
                Some((texture, had)) if had == *size => texture.fill(gl, picture)?,
                _ => {
                    let texture = Texture::new(gl, picture, Edge::Clamp)?;
                    painter.keep(gl, shown.id, texture);
                    shown.texture = Some((texture, *size));
                }
            }
        }
        shares.layers_took(pixels, drawn.since.elapsed());
        Ok(())
    }
}
