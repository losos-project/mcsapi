//! Sessions for the cursor's image alone, which are stopped at once.

use super::{CaptureHandler, Captures};
use std::sync::Mutex;

use smithay::reexports::{wayland_protocols::ext::image_copy_capture::v1::server::ext_image_copy_capture_cursor_session_v1::{self, ExtImageCopyCaptureCursorSessionV1}, wayland_server::{Client, DataInit, Dispatch, DisplayHandle}};

use super::{Source, session::SessionData};

impl<D: CaptureHandler> Dispatch<ExtImageCopyCaptureCursorSessionV1, (), D> for Captures {
    fn request(
        _host: &mut D,
        _client: &Client,
        _cursor: &ExtImageCopyCaptureCursorSessionV1,
        request: ext_image_copy_capture_cursor_session_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        if let ext_image_copy_capture_cursor_session_v1::Request::GetCaptureSession { session } =
            request
        {
            let session = data_init.init(
                session,
                SessionData {
                    source: Source::Gone,
                    cursor: false,
                    size: Mutex::new(None),
                },
            );
            session.stopped();
        }
    }
}
