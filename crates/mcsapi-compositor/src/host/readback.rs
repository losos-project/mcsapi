//! Frames read back for [`mcsapi_shell::Command::Capture`] and
//! [`mcsapi_shell::Command::CaptureWith`], and the captures they answer.

use super::Host;
use mcsapi_shell::{Capture, Shell};

/// Optional frame captures read back during one render pass.
#[derive(Default)]
pub(super) struct FrameCaptures {
    /// Full frame including the Enhanced Assistance overlay and cursors.
    pub(super) full: Option<Capture>,
    /// The frame before the Enhanced Assistance overlay and agent cursor go on it.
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
        for request in std::mem::take(&mut self.agent.captures) {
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
