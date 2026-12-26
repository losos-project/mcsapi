//! The GL program behind the painter.

use std::ops::Range;

use glow::HasContext as _;
use mcsapi_canvas::Mesh;
use mcsapi_nearest::Nearest;

use crate::shader;

const VERTEX: &str = "#version 100
precision highp float;
attribute vec2 a_pos;
attribute vec2 a_uv;
attribute vec4 a_color;
uniform vec2 u_screen;
varying vec2 v_uv;
varying vec4 v_color;
void main() {
    vec2 at = a_pos / u_screen * 2.0 - 1.0;
    gl_Position = vec4(at.x, -at.y, 0.0, 1.0);
    v_uv = a_uv;
    v_color = a_color;
}";

const FRAGMENT: &str = "#version 100
precision mediump float;
varying highp vec2 v_uv;
varying vec4 v_color;
uniform sampler2D u_picture;
void main() {
    gl_FragColor = v_color * texture2D(u_picture, v_uv);
}";

/// A corner's attributes: how many numbers each is, of which kind, whether
/// they are parts of one, and after how many bytes it starts.
const ATTRIBUTES: [(&str, i32, u32, bool, i32); 3] = [
    ("a_pos", 2, glow::FLOAT, false, 0),
    ("a_uv", 2, glow::FLOAT, false, 8),
    ("a_color", 4, glow::UNSIGNED_BYTE, true, 16),
];

/// How many bytes a corner is.
const CORNER: i32 = 20;

/// Draws triangles with a colour and a picture at each corner.
pub(super) struct Program {
    linked: glow::Program,
    screen: Option<glow::UniformLocation>,
    array: glow::VertexArray,
    corners: glow::Buffer,
    indices: glow::Buffer,
}

impl Program {
    /// # Safety
    ///
    /// A GL context must be current.
    pub(super) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let names = ATTRIBUTES.map(|(name, ..)| name);
        // SAFETY: the caller guarantees a current context.
        unsafe {
            let program = shader::link(gl, VERTEX, FRAGMENT, &names)?;
            let array = gl.create_vertex_array()?;
            let (corners, indices) = (gl.create_buffer()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(indices));
            for (at, (_, count, kind, parts, start)) in (0..).zip(ATTRIBUTES) {
                gl.enable_vertex_attrib_array(at);
                gl.vertex_attrib_pointer_f32(at, count, kind, parts, CORNER, start);
            }
            gl.bind_vertex_array(None);
            Ok(Self {
                screen: gl.get_uniform_location(program, "u_screen"),
                linked: program,
                array,
                corners,
                indices,
            })
        }
    }

    /// Hands `meshes` to the graphics card and gets ready to draw them.
    ///
    /// # Safety
    ///
    /// The context the program was made in must be current.
    pub(super) unsafe fn load<'a>(
        &self,
        gl: &glow::Context,
        screen: [u32; 2],
        meshes: impl Iterator<Item = &'a Mesh>,
    ) {
        let (mut corners, mut indices, mut count) = (Vec::new(), Vec::new(), 0_u32);
        for mesh in meshes {
            for v in &mesh.vertices {
                for number in [v.pos.x, v.pos.y, v.uv.x, v.uv.y] {
                    corners.extend(number.to_ne_bytes());
                }
                corners.extend(v.color.to_array());
            }
            for index in &mesh.indices {
                indices.extend((index + count).to_ne_bytes());
            }
            count += Nearest::<u32>::nearest(mesh.vertices.len());
        }
        let [w, h] = screen.map(Nearest::nearest);
        let [width, height] = screen.map(Nearest::nearest);
        // SAFETY: the caller guarantees the context.
        unsafe {
            gl.viewport(0, 0, w, h);
            gl.enable(glow::SCISSOR_TEST);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE_MINUS_DST_ALPHA,
                glow::ONE,
            );
            gl.disable(glow::CULL_FACE);
            gl.use_program(Some(self.linked));
            gl.uniform_2_f32(self.screen.as_ref(), width, height);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(self.array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &corners, glow::STREAM_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.indices));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &indices, glow::STREAM_DRAW);
        }
    }

    /// Draws some of what was loaded, within a box given by its left, top,
    /// right and bottom.
    ///
    /// # Safety
    ///
    /// As [`Program::load`], which must have come right before.
    pub(super) unsafe fn draw(
        gl: &glow::Context,
        screen: [u32; 2],
        [left, top, right, bottom]: [i32; 4],
        texture: glow::Texture,
        indices: Range<usize>,
    ) {
        let [w, h] = screen.map(Nearest::nearest);
        let (left, right) = (left.clamp(0, w), right.clamp(0, w));
        let (top, bottom) = (top.clamp(0, h), bottom.clamp(0, h));
        let size = (right - left, bottom - top);
        if size.0 <= 0 || size.1 <= 0 {
            return;
        }
        // SAFETY: the caller guarantees the context, and the range is of
        // indices that `load` uploaded.
        unsafe {
            gl.scissor(left, h - bottom, size.0, size.1);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.draw_elements(
                glow::TRIANGLES,
                indices.len().nearest(),
                glow::UNSIGNED_INT,
                (indices.start * size_of::<u32>()).nearest(),
            );
        }
    }
}
