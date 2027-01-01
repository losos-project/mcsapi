//! A frame reaching the screen.

use smithay::{
    backend::drm::{DrmEventMetadata, DrmEventTime},
    reexports::{
        drm::control::crtc,
        wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind,
    },
    utils::{Monotonic, Time},
};
use tracing::warn;

use super::Kms;

impl Kms {
    /// A vblank on `crtc`: its queued buffer is on screen. `now` stands in
    /// for a timestamp the kernel took on another clock. Says whether the
    /// display missed a frame it can take now.
    pub fn vblank(
        &mut self,
        crtc: crtc::Handle,
        metadata: Option<DrmEventMetadata>,
        now: Time<Monotonic>,
    ) -> bool {
        let Some(i) = self.displays.iter().position(|d| d.crtc() == crtc) else {
            return false;
        };
        let refresh_mhz = self.refresh_mhz;
        let display = &mut self.displays[i];
        let behind = std::mem::take(&mut display.behind);
        // The frame waiting for this flip is on screen, so the GPU has read
        // every client buffer it drew (see `in_flight`). Smithay then flips
        // the frame queued behind it, if there is one.
        match display.surface.frame_submitted() {
            Ok(Some(())) => {
                let Some(mut feedback) = display.queued.pop_front().and_then(|q| q.feedback) else {
                    return behind;
                };
                let (time, seq, clock) = match metadata {
                    Some(DrmEventMetadata {
                        time: DrmEventTime::Monotonic(time),
                        sequence,
                    }) => (time.into(), sequence, Kind::HwClock),
                    Some(DrmEventMetadata { sequence, .. }) => (now, sequence, Kind::empty()),
                    None => (now, 0, Kind::empty()),
                };
                feedback.presented(
                    time,
                    mcsapi_scene::refresh::refresh(refresh_mhz, false),
                    u64::from(seq),
                    Kind::Vsync | Kind::HwCompletion | clock,
                );
            }
            Ok(None) => {}
            Err(e) => {
                warn!(error = %e, "page flip failed");
                display.queued.pop_front();
                // The queued frame's flip is what failed, and the surface
                // dropped it. The GPU may still be drawing it, so its
                // client buffers ride with the next frame instead.
                if let Some(lost) = display.queued.pop_front() {
                    self.in_flight.take_over(lost.elements);
                }
            }
        }
        behind
    }
}
