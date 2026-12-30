//! The frame read back.

use mcsapi_gl::{Current, Error};
use mcsapi_shell::Capture;

/// Reads the bound framebuffer back as top-to-bottom RGBA rows.
/// # Errors
/// When the context is not current any more, or the frame is too large.
pub fn read_frame(gl: &Current<'_>, [w, h]: [u32; 2]) -> Result<Capture, Error> {
    let row = w as usize * 4;
    let rgba = gl.read_pixels([w, h])?;
    // GL rows run bottom to top; the framebuffer's alpha is meaningless.
    let mut flipped = Vec::with_capacity(rgba.len());
    for line in rgba.chunks_exact(row).rev() {
        let (pixels, _) = line.as_chunks::<4>();
        flipped.extend(pixels.iter().flat_map(|p| [p[0], p[1], p[2], 255]));
    }
    Ok(Capture {
        width: w,
        height: h,
        rgba: flipped,
    })
}
