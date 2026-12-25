//! `zwlr_screencopy_manager_v1`: the screen, or a region of it.

use std::sync::atomic::{AtomicBool, Ordering};

use smithay::{
    reexports::{
        wayland_protocols_wlr::screencopy::v1::server::{
            zwlr_screencopy_frame_v1::{self, ZwlrScreencopyFrameV1},
            zwlr_screencopy_manager_v1::{self, ZwlrScreencopyManagerV1},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
            backend::ClientId, protocol::wl_shm::Format,
        },
    },
    utils::{Logical, Rectangle},
};
use tracing::warn;

use super::{
    super::{Host, security::unsandboxed},
    Drawn, Request, Source, Target,
    shm::fits,
};
use crate::Shell;

/// A wlr frame's settings, and whether it was copied into already.
struct WlrFrameData {
    pub(super) cursor: bool,
    pub(super) region: Rectangle<i32, Logical>,
    used: AtomicBool,
}

impl<S: Shell + 'static> GlobalDispatch<ZwlrScreencopyManagerV1, ()> for Host<S> {
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrScreencopyManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrScreencopyManagerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _manager: &ZwlrScreencopyManagerV1,
        request: zwlr_screencopy_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        let output = Rectangle::from_size(host.backend.size().to_logical(1));
        let (frame, cursor, region) = match request {
            zwlr_screencopy_manager_v1::Request::CaptureOutput {
                frame,
                overlay_cursor,
                ..
            } => (frame, overlay_cursor != 0, output),
            zwlr_screencopy_manager_v1::Request::CaptureOutputRegion {
                frame,
                overlay_cursor,
                x,
                y,
                width,
                height,
                ..
            } => {
                let asked = Rectangle::new((x, y).into(), (width, height).into());
                let region = asked.intersection(output).unwrap_or_default();
                (frame, overlay_cursor != 0, region)
            }
            _ => return,
        };
        let frame = data_init.init(
            frame,
            WlrFrameData {
                cursor,
                region,
                used: AtomicBool::new(false),
            },
        );
        if region.is_empty() {
            frame.failed();
            return;
        }
        let (w, h) = (region.size.w as u32, region.size.h as u32);
        frame.buffer(Format::Xrgb8888, w, h, w * 4);
        if frame.version() >= 3 {
            if let Some(targets) = host.screen_capture.dmabuf_targets() {
                for (code, _) in &targets.formats {
                    frame.linux_dmabuf(*code as u32, w, h);
                }
            }
            frame.buffer_done();
        }
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrScreencopyFrameV1, WlrFrameData> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        frame: &ZwlrScreencopyFrameV1,
        request: zwlr_screencopy_frame_v1::Request,
        data: &WlrFrameData,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        let (buffer, damage) = match request {
            zwlr_screencopy_frame_v1::Request::Copy { buffer } => (buffer, false),
            zwlr_screencopy_frame_v1::Request::CopyWithDamage { buffer } => (buffer, true),
            _ => return,
        };
        if data.used.swap(true, Ordering::Relaxed) {
            frame.post_error(
                zwlr_screencopy_frame_v1::Error::AlreadyUsed,
                "frame was already used",
            );
            return;
        }
        if !fits(&buffer, (data.region.size.w, data.region.size.h)) {
            warn!("screencopy buffer does not match");
            frame.post_error(
                zwlr_screencopy_frame_v1::Error::InvalidBuffer,
                "buffer does not match the announced one",
            );
            return;
        }
        host.screen_capture.pending.push(Request {
            target: Target::Wlr {
                frame: frame.clone(),
                damage,
            },
            source: Source::Output,
            region: Some(data.region),
            cursor: data.cursor,
            buffer,
            drawn: Drawn::Not,
            alone: None,
        });
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        frame: &ZwlrScreencopyFrameV1,
        _data: &WlrFrameData,
    ) {
        host.screen_capture
            .pending
            .retain(|r| !matches!(&r.target, Target::Wlr { frame: f, .. } if f == frame));
    }
}
