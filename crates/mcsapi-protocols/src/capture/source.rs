//! What a client may capture: a display, or one window by its handle.

use super::{CaptureHandler, Captures};
use mcsapi::WindowId;
use smithay::{
    output::Output,
    reexports::{
        wayland_protocols::ext::image_capture_source::v1::server::{
            ext_foreign_toplevel_image_capture_source_manager_v1::{
                self, ExtForeignToplevelImageCaptureSourceManagerV1,
            },
            ext_image_capture_source_v1::{self, ExtImageCaptureSourceV1},
            ext_output_image_capture_source_manager_v1::{
                self, ExtOutputImageCaptureSourceManagerV1,
            },
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource as _,
        },
    },
    wayland::foreign_toplevel_list::ForeignToplevelHandle,
};

use super::{Source, session::SessionData};

impl Captures {
    /// Whether someone captures window `id` on its own.
    #[must_use]
    pub fn films(&self, id: WindowId) -> bool {
        self.sessions.iter().any(|session| {
            let data = session.data::<SessionData>();
            data.is_some_and(|data| matches!(data.source, Source::Window(window) if window == id))
        })
    }
}

impl<D: CaptureHandler> GlobalDispatch<ExtOutputImageCaptureSourceManagerV1, (), D> for Captures {
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtOutputImageCaptureSourceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: CaptureHandler> Dispatch<ExtOutputImageCaptureSourceManagerV1, (), D> for Captures {
    fn request(
        _host: &mut D,
        _client: &Client,
        _manager: &ExtOutputImageCaptureSourceManagerV1,
        request: ext_output_image_capture_source_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        if let ext_output_image_capture_source_manager_v1::Request::CreateSource {
            source,
            output,
        } = request
        {
            let shown = Output::from_resource(&output);
            data_init.init(source, shown.map_or(Source::Gone, Source::Output));
        }
    }
}

impl<D: CaptureHandler> GlobalDispatch<ExtForeignToplevelImageCaptureSourceManagerV1, (), D>
    for Captures
{
    fn bind(
        _host: &mut D,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtForeignToplevelImageCaptureSourceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: CaptureHandler> Dispatch<ExtForeignToplevelImageCaptureSourceManagerV1, (), D>
    for Captures
{
    fn request(
        host: &mut D,
        _client: &Client,
        _manager: &ExtForeignToplevelImageCaptureSourceManagerV1,
        request: ext_foreign_toplevel_image_capture_source_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, D>,
    ) {
        if let ext_foreign_toplevel_image_capture_source_manager_v1::Request::CreateSource {
            source,
            toplevel_handle,
        } = request
        {
            let window = ForeignToplevelHandle::from_resource(&toplevel_handle)
                .and_then(|handle| host.foreign_window(&handle.identifier()));
            data_init.init(source, window.map_or(Source::Gone, Source::Window));
        }
    }
}

impl<D: CaptureHandler> Dispatch<ExtImageCaptureSourceV1, Source, D> for Captures {
    fn request(
        _host: &mut D,
        _client: &Client,
        _source: &ExtImageCaptureSourceV1,
        _request: ext_image_capture_source_v1::Request,
        _data: &Source,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
    }
}
