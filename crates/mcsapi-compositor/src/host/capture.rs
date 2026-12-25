//! Screen capture for screenshot tools, recorders, VNC servers and the
//! screen-cast portal, all hidden from sandboxed clients (a Flatpak app
//! asks the portal, which asks the user):
//!
//! - `ext_image_copy_capture_manager_v1`, with sources from
//!   `ext_output_image_capture_source_manager_v1` (the screen) and
//!   `ext_foreign_toplevel_image_capture_source_manager_v1` (one window, by
//!   its `ext_foreign_toplevel_list_v1` handle): xdg-desktop-portal-wlr,
//!   grim.
//! - `zwlr_screencopy_manager_v1`: grim, wf-recorder, wayvnc.
//!
//! A capture is copied from the next frame drawn, with or without the
//! pointer as the client asked, into the client's buffer: a `wl_shm` one
//! (XRGB, ARGB, XBGR or ABGR 8888) through a read back from the GPU, or a
//! dma-buf (XRGB or XBGR 8888, on the GPU's render node) by the GPU itself,
//! which is what xdg-desktop-portal-wlr hands PipeWire when it can, so a
//! screen share costs no copy through memory. A window is
//! drawn on its own, its surfaces alone into a picture of its size, so
//! nothing that covers it on screen is shared with it, and without the
//! pointer. A window that is not
//! placed (minimized, on another workspace) waits until it is. Damage is
//! not tracked: every frame counts as changed.

use mcsapi::WindowId;
use smithay::{
    reexports::{
        wayland_protocols::ext::{
            image_capture_source::v1::server::{
                ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
                ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
            },
            image_copy_capture::v1::server::{
                ext_image_copy_capture_frame_v1::ExtImageCopyCaptureFrameV1,
                ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
                ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
            },
        },
        wayland_protocols_wlr::screencopy::v1::server::{
            zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1,
            zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
        },
        wayland_server::{DisplayHandle, protocol::wl_buffer::WlBuffer},
    },
    utils::{Logical, Rectangle},
    wayland::dmabuf::get_dmabuf,
};

use self::dmabuf::DmabufTargets;
use super::Host;
use crate::{Capture, Shell};

mod blit;
mod cursor_session;
mod deliver;
mod dmabuf;
mod frame;
mod screencopy;
mod session;
mod shm;
mod source;
mod window;

/// What a capture shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Source {
    Output,
    Window(WindowId),
    /// A window that was gone before the source was made.
    Gone,
}

enum Target {
    Ext(ExtImageCopyCaptureFrameV1),
    Wlr {
        frame: ZwlrScreencopyFrameV1,
        damage: bool,
    },
}

/// A copy waiting for the next frame.
struct Request {
    target: Target,
    source: Source,
    /// For wlr captures of a region of the output.
    region: Option<Rectangle<i32, Logical>>,
    cursor: bool,
    buffer: WlBuffer,
    /// For a dma-buf, how drawing into it went this frame.
    drawn: Drawn,
    /// For a window drawn on its own into shared memory, its picture.
    alone: Option<Capture>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Drawn {
    Not,
    Done,
    /// The renderer could not draw into it.
    Failed,
}

#[derive(Default)]
pub(super) struct Captures {
    pending: Vec<Request>,
    sessions: Vec<ExtImageCopyCaptureSessionV1>,
    /// `None` until the renderer has been asked, then whatever it said.
    dmabuf: Option<Option<DmabufTargets>>,
}

impl Captures {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        dh.create_global::<Host<S>, ExtOutputImageCaptureSourceManagerV1, ()>(1, ());
        dh.create_global::<Host<S>, ExtForeignToplevelImageCaptureSourceManagerV1, ()>(1, ());
        dh.create_global::<Host<S>, ExtImageCopyCaptureManagerV1, ()>(1, ());
        dh.create_global::<Host<S>, ZwlrScreencopyManagerV1, ()>(3, ());
        Self::default()
    }

    /// Whether a capture waits for a frame drawn with (or without) the
    /// pointer.
    /// Whether a capture into shared memory waits for the frame, read
    /// back before the pointer is drawn or after it. A window `alone`
    /// says is drawn on its own needs nothing of the frame.
    pub(super) fn wants(&self, cursor: bool, alone: impl Fn(WindowId) -> bool) -> bool {
        self.pending.iter().any(|r| {
            r.cursor == cursor
                && get_dmabuf(&r.buffer).is_err()
                && !matches!(r.source, Source::Window(id) if alone(id))
        })
    }
}

impl<S: Shell + 'static> Host<S> {
    /// Where `source` is in the frame, if it is on screen.
    fn capture_rect(&self, source: Source) -> Option<Rectangle<i32, Logical>> {
        match source {
            Source::Output => Some(Rectangle::from_size(self.backend.size().to_logical(1))),
            Source::Window(id) => self
                .shell
                .placements()
                .into_iter()
                .find(|p| p.window == id)
                .map(|p| Rectangle::new(p.client.loc, p.client.size))
                .filter(|_| !self.lock.locked),
            Source::Gone => None,
        }
    }
}
