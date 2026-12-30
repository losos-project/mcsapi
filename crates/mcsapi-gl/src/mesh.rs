//! Triangles that are new in every frame.

use std::ops::Range;

use glow::HasContext as _;
use smithay::utils::{Physical, Rectangle};

use crate::{
    Attribute, Current, Error, Given, Program, Texture,
    context::Owner,
    vertices::{check, layout, place},
};

/// Where triangles are put to be drawn: vertices, and indices that name them.
#[derive(Debug)]
pub struct Mesh {
    array: glow::VertexArray,
    corners: glow::Buffer,
    indices: glow::Buffer,
    /// How many bytes a vertex is.
    vertex: usize,
    owner: Owner,
}

/// Some of a mesh's triangles, which show one texture.
#[derive(Clone, Debug)]
pub struct Part {
    /// What they show.
    pub texture: Texture,
    /// They are drawn within this only, counted from the bottom left.
    pub within: Rectangle<i32, Physical>,
    /// Which of the indices they are.
    pub indices: Range<usize>,
}

impl Mesh {
    /// Makes room for triangles whose vertices have `attributes`.
    /// # Errors
    /// When the context has no vertex arrays or cannot make one.
    pub fn new(current: &Current<'_>, attributes: &[Attribute]) -> Result<Self, Error> {
        let gl = current.gl()?;
        // SAFETY: the context is current, and the objects are made in it.
        let (array, corners, indices) = unsafe {
            let array = gl.create_vertex_array().map_err(Error::Refused)?;
            let corners = gl.create_buffer().map_err(Error::Refused)?;
            let indices = gl.create_buffer().map_err(Error::Refused)?;
            (array, corners, indices)
        };
        // SAFETY: as above. Smithay draws with arrays of its own and expects
        // none here, so this one is only bound for as long as it is used.
        unsafe {
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(indices));
        }
        let vertex = Current::read_vertices(gl, attributes);
        Current::no_vertices(gl);
        Ok(Self {
            array,
            corners,
            indices,
            vertex,
            owner: current.owner(),
        })
    }

    /// Hands `corners`, whole vertices, and `indices`, three to a triangle,
    /// to GL, and draws `parts` of them with `program` and its `numbers`. A
    /// triangle is drawn whichever way its corners go round. A part whose
    /// indices are not all there is left out. The scissor stays on.
    /// # Errors
    /// When a vertex is cut short, an index names none, or the mesh is
    /// another context's. Then nothing is drawn.
    pub fn draw(
        &self,
        current: &Current<'_>,
        (program, numbers): (&Program, &[Given<'_>]),
        corners: &[u8],
        indices: &[u32],
        parts: &[Part],
    ) -> Result<(), Error> {
        check(corners, self.vertex, indices)?;
        let gl = current.gl_for(self.owner)?;
        current.use_program(gl, program, numbers);
        // SAFETY: the context is current and the objects are its own. GL
        // copies both slices, and any number is four bytes.
        unsafe {
            let (_, bytes, _) = indices.align_to::<u8>();
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::SCISSOR_TEST);
            gl.bind_vertex_array(Some(self.array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, corners, glow::STREAM_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.indices));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
        }
        for part in parts {
            let Some((count, start)) = place(&part.indices, indices.len()) else {
                continue;
            };
            let (at, size, kind) = (part.within.loc, part.within.size, glow::UNSIGNED_INT);
            // SAFETY: nothing but this ran since the context was checked. The
            // indices are among those above, and each names a vertex above.
            unsafe {
                gl.scissor(at.x, at.y, size.w, size.h);
                gl.bind_texture(glow::TEXTURE_2D, part.texture.name(current));
                gl.draw_elements(glow::TRIANGLES, count, kind, start);
            }
        }
        Current::no_vertices(gl);
        Ok(())
    }
}

/// The callers of these have checked that the context is current.
impl Current<'_> {
    /// Draws from no vertex array and no buffer.
    pub(crate) fn no_vertices(gl: &glow::Context) {
        // SAFETY: the context is current, and both take nothing.
        unsafe {
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
    }

    /// Reads `attributes` from the bound buffer for the bound array, and says
    /// how many bytes a vertex is.
    pub(crate) fn read_vertices(gl: &glow::Context, attributes: &[Attribute]) -> usize {
        let (starts, size) = layout(attributes);
        for (at, (Attribute { numbers, .. }, start)) in (0..).zip(starts) {
            let (count, kind, parts) = (numbers.count(), numbers.kind(), numbers.parts());
            // SAFETY: the context is current. With a buffer bound, `start` is
            // a place in it, which GL reads when it draws.
            unsafe {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_pointer_f32(at, count, kind, parts, size, start);
            }
        }
        size.unsigned_abs() as usize
    }
}
