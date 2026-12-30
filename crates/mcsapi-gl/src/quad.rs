//! A rectangle over the whole viewport.

use glow::HasContext as _;

use crate::{Attribute, Current, Error, Given, Numbers, Program, Texture, context::Owner};

/// Four corners, at one and minus one, that never change.
#[derive(Debug)]
pub struct Quad {
    array: glow::VertexArray,
    corners: glow::Buffer,
    owner: Owner,
}

impl Quad {
    /// The one attribute of its corners, called `name` by the shaders.
    #[must_use]
    pub const fn attribute(name: &'static str) -> Attribute {
        Attribute {
            name,
            numbers: Numbers::Two,
        }
    }

    /// Hands the corners to GL.
    /// # Errors
    /// When the context has no vertex arrays or cannot make one.
    pub fn new(current: &Current<'_>) -> Result<Self, Error> {
        let gl = current.gl()?;
        let corners: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let bytes: Vec<u8> = corners.iter().flat_map(|f| f.to_ne_bytes()).collect();
        // SAFETY: the context is current, and GL copies the bytes.
        let (array, corners) = unsafe {
            let array = gl.create_vertex_array().map_err(Error::Refused)?;
            let corners = gl.create_buffer().map_err(Error::Refused)?;
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
            (array, corners)
        };
        Current::read_vertices(gl, &[Self::attribute("")]);
        Current::no_vertices(gl);
        Ok(Self {
            array,
            corners,
            owner: current.owner(),
        })
    }

    /// Fills the viewport with what `program` makes of `texture` and
    /// `numbers`.
    pub fn draw(
        &self,
        current: &Current<'_>,
        program: &Program,
        texture: Texture,
        numbers: &[Given<'_>],
    ) {
        let Ok(gl) = current.gl_for(self.owner) else {
            return;
        };
        current.use_program(gl, program, numbers);
        // SAFETY: the context is current and the array is its own. It reads
        // four corners from a buffer that holds four and never changes.
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, texture.name(current));
            gl.bind_vertex_array(Some(self.array));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.bind_vertex_array(None);
        }
    }

    /// Forgets the corners.
    pub fn delete(self, current: &Current<'_>) {
        let Ok(gl) = current.gl_for(self.owner) else {
            return;
        };
        // SAFETY: the context is current, and both are its own.
        unsafe {
            gl.delete_vertex_array(self.array);
            gl.delete_buffer(self.corners);
        }
    }
}
