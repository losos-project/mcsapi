//! What captures of the screen and of single windows need of the session.

use mcsapi::WindowId;
use mcsapi_protocols::capture::{
    CaptureHandler, Captures, ExtFrameData, SessionData, Source, WlrFrameData,
};
use mcsapi_shell::Shell;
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
        wayland_server::{delegate_dispatch, delegate_global_dispatch},
    },
    utils::{Logical, Rectangle},
};
use tracing::warn;

use super::{Backend, Host};

impl<S: Shell + 'static> CaptureHandler for Host<S> {
    fn captures(&mut self) -> &mut Captures {
        &mut self.screen_capture
    }

    fn capture_renderer(&mut self) -> (&mut GlesRenderer, &mut Captures) {
        (self.backend.renderer(), &mut self.screen_capture)
    }

    /// Drawing elsewhere took a window's own surface off the context; it is
    /// made current again for the swap that follows.
    fn drew_elsewhere(&mut self) {
        if !self.backend.offscreen()
            && let Backend::Winit(backend) = &mut self.backend
            && let Err(e) = backend.bind()
        {
            warn!(error = %e, "cannot draw to the window again after a capture");
        }
    }

    fn locked(&self) -> bool {
        self.lock.locked
    }

    fn has_window(&self, id: WindowId) -> bool {
        self.windows.contains_key(&id)
    }

    fn window_rect(&self, id: WindowId) -> Option<Rectangle<i32, Logical>> {
        self.shell
            .placements()
            .into_iter()
            .find(|p| p.window == id)
            .map(|p| Rectangle::new(p.client.loc, p.client.size))
    }

    fn foreign_window(&mut self, identifier: &str) -> Option<WindowId> {
        self.foreign.window(identifier)
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ExtOutputImageCaptureSourceManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtOutputImageCaptureSourceManagerV1: ()] => Captures);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ExtForeignToplevelImageCaptureSourceManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtForeignToplevelImageCaptureSourceManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCaptureSourceV1: Source] => Captures);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCopyCaptureManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCopyCaptureManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCopyCaptureSessionV1: SessionData] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCopyCaptureCursorSessionV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtImageCopyCaptureFrameV1: ExtFrameData] => Captures);
delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrScreencopyManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrScreencopyManagerV1: ()] => Captures);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ZwlrScreencopyFrameV1: WlrFrameData] => Captures);
