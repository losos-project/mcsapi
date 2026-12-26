//! Answering the captures that wait for a frame, once it is drawn.

use super::{CaptureHandler, Captures};
use std::time::Duration;

use mcsapi_nearest::Nearest as _;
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
    Drawn, Source, Target,
    shm::{fits, write},
};
use mcsapi_shell::Capture;

/// Seconds (split in two) and nanoseconds of the monotonic clock now.
fn timestamp() -> (u32, u32, u32) {
    let now = Duration::from(Clock::<Monotonic>::new().now());
    let secs = now.as_secs();
    let low = secs & u64::from(u32::MAX);
    ((secs >> 32).nearest(), low.nearest(), now.subsec_nanos())
}

impl Captures {
    /// Fills the captures that wait for this frame: `bare` was read before
    /// the pointer was drawn, `with_cursor` after, and dma-bufs were drawn
    /// into during it.
    pub fn deliver<D: CaptureHandler>(
        host: &mut D,
        bare: Option<&Capture>,
        with_cursor: Option<&Capture>,
    ) {
        let (sec_hi, sec_lo, nsec) = timestamp();
        let pending = std::mem::take(&mut host.captures().pending);
        for request in pending {
            let frame = if request.cursor { with_cursor } else { bare };
            let rect = match (request.region, request.source.rect(host)) {
                (_, None) => {
                    // A window that is not on screen waits; anything else
                    // has nothing to show any more.
                    if matches!(request.source, Source::Window(id) if host.has_window(id)) {
                        host.captures().pending.push(request);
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
                || matches!(request.source, Source::Window(id) if host.has_window(id))
            {
                match request.drawn {
                    Drawn::Done => {}
                    Drawn::Failed => {
                        fail(&request.target, FailureReason::BufferConstraints);
                        continue;
                    }
                    Drawn::Not => {
                        host.captures().pending.push(request);
                        continue;
                    }
                }
            } else {
                let Some(frame) = frame else {
                    host.captures().pending.push(request);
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
                        frame.damage(0, 0, w.nearest(), h.nearest());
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
