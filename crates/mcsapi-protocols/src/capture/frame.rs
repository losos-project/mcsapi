//! One frame of an ext session, from its buffer to the capture request.

use super::{CaptureHandler, Captures};
use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use smithay::reexports::{
    wayland_protocols::ext::image_copy_capture::v1::server::{
        ext_image_copy_capture_frame_v1::{self, ExtImageCopyCaptureFrameV1, FailureReason},
        ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, Resource, backend::ClientId,
        protocol::wl_buffer::WlBuffer,
    },
};

use super::{Drawn, Request, Source, Target, session::SessionData};

/// An ext frame: its buffer, once attached, and whether it was captured.
pub struct ExtFrameData {
    pub(super) session: ExtImageCopyCaptureSessionV1,
    pub(super) buffer: Mutex<Option<WlBuffer>>,
    pub(super) captured: AtomicBool,
}

impl<D: CaptureHandler> Dispatch<ExtImageCopyCaptureFrameV1, ExtFrameData, D> for Captures {
    fn request(
        host: &mut D,
        _client: &Client,
        frame: &ExtImageCopyCaptureFrameV1,
        request: ext_image_copy_capture_frame_v1::Request,
        data: &ExtFrameData,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        use ext_image_copy_capture_frame_v1::{Error, Request as R};
        match request {
            R::AttachBuffer { buffer } => {
                *data.buffer.lock().unwrap_or_else(PoisonError::into_inner) = Some(buffer);
            }
            // The whole buffer is written every time.
            R::DamageBuffer {
                x,
                y,
                width,
                height,
            } => {
                if x < 0 || y < 0 || width <= 0 || height <= 0 {
                    frame.post_error(Error::InvalidBufferDamage, "damage out of range");
                }
            }
            R::Capture => {
                if data.captured.swap(true, Ordering::Relaxed) {
                    frame.post_error(Error::AlreadyCaptured, "frame was already captured");
                    return;
                }
                let Some(buffer) = data
                    .buffer
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
                else {
                    frame.post_error(Error::NoBuffer, "no buffer attached");
                    return;
                };
                let Some(session) = data.session.data::<SessionData>() else {
                    return;
                };
                if !data.session.is_alive() || session.source == Source::Gone {
                    frame.failed(FailureReason::Stopped);
                    return;
                }
                host.captures().pending.push(Request {
                    target: Target::Ext(frame.clone()),
                    source: session.source.clone(),
                    region: None,
                    cursor: session.cursor,
                    buffer,
                    drawn: Drawn::Not,
                    alone: None,
                });
            }
            _ => {}
        }
    }

    fn destroyed(
        host: &mut D,
        _client: ClientId,
        frame: &ExtImageCopyCaptureFrameV1,
        _data: &ExtFrameData,
    ) {
        host.captures()
            .pending
            .retain(|r| !matches!(&r.target, Target::Ext(f) if f == frame));
    }
}
