//! What is drawn into, copied from and read back.

use glow::HasContext as _;
use smithay::utils::{Physical, Rectangle, Size};

use crate::{
    Current, Error, Texture,
    context::Owner,
    texture::{bytes, signed},
};

/// Something of one's own to draw into, once it has a texture.
#[derive(Debug)]
pub struct Framebuffer {
    name: glow::Framebuffer,
    owner: Owner,
}

/// What a frame is drawn into: a framebuffer, or the window.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    name: Option<glow::Framebuffer>,
    owner: Owner,
}

impl Framebuffer {
    /// Makes one without a texture.
    /// # Errors
    /// When the context cannot.
    pub fn new(current: &Current<'_>) -> Result<Self, Error> {
        // SAFETY: the context is current.
        let name = unsafe { current.gl()?.create_framebuffer() }.map_err(Error::Refused)?;
        Ok(Self {
            name,
            owner: current.owner(),
        })
    }

    /// It, to draw into.
    #[must_use]
    pub fn target(&self) -> Target {
        Target {
            name: Some(self.name),
            owner: self.owner,
        }
    }

    /// Forgets the framebuffer, not its texture.
    pub fn delete(self, gl: &Current<'_>) {
        let Ok(gl) = gl.gl_for(self.owner) else {
            return;
        };
        // SAFETY: the context is current, and the framebuffer is its own.
        unsafe { gl.delete_framebuffer(self.name) };
    }
}

impl Current<'_> {
    /// What is drawn into now. This asks GL, so once in a frame is enough.
    /// # Errors
    /// When the context is not current any more.
    pub fn target(&self) -> Result<Target, Error> {
        let gl = self.gl()?;
        Ok(Target {
            // SAFETY: the context is current.
            name: unsafe { gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING) },
            owner: self.owner(),
        })
    }

    /// Draws into `target` from now on, and copies and reads from it.
    pub fn draw_into(&self, target: Target) {
        let Ok(gl) = self.gl_for(target.owner) else {
            return;
        };
        // SAFETY: the context is current, and the framebuffer is its own.
        unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, target.name) };
    }

    /// Gives the framebuffer that is drawn into `texture`, and draws over
    /// `size` pixels from its bottom left corner.
    pub fn draw_into_texture(&self, texture: Texture, size: Size<i32, Physical>) {
        let Ok(gl) = self.gl() else { return };
        Self::attach(gl, texture.name(self));
        // SAFETY: the context is current.
        unsafe { gl.viewport(0, 0, size.w, size.h) };
    }

    /// Takes the texture of the framebuffer that is drawn into away again.
    pub fn detach(&self) {
        if let Ok(gl) = self.gl() {
            Self::attach(gl, None);
        }
    }

    /// The caller has checked that the context is current.
    fn attach(gl: &glow::Context, texture: Option<glow::Texture>) {
        let (target, color) = (glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0);
        // SAFETY: the context is current, and the texture is its own.
        unsafe { gl.framebuffer_texture_2d(target, color, glow::TEXTURE_2D, texture, 0) };
    }

    /// Copies `area` of the target, counted from the bottom left, into the
    /// bottom left corner of `texture`.
    pub fn copy_into(&self, texture: Texture, area: Rectangle<i32, Physical>) {
        let Ok(gl) = self.gl() else { return };
        let (at, size) = (area.loc, area.size);
        // SAFETY: the context is current. GL checks the area against the
        // texture, and leaves the pixels past the target as they are.
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, texture.name(self));
            gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, at.x, at.y, size.w, size.h);
            gl.bind_texture(glow::TEXTURE_2D, None);
        };
    }

    /// Reads `size` pixels of the target from its bottom left corner, four
    /// bytes each, the bottom row first.
    /// # Errors
    /// When there are too many, or the context is not current any more.
    pub fn read_pixels(&self, size: [u32; 2]) -> Result<Vec<u8>, Error> {
        let [w, h] = signed(size)?;
        self.read_part(Rectangle::from_size((w, h).into()))
    }

    /// Reads `area` of the target, counted from its bottom left corner, as
    /// [`Current::read_pixels`] does.
    /// # Errors
    /// When it is too large, or the context is not current any more.
    pub fn read_part(&self, area: Rectangle<i32, Physical>) -> Result<Vec<u8>, Error> {
        let gl = self.gl()?;
        let (at, size) = (area.loc, area.size);
        let sides = [size.w, size.h].map(|side| u32::try_from(side).unwrap_or(0));
        let mut rgba = vec![0; bytes(sides)?];
        let into = glow::PixelPackData::Slice(Some(&mut rgba));
        let (w, h) = (size.w.max(0), size.h.max(0));
        // SAFETY: the context is current, and `rgba` has four bytes for each
        // pixel. GL writes rows without gaps, as nothing sets it otherwise.
        unsafe { gl.read_pixels(at.x, at.y, w, h, glow::RGBA, glow::UNSIGNED_BYTE, into) };
        Ok(rgba)
    }

    /// Makes what is drawn into see-through within `area`, counted from the
    /// bottom left.
    pub fn clear(&self, area: Rectangle<i32, Physical>) {
        self.scissor(Some(area));
        let Ok(gl) = self.gl() else { return };
        // SAFETY: the context is current.
        unsafe {
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
    }
}
