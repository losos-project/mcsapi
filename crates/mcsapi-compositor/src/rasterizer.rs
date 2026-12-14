//! Telling a software rasterizer from a GPU by the name GL gives it.
//!
//! Where the processor draws (Mesa's llvmpipe, which is what the desktop runs
//! on by default and wherever a machine has no 3D), cost follows the pixels
//! shaded and the texture taps taken per pixel, which a GPU takes in its
//! stride. A few passes are drawn in a cheaper way there, with the same
//! picture to the eye.

use glow::HasContext as _;

/// Whether a GL renderer string names a software rasterizer.
pub(crate) fn is_software(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["llvmpipe", "softpipe", "swrast", "swiftshader"]
        .iter()
        .any(|s| name.contains(s))
}

/// Whether the current context draws on the processor.
///
/// # Safety
///
/// A GL context must be current.
pub(crate) unsafe fn drawing_in_software(gl: &glow::Context) -> bool {
    // SAFETY: the caller guarantees a current context.
    is_software(&unsafe { gl.get_parameter_string(glow::RENDERER) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_rasterizers_are_told_from_gpus() {
        assert!(is_software("llvmpipe (LLVM 19.1.7, 256 bits)"));
        assert!(is_software("Software Rasterizer (swrast)"));
        assert!(is_software("SwiftShader Device"));
        assert!(!is_software("AMD Radeon RX 7600 (radeonsi, navi33)"));
        assert!(!is_software("Mesa Intel(R) UHD Graphics 770 (ADL-S GT1)"));
    }
}
