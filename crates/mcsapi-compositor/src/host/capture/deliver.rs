//! Answering the captures that wait for a frame, once it is drawn.

use std::time::Duration;

use smithay::{
    reexports::{
        wayland_protocols::ext::image_copy_capture::v1::server::ext_image_copy_capture_frame_v1::FailureReason,
        wayland_protocols_wlr::screencopy::v1::server::zwlr_screencopy_frame_v1,
        wayland_server::protocol::wl_output::Transform,
    },
    utils::{Clock, Monotonic, Rectangle},
    wayland::dmabuf::get_dmabuf,
};

use super::{
    super::Host,
    Drawn, Source, Target,
    shm::{fits, write},
};
use crate::{Capture, Shell};

/// Seconds (split in two) and nanoseconds of the monotonic clock now.
fn timestamp() -> (u32, u32, u32) {
    let now = Duration::from(Clock::<Monotonic>::new().now());
    let secs = now.as_secs();
    ((secs >> 32) as u32, secs as u32, now.subsec_nanos())
}

impl<S: Shell + 'static> Host<S> {
    /// Fills the captures that wait for this frame: `bare` was read before
    /// the pointer was drawn, `with_cursor` after, and dma-bufs were drawn
    /// into during it.
    pub(in crate::host) fn deliver_captures(
        &mut self,
        bare: Option<&Capture>,
        with_cursor: Option<&Capture>,
    ) {
        let (sec_hi, sec_lo, nsec) = timestamp();
        let pending = std::mem::take(&mut self.screen_capture.pending);
        for request in pending {
            let frame = if request.cursor { with_cursor } else { bare };
            let rect = match (request.region, self.capture_rect(request.source)) {
                (_, None) => {
                    // A window that is not on screen waits; anything else
                    // has nothing to show any more.
                    if matches!(request.source, Source::Window(id) if self.windows.contains_key(&id))
                    {
                        self.screen_capture.pending.push(request);
                    } else {
                        fail(&request.target, FailureReason::Stopped);
                    }
                    continue;
                }
                (Some(region), Some(_)) => region,
                (None, Some(rect)) => rect,
            };
            if !fits(&request.buffer, (rect.size.w, rect.size.h)) {
                fail(&request.target, FailureReason::BufferConstraints);
                continue;
            }
            if let Some(alone) = &request.alone {
                if !write(&request.buffer, alone, Rectangle::from_size(rect.size)) {
                    fail(&request.target, FailureReason::Unknown);
                    continue;
                }
            } else if get_dmabuf(&request.buffer).is_ok()
                || matches!(request.source, Source::Window(id) if self.drawn_alone(id))
            {
                match request.drawn {
                    Drawn::Done => {}
                    Drawn::Failed => {
                        fail(&request.target, FailureReason::BufferConstraints);
                        continue;
                    }
                    Drawn::Not => {
                        self.screen_capture.pending.push(request);
                        continue;
                    }
                }
            } else {
                let Some(frame) = frame else {
                    self.screen_capture.pending.push(request);
                    continue;
                };
                if !write(&request.buffer, frame, rect) {
                    fail(&request.target, FailureReason::Unknown);
                    continue;
                }
            }
            let (w, h) = (rect.size.w, rect.size.h);
            match request.target {
                Target::Ext(frame) => {
                    frame.transform(Transform::Normal);
                    frame.damage(0, 0, w, h);
                    frame.presentation_time(sec_hi, sec_lo, nsec);
                    frame.ready();
                }
                Target::Wlr { frame, damage } => {
                    frame.flags(zwlr_screencopy_frame_v1::Flags::empty());
                    if damage {
                        frame.damage(0, 0, w as u32, h as u32);
                    }
                    frame.ready(sec_hi, sec_lo, nsec);
                }
            }
        }
    }
}

fn fail(target: &Target, reason: FailureReason) {
    match target {
        Target::Ext(frame) => frame.failed(reason),
        Target::Wlr { frame, .. } => frame.failed(),
    }
}
