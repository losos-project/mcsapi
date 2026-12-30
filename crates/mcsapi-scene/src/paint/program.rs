//! The GL program behind the painter.

use mcsapi_canvas::Mesh as Triangles;
use mcsapi_gl::{Attribute, Blend, Current, Error, Given, Mesh, Numbers, Part, Uniform};
use mcsapi_nearest::Nearest;
use smithay::utils::{Physical, Rectangle, Size};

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

/// What a corner has, in the order [`Program::draw`] puts it there.
const ATTRIBUTES: [Attribute; 3] = [
    Attribute {
        name: "a_pos",
        numbers: Numbers::Two,
    },
    Attribute {
        name: "a_uv",
        numbers: Numbers::Two,
    },
    Attribute {
        name: "a_color",
        numbers: Numbers::FourParts,
    },
];

/// Draws triangles with a colour and a picture at each corner.
pub(super) struct Program {
    linked: mcsapi_gl::Program,
    screen: Uniform,
    mesh: Mesh,
}

impl Program {
    pub(super) fn new(gl: &Current<'_>) -> Result<Self, Error> {
        let linked = mcsapi_gl::Program::new(gl, VERTEX, FRAGMENT, &ATTRIBUTES)?;
        Ok(Self {
            screen: linked.uniform(gl, "u_screen"),
            linked,
            mesh: Mesh::new(gl, &ATTRIBUTES)?,
        })
    }

    /// Hands `meshes` to the graphics card, and draws `parts` of them.
    pub(super) fn draw<'a>(
        &self,
        gl: &Current<'_>,
        screen: [u32; 2],
        meshes: impl Iterator<Item = &'a Triangles>,
        parts: &[Part],
    ) -> Result<(), Error> {
        let (mut corners, mut indices, mut count) = (Vec::new(), Vec::new(), 0_u32);
        for mesh in meshes {
            for v in &mesh.vertices {
                for number in [v.pos.x, v.pos.y, v.uv.x, v.uv.y] {
                    corners.extend(number.to_ne_bytes());
                }
                corners.extend(v.color.to_array());
            }
            indices.extend(mesh.indices.iter().map(|index| index + count));
            count += Nearest::<u32>::nearest(mesh.vertices.len());
        }
        gl.viewport(Rectangle::from_size(Self::size(screen)));
        gl.blend(Blend::OverKeepingAlpha);
        let size: [f32; 2] = screen.map(Nearest::nearest);
        let numbers: [Given<'_>; 1] = [(&self.screen, &size)];
        let look = (&self.linked, &numbers[..]);
        self.mesh.draw(gl, look, &corners, &indices, parts)
    }

    /// The box given by its left, top, right and bottom, as far as it is on
    /// the screen, counted from the bottom left as GL does. None if it has no
    /// pixel there.
    pub(super) fn scissor(
        screen: [u32; 2],
        [left, top, right, bottom]: [i32; 4],
    ) -> Option<Rectangle<i32, Physical>> {
        let (w, h) = Self::size(screen).into();
        let (left, right) = (left.clamp(0, w), right.clamp(0, w));
        let (top, bottom) = (top.clamp(0, h), bottom.clamp(0, h));
        let size = (right - left, bottom - top);
        let shown = size.0 > 0 && size.1 > 0;
        shown.then(|| Rectangle::new((left, h - bottom).into(), size.into()))
    }

    fn size([w, h]: [u32; 2]) -> Size<i32, Physical> {
        (w.nearest(), h.nearest()).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_is_cut_to_the_screen_and_counted_from_its_bottom() {
        let cut = Program::scissor([100, 80], [-10, 10, 50, 30]);
        assert_eq!(cut, Some(Rectangle::new((0, 50).into(), (50, 20).into())));
        assert_eq!(Program::scissor([100, 80], [100, 0, 120, 80]), None);
        assert_eq!(Program::scissor([100, 80], [50, 0, 20, 80]), None);
    }
}
