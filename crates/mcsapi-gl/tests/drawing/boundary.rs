//! What a caller can get wrong, and that nothing worse than an error comes
//! of it.

use mcsapi_gl::{Edge, Error, Gl, Mesh, Pixels, Program, Quad, Texture, write_part};
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{Offscreen, gles::GlesTexture},
    },
    utils::Rectangle,
};

use super::{drawn, renderer};

const VERTEX: &str = "#version 100
attribute vec2 a_pos;
void main() { gl_Position = vec4(a_pos, 0.0, 1.0); }";

const FRAGMENT: &str = "#version 100
void main() { gl_FragColor = vec4(1.0); }";

#[test]
fn a_picture_with_missing_bytes_is_refused() {
    drawn(|gl| {
        let short = Pixels {
            size: [2, 2],
            rgba: &[0; 15],
        };
        let refused = Texture::new(gl, short, Edge::Clamp);
        assert!(matches!(
            refused,
            Err(Error::TooFewBytes { has: 15, needs: 16 })
        ));
        let whole = Pixels {
            rgba: &[0; 16],
            ..short
        };
        let texture = Texture::new(gl, whole, Edge::Clamp).unwrap();
        assert!(texture.fill(gl, short).is_err());
        assert!(texture.fill(gl, whole).is_ok());
        let huge = Texture::opaque(gl, [u32::MAX, 1], Edge::Clamp);
        assert!(matches!(huge, Err(Error::TooLarge(..))));
        assert!(gl.read_pixels([u32::MAX, u32::MAX]).is_err());
    });
}

#[test]
fn vertices_that_are_not_there_are_not_drawn() {
    drawn(|gl| {
        let corner = Quad::attribute("a_pos");
        let mesh = Mesh::new(gl, &[corner]).unwrap();
        let program = Program::new(gl, VERTEX, FRAGMENT, &[corner]).unwrap();
        let draw =
            |corners: &[u8], indices: &[u32]| mesh.draw(gl, (&program, &[]), corners, indices, &[]);
        let past = draw(&[0; 24], &[0, 1, 3]);
        assert!(matches!(past, Err(Error::NoSuchVertex { index: 3, .. })));
        let cut = draw(&[0; 23], &[0, 1, 1]);
        assert!(matches!(cut, Err(Error::CutVertex { .. })));
        assert!(draw(&[], &[]).is_ok());
    });
}

#[test]
fn a_shader_that_does_not_compile_says_why() {
    drawn(|gl| {
        let refused = Program::new(gl, "no shader", "nor this", &[]);
        assert!(matches!(refused, Err(Error::Refused(why)) if why.starts_with("shader: ")));
    });
}

#[test]
fn a_context_uses_only_its_own_objects() {
    let (Some(mut one), Some(mut other)) = (renderer(), renderer()) else {
        return;
    };
    let gl_one = Gl::load(&mut one).unwrap();
    let gl_other = Gl::load(&mut other).unwrap();
    assert!(matches!(
        gl_one.outside_frame(&mut other),
        Err(Error::AnotherRenderer)
    ));
    let white = Pixels {
        size: [1, 1],
        rgba: &[255; 4],
    };
    let in_one = gl_one.outside_frame(&mut one).unwrap();
    let texture = Texture::new(&in_one, white, Edge::Clamp).unwrap();
    let corner = [Quad::attribute("a_pos")];
    let mesh = Mesh::new(&in_one, &corner).unwrap();
    let program = Program::new(&in_one, VERTEX, FRAGMENT, &corner).unwrap();
    let in_other = gl_other.outside_frame(&mut other).unwrap();
    assert!(matches!(
        texture.fill(&in_other, white),
        Err(Error::AnotherContext)
    ));
    let drawn = mesh.draw(&in_other, (&program, &[]), &[], &[], &[]);
    assert!(matches!(drawn, Err(Error::AnotherContext)));
    // The other context took this one's place, so nothing is done in it.
    assert!(matches!(
        texture.fill(&in_one, white),
        Err(Error::NotCurrent)
    ));
    assert!(matches!(in_one.read_pixels([1, 1]), Err(Error::NotCurrent)));
    assert!(
        texture
            .fill(&gl_one.outside_frame(&mut one).unwrap(), white)
            .is_ok()
    );
}

#[test]
fn a_part_of_smithays_texture_takes_only_as_many_bytes_as_it_has() {
    let Some(mut renderer) = renderer() else {
        return;
    };
    let texture: GlesTexture = renderer
        .create_buffer(Fourcc::Abgr8888, (4, 4).into())
        .unwrap();
    let area = Rectangle::new((1, 1).into(), (2, 2).into());
    assert!(write_part(&mut renderer, &texture, area, &[0; 16]).is_ok());
    assert!(write_part(&mut renderer, &texture, area, &[0; 15]).is_err());
}
