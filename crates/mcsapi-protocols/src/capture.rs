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
    backend::renderer::gles::GlesRenderer,
    reexports::{
        wayland_protocols::ext::{
            image_capture_source::v1::server::{
                ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
                ext_image_capture_source_v1::ExtImageCaptureSourceV1,
                ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
            },
            image_copy_capture::v1::server::{
                ext_image_copy_capture_cursor_session_v1::ExtImageCopyCaptureCursorSessionV1,
                ext_image_copy_capture_frame_v1::ExtImageCopyCaptureFrameV1,
                ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
                ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1,
            },
        },
        wayland_protocols_wlr::screencopy::v1::server::{
            zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1,
            zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
        },
        wayland_server::{Dispatch, DisplayHandle, GlobalDispatch, protocol::wl_buffer::WlBuffer},
    },
    utils::{Logical, Rectangle},
    wayland::dmabuf::get_dmabuf,
};

use self::dmabuf::DmabufTargets;
pub use self::{dmabuf::Blit, frame::ExtFrameData, screencopy::WlrFrameData, session::SessionData};
use crate::ProtocolHost;
use mcsapi_shell::Capture;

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
pub enum Source {
    /// The screen.
    Output,
    /// One window.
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

/// A host whose screen and windows may be captured.
pub trait CaptureHandler:
    ProtocolHost
    + GlobalDispatch<ExtOutputImageCaptureSourceManagerV1, ()>
    + Dispatch<ExtOutputImageCaptureSourceManagerV1, ()>
    + GlobalDispatch<ExtForeignToplevelImageCaptureSourceManagerV1, ()>
    + Dispatch<ExtForeignToplevelImageCaptureSourceManagerV1, ()>
    + Dispatch<ExtImageCaptureSourceV1, Source>
    + GlobalDispatch<ExtImageCopyCaptureManagerV1, ()>
    + Dispatch<ExtImageCopyCaptureManagerV1, ()>
    + Dispatch<ExtImageCopyCaptureSessionV1, SessionData>
    + Dispatch<ExtImageCopyCaptureCursorSessionV1, ()>
    + Dispatch<ExtImageCopyCaptureFrameV1, ExtFrameData>
    + GlobalDispatch<ZwlrScreencopyManagerV1, ()>
    + Dispatch<ZwlrScreencopyManagerV1, ()>
    + Dispatch<ZwlrScreencopyFrameV1, WlrFrameData>
{
    /// The captures under way.
    fn captures(&mut self) -> &mut Captures;

    /// What draws the frame, beside the captures it draws into.
    fn capture_renderer(&mut self) -> (&mut GlesRenderer, &mut Captures);

    /// Called after windows were drawn elsewhere, which took the screen's
    /// own surface off the GL context.
    fn drew_elsewhere(&mut self);

    /// Whether the session is locked, which hides its windows.
    fn locked(&self) -> bool;

    /// Whether there is a window `id`, on screen or not.
    fn has_window(&self, id: WindowId) -> bool;

    /// Where window `id` is, while it is on screen.
    fn window_rect(&self, id: WindowId) -> Option<Rectangle<i32, Logical>>;

    /// The window an `ext_foreign_toplevel_list_v1` handle stands for.
    fn foreign_window(&mut self, identifier: &str) -> Option<WindowId>;
}

/// The captures under way.
#[derive(Default)]
pub struct Captures {
    pending: Vec<Request>,
    sessions: Vec<ExtImageCopyCaptureSessionV1>,
    /// `None` until the renderer has been asked, then whatever it said.
    dmabuf: Option<Option<DmabufTargets>>,
}

impl Captures {
    /// Offers the globals.
    #[must_use]
    pub fn new<D: CaptureHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, ExtOutputImageCaptureSourceManagerV1, ()>(1, ());
        dh.create_global::<D, ExtForeignToplevelImageCaptureSourceManagerV1, ()>(1, ());
        dh.create_global::<D, ExtImageCopyCaptureManagerV1, ()>(1, ());
        dh.create_global::<D, ZwlrScreencopyManagerV1, ()>(3, ());
        Self::default()
    }

    /// Whether a capture into shared memory waits for the frame, read
    /// back before the pointer is drawn or after it. A window `alone`
    /// says is drawn on its own needs nothing of the frame.
    pub fn wants(&self, cursor: bool, alone: impl Fn(WindowId) -> bool) -> bool {
        self.pending.iter().any(|r| {
            r.cursor == cursor
                && get_dmabuf(&r.buffer).is_err()
                && !matches!(r.source, Source::Window(id) if alone(id))
        })
    }
}

impl Source {
    /// Where it is in the frame, if it is on screen.
    fn rect<D: CaptureHandler>(self, host: &D) -> Option<Rectangle<i32, Logical>> {
        match self {
            Self::Output => Some(Rectangle::from_size(host.screen())),
            Self::Window(id) => host.window_rect(id).filter(|_| !host.locked()),
            Self::Gone => None,
        }
    }
}
