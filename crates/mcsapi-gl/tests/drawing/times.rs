//! How long drawing took, by the clock of what drew.

use std::time::{Duration, Instant};

use mcsapi_gl::{Edge, Framebuffer, Gl, Texture, Timer};
use smithay::utils::Rectangle;

#[test]
fn a_timer_tells_later_how_long_drawing_took() {
    let Some(mut renderer) = super::renderer() else {
        return;
    };
    let gl = Gl::load(&mut renderer).unwrap();
    let gl = gl.outside_frame(&mut renderer).unwrap();
    let mut timer = match Timer::new(&gl) {
        Ok(timer) => timer,
        Err(error) => return eprintln!("not checked: {error}"),
    };
    let canvas = Texture::opaque(&gl, [2048, 2048], Edge::Clamp).unwrap();
    let framebuffer = Framebuffer::new(&gl).unwrap();
    gl.draw_into(framebuffer.target());
    gl.draw_into_texture(canvas, (2048, 2048).into());
    assert_eq!(timer.told(&gl), Duration::ZERO);

    let began = Instant::now();
    let mut took = Duration::ZERO;
    while took.is_zero() && began.elapsed() < Duration::from_secs(5) {
        timer.start(&gl);
        gl.clear(Rectangle::from_size((2048, 2048).into()));
        timer.stop(&gl);
        // Waits for the drawing, which nothing else here does.
        gl.read_pixels([1, 1]).unwrap();
        took = timer.told(&gl);
    }
    assert!(!took.is_zero());
    assert!(took <= began.elapsed(), "{took:?}");
}
