//! Making, filling and binding textures.

use glow::HasContext as _;

use crate::{Current, Error, context::Owner};

/// A texture. A copy of it is the same texture, so deleting one deletes all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Texture {
    name: glow::Texture,
    owner: Owner,
}

/// What a texture shows past its edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// Its last pixels.
    Clamp,
    /// Itself again.
    Repeat,
}

impl Edge {
    fn wrap(self) -> u32 {
        match self {
            Self::Clamp => glow::CLAMP_TO_EDGE,
            Self::Repeat => glow::REPEAT,
        }
    }
}

/// A picture's rows, top to bottom, four premultiplied bytes to a pixel.
#[derive(Clone, Copy, Debug)]
pub struct Pixels<'a> {
    /// Width and height.
    pub size: [u32; 2],
    /// Four bytes a pixel, row by row.
    pub rgba: &'a [u8],
}

impl Pixels<'_> {
    /// Its size as GL counts, if all of its bytes are there.
    fn checked(&self) -> Result<[i32; 2], Error> {
        let size = signed(self.size)?;
        let needs = bytes(self.size)?;
        let has = self.rgba.len();
        if has < needs {
            return Err(Error::TooFewBytes { has, needs });
        }
        Ok(size)
    }
}

/// `size` in the numbers GL counts with.
pub(crate) fn signed(size: [u32; 2]) -> Result<[i32; 2], Error> {
    let [w, h] = size.map(i32::try_from);
    w.and_then(|w| Ok([w, h?]))
        .map_err(|_| Error::TooLarge(size[0], size[1]))
}

/// How many bytes a picture of `size` has, at four a pixel.
pub(crate) fn bytes([w, h]: [u32; 2]) -> Result<usize, Error> {
    (w as usize)
        .checked_mul(h as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(Error::TooLarge(w, h))
}

impl Texture {
    /// A texture of the picture's size, filled with it.
    /// # Errors
    /// When bytes are missing or the context cannot make a texture.
    pub fn new(gl: &Current<'_>, pixels: Pixels<'_>, past: Edge) -> Result<Self, Error> {
        let sides = pixels.checked()?;
        let texture = Self::bound(gl, past)?;
        gl.store(sides, glow::RGBA, Some(pixels.rgba))?;
        gl.bind(None);
        Ok(texture)
    }

    /// An empty texture without alpha.
    /// # Errors
    /// When the context cannot make a texture.
    pub fn opaque(gl: &Current<'_>, size: [u32; 2], past: Edge) -> Result<Self, Error> {
        Self::empty(gl, size, past, glow::RGB)
    }

    /// An empty texture with alpha.
    /// # Errors
    /// When the context cannot make a texture.
    pub fn transparent(gl: &Current<'_>, size: [u32; 2], past: Edge) -> Result<Self, Error> {
        Self::empty(gl, size, past, glow::RGBA)
    }

    fn empty(gl: &Current<'_>, size: [u32; 2], past: Edge, format: u32) -> Result<Self, Error> {
        let sides = signed(size)?;
        let texture = Self::bound(gl, past)?;
        gl.store(sides, format, None)?;
        gl.bind(None);
        Ok(texture)
    }

    /// A bound texture with no picture yet, drawn smoothly at any size.
    fn bound(current: &Current<'_>, past: Edge) -> Result<Self, Error> {
        let gl = current.gl()?;
        // SAFETY: the context is current.
        let name = unsafe { gl.create_texture() }.map_err(Error::Refused)?;
        let texture = Self {
            name,
            owner: current.owner(),
        };
        current.bind(Some(texture));
        for (param, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, past.wrap()),
            (glow::TEXTURE_WRAP_T, past.wrap()),
        ] {
            // SAFETY: the context is current.
            unsafe { gl.tex_parameter_i32(glow::TEXTURE_2D, param, value.cast_signed()) };
        }
        Ok(texture)
    }

    /// Shows `pixels` in its top left corner instead of what was there.
    /// # Errors
    /// When bytes are missing, or the texture is another context's.
    pub fn fill(self, current: &Current<'_>, pixels: Pixels<'_>) -> Result<(), Error> {
        let [w, h] = pixels.checked()?;
        let gl = current.gl_for(self.owner)?;
        current.bind(Some(self));
        let data = glow::PixelUnpackData::Slice(Some(pixels.rgba));
        let (target, format, kind) = (glow::TEXTURE_2D, glow::RGBA, glow::UNSIGNED_BYTE);
        // SAFETY: the context is current, and `checked` found all the bytes
        // GL reads. It reads rows without gaps: Smithay puts the unpack
        // settings back after each of its uploads.
        unsafe { gl.tex_sub_image_2d(target, 0, 0, 0, w, h, format, kind, data) };
        current.bind(None);
        Ok(())
    }

    /// Forgets the texture.
    pub fn delete(self, gl: &Current<'_>) {
        let Ok(gl) = gl.gl_for(self.owner) else {
            return;
        };
        // SAFETY: the context is current, and GL ignores a name of nothing.
        unsafe { gl.delete_texture(self.name) };
    }

    /// Its name, in the context it is of.
    pub(crate) fn name(self, gl: &Current<'_>) -> Option<glow::Texture> {
        (self.owner == gl.owner()).then_some(self.name)
    }
}

impl Current<'_> {
    /// Fills and copies into `texture`, or into none.
    pub(crate) fn bind(&self, texture: Option<Texture>) {
        let Ok(gl) = self.gl() else { return };
        let name = texture.and_then(|texture| texture.name(self));
        // SAFETY: the context is current, and the texture is its own.
        unsafe { gl.bind_texture(glow::TEXTURE_2D, name) };
    }

    /// Gives the bound texture its size and the picture `rgba`, which the
    /// caller has checked to have all its bytes, or else room for one.
    fn store(&self, [w, h]: [i32; 2], format: u32, rgba: Option<&[u8]>) -> Result<(), Error> {
        let gl = self.gl()?;
        let data = glow::PixelUnpackData::Slice(rgba);
        let inside = format.cast_signed();
        let (target, kind) = (glow::TEXTURE_2D, glow::UNSIGNED_BYTE);
        // SAFETY: the context is current, and the caller found all the bytes
        // GL reads. It reads them without gaps, as in `Texture::fill`.
        unsafe { gl.tex_image_2d(target, 0, inside, w, h, 0, format, kind, data) };
        Ok(())
    }
}
