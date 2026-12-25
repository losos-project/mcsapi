//! The frame read back.

use mcsapi_nearest::Nearest as _;
use mcsapi_shell::Capture;

/// Reads the bound framebuffer back as top-to-bottom RGBA rows.
#[must_use]
pub fn read_frame(gl: &glow::Context, [w, h]: [u32; 2]) -> Capture {
    use glow::HasContext as _;
    let row = w as usize * 4;
    let mut rgba = vec![0; row * h as usize];
    // SAFETY: the buffer holds exactly w×h RGBA pixels and the frame's
    // context is current.
    unsafe {
        gl.read_pixels(
            0,
            0,
            w.nearest(),
            h.nearest(),
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut rgba)),
        );
    }
    // GL rows run bottom to top; the framebuffer's alpha is meaningless.
    let mut flipped = Vec::with_capacity(rgba.len());
    for line in rgba.chunks_exact(row).rev() {
        let (pixels, _) = line.as_chunks::<4>();
        flipped.extend(pixels.iter().flat_map(|p| [p[0], p[1], p[2], 255]));
    }
    Capture {
        width: w,
        height: h,
        rgba: flipped,
    }
}
