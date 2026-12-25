//! Frames read back for [`crate::Command::Capture`] and
//! [`crate::Command::CaptureWith`], and the captures they answer.

use super::Host;
use crate::{Capture, Shell};

/// Optional frame captures read back during one render pass.
#[derive(Default)]
pub(super) struct FrameCaptures {
    /// Full frame including the Skydive overlay and cursors.
    pub(super) full: Option<Capture>,
    /// The frame before the Skydive overlay and agent cursor go on it.
    pub(super) clean: Option<Capture>,
}

impl<S: Shell> Host<S> {
    /// Passes a drawn frame, or why it failed, to every waiting capture.
    pub(super) fn answer_captures(&mut self, drawn: Result<FrameCaptures, String>) {
        let (full, clean) = match drawn {
            Ok(captures) => (captures.full.map(Ok), captures.clean.map(Ok)),
            Err(e) => {
                tracing::error!(error = %e, "render failed");
                (Some(Err(e.clone())), Some(Err(e)))
            }
        };
        if full.is_none() && clean.is_none() {
            return;
        }
        for request in std::mem::take(&mut self.captures) {
            let frame = if request.exclude_overlay {
                clean.clone().or_else(|| full.clone())
            } else {
                full.clone()
            };
            if let Some(frame) = frame {
                self.shell.captured(request.id, frame);
            }
        }
    }
}

/// Reads the bound framebuffer back as top-to-bottom RGBA rows.
pub(super) fn read_frame(gl: &glow::Context, [w, h]: [u32; 2]) -> Capture {
    use glow::HasContext as _;
    let row = w as usize * 4;
    let mut rgba = vec![0; row * h as usize];
    // SAFETY: the buffer holds exactly w×h RGBA pixels and the frame's
    // context is current.
    unsafe {
        gl.read_pixels(
            0,
            0,
            w as i32,
            h as i32,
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
