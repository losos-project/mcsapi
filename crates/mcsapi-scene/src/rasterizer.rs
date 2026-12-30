//! Telling a software rasterizer from a GPU by the name GL gives it.
//!
//! Where the processor draws (Mesa's llvmpipe, which is what the desktop runs
//! on by default and wherever a machine has no 3D), cost follows the pixels
//! shaded and the texture taps taken per pixel, which a GPU takes in its
//! stride. A few passes are drawn in a cheaper way there, with the same
//! picture to the eye.

/// Whether a GL renderer string names a software rasterizer.
#[must_use]
pub fn is_software(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["llvmpipe", "softpipe", "swrast", "swiftshader"]
        .iter()
        .any(|s| name.contains(s))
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
