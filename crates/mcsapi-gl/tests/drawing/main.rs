//! Drawing in a real context, without a window or a graphics card: Mesa's
//! llvmpipe. Where EGL cannot give one, the tests say so and check nothing.

mod boundary;
mod pictures;
mod times;

use mcsapi_gl::{Current, Edge, Framebuffer, Gl, Texture};
use smithay::backend::{
    egl::{EGLContext, EGLDisplay, native::EGLSurfacelessDisplay},
    renderer::gles::GlesRenderer,
};

/// A renderer that draws nowhere, or none where EGL has no such display.
fn renderer() -> Option<GlesRenderer> {
    // SAFETY: only Smithay opens displays here, and none is ended otherwise.
    let display = unsafe { EGLDisplay::new(EGLSurfacelessDisplay) };
    let context = display
        .map_err(|e| e.to_string())
        .and_then(|display| EGLContext::new(&display).map_err(|e| e.to_string()));
    match context {
        // SAFETY: the context is new and used by this renderer alone.
        Ok(context) => Some(unsafe { GlesRenderer::new(context) }.expect("a renderer")),
        Err(error) => {
            eprintln!("not checked, as there is no EGL to draw with: {error}");
            None
        }
    }
}

/// Draws into a texture of 4 by 4 pixels and gives what it shows then.
fn drawn(draw: impl FnOnce(&Current<'_>)) -> Option<Vec<[u8; 4]>> {
    let mut renderer = renderer()?;
    let gl = Gl::load(&mut renderer).unwrap();
    let gl = gl.outside_frame(&mut renderer).unwrap();
    let canvas = Texture::opaque(&gl, [4, 4], Edge::Clamp).unwrap();
    let framebuffer = Framebuffer::new(&gl).unwrap();
    gl.draw_into(framebuffer.target());
    gl.draw_into_texture(canvas, (4, 4).into());
    draw(&gl);
    let rgba = gl.read_pixels([4, 4]).unwrap();
    Some(rgba.as_chunks::<4>().0.to_vec())
}
