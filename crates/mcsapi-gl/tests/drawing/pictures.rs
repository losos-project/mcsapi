//! That what is drawn is what was asked for.

use mcsapi_gl::{
    Attribute, Blend, Current, Edge, Mesh, Numbers, Part, Pixels, Program, Quad, Texture,
};
use smithay::utils::Rectangle;

use super::drawn;

/// Red, green, blue and white.
const FOUR: [[u8; 4]; 4] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 255, 255],
];

const PICTURE: &str = "#version 100
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_picture;
uniform vec4 u_tint;
void main() { gl_FragColor = texture2D(u_picture, v_uv) * u_tint; }";

/// A program that shows the bound picture over the viewport.
fn picture_program(gl: &Current<'_>) -> Program {
    let vertex = "#version 100
attribute vec2 a_pos;
varying vec2 v_uv;
void main() { v_uv = a_pos * 0.5 + 0.5; gl_Position = vec4(a_pos, 0.0, 1.0); }";
    Program::new(gl, vertex, PICTURE, &[Quad::attribute("a_pos")]).unwrap()
}

#[test]
fn a_quad_shows_a_texture_tinted() {
    let Some(shown) = drawn(|gl| {
        let pixels = Pixels {
            size: [2, 2],
            rgba: FOUR.as_flattened(),
        };
        let texture = Texture::new(gl, pixels, Edge::Clamp).unwrap();
        let program = picture_program(gl);
        let quad = Quad::new(gl).unwrap();
        let tint = program.uniform(gl, "u_tint");
        gl.blend(Blend::Off);
        quad.draw(gl, &program, texture, &[(&tint, &[1.0, 1.0, 0.0, 1.0])]);
    }) else {
        return;
    };
    // The bottom row first, and no blue.
    assert_eq!(shown[0], [255, 0, 0, 255]);
    assert_eq!(shown[3], [0, 255, 0, 255]);
    assert_eq!(shown[12], [0, 0, 0, 255]);
    assert_eq!(shown[15], [255, 255, 0, 255]);
}

#[test]
fn a_mesh_draws_the_triangles_asked_for_within_the_scissor() {
    let attributes = [
        Attribute {
            name: "a_pos",
            numbers: Numbers::Two,
        },
        Attribute {
            name: "a_color",
            numbers: Numbers::FourParts,
        },
    ];
    let vertex = "#version 100
attribute vec2 a_pos;
attribute vec4 a_color;
varying vec4 v_color;
void main() { v_color = a_color; gl_Position = vec4(a_pos, 0.0, 1.0); }";
    let fragment = "#version 100
precision mediump float;
varying vec4 v_color;
void main() { gl_FragColor = v_color; }";
    let Some(shown) = drawn(|gl| {
        let program = Program::new(gl, vertex, fragment, &attributes).unwrap();
        let mesh = Mesh::new(gl, &attributes).unwrap();
        // One triangle over everything in red, and the same in green.
        let mut corners = Vec::new();
        for color in [FOUR[0], FOUR[1]] {
            for [x, y] in [[-1.0_f32, -1.0], [3.0, -1.0], [-1.0, 3.0]] {
                corners.extend([x, y].iter().flat_map(|side| side.to_ne_bytes()));
                corners.extend(color);
            }
        }
        gl.blend(Blend::Over);
        let white = Pixels {
            size: [1, 1],
            rgba: &[255; 4],
        };
        let white = Texture::new(gl, white, Edge::Clamp).unwrap();
        let part = |within, indices| Part {
            texture: white,
            within,
            indices,
        };
        let parts = [
            part(Rectangle::from_size((4, 4).into()), 0..3),
            part(Rectangle::new((1, 0).into(), (1, 1).into()), 3..6),
            // Past the last index, so not drawn.
            part(Rectangle::from_size((4, 4).into()), 3..7),
        ];
        mesh.draw(gl, (&program, &[]), &corners, &[0, 1, 2, 3, 4, 5], &parts)
            .unwrap();
    }) else {
        return;
    };
    let mut expected = vec![FOUR[0]; 16];
    expected[1] = FOUR[1];
    assert_eq!(shown, expected);
}

#[test]
fn the_target_is_copied_into_a_texture_and_back() {
    let Some(shown) = drawn(|gl| {
        let program = picture_program(gl);
        let quad = Quad::new(gl).unwrap();
        let tint = program.uniform(gl, "u_tint");
        let show = |texture| quad.draw(gl, &program, texture, &[(&tint, &[1.0; 4])]);
        let blue = Pixels {
            size: [1, 1],
            rgba: &FOUR[2],
        };
        show(Texture::new(gl, blue, Edge::Repeat).unwrap());
        let copy = Texture::opaque(gl, [4, 4], Edge::Clamp).unwrap();
        gl.copy_into(copy, Rectangle::from_size((4, 4).into()));
        // Red over it, and then the copy of the blue.
        let red = Texture::new(gl, blue, Edge::Clamp).unwrap();
        let rgba = &FOUR[0];
        red.fill(gl, Pixels { size: [1, 1], rgba }).unwrap();
        show(red);
        assert_eq!(gl.read_pixels([1, 1]).unwrap(), FOUR[0]);
        show(copy);
    }) else {
        return;
    };
    assert_eq!(shown, vec![FOUR[2]; 16]);
}
