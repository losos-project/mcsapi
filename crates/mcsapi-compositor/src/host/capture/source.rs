//! What a client may capture: the screen, or one window by its handle.

use mcsapi::WindowId;
use smithay::{
    reexports::{
        wayland_protocols::ext::{
            foreign_toplevel_list::v1::server::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
            image_capture_source::v1::server::{
                ext_foreign_toplevel_image_capture_source_manager_v1::{
                    self, ExtForeignToplevelImageCaptureSourceManagerV1,
                },
                ext_image_capture_source_v1::{self, ExtImageCaptureSourceV1},
                ext_output_image_capture_source_manager_v1::{
                    self, ExtOutputImageCaptureSourceManagerV1,
                },
            },
        },
        wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New},
    },
    wayland::foreign_toplevel_list::ForeignToplevelHandle,
};

use super::{
    super::{Host, security::unsandboxed},
    Source,
};
use crate::Shell;

impl<S: Shell + 'static> GlobalDispatch<ExtOutputImageCaptureSourceManagerV1, ()> for Host<S> {
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtOutputImageCaptureSourceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ExtOutputImageCaptureSourceManagerV1, ()> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _manager: &ExtOutputImageCaptureSourceManagerV1,
        request: ext_output_image_capture_source_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        // There is one output, whichever the client names.
        if let ext_output_image_capture_source_manager_v1::Request::CreateSource {
            source, ..
        } = request
        {
            data_init.init(source, Source::Output);
        }
    }
}

impl<S: Shell + 'static> GlobalDispatch<ExtForeignToplevelImageCaptureSourceManagerV1, ()>
    for Host<S>
{
    fn bind(
        _host: &mut Self,
        _dh: &DisplayHandle,
        _client: &Client,
        resource: New<ExtForeignToplevelImageCaptureSourceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ExtForeignToplevelImageCaptureSourceManagerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _manager: &ExtForeignToplevelImageCaptureSourceManagerV1,
        request: ext_foreign_toplevel_image_capture_source_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        if let ext_foreign_toplevel_image_capture_source_manager_v1::Request::CreateSource {
            source,
            toplevel_handle,
        } = request
        {
            let window = host.window_of_foreign(&toplevel_handle);
            data_init.init(source, window.map_or(Source::Gone, Source::Window));
        }
    }
}

impl<S: Shell + 'static> Host<S> {
    fn window_of_foreign(&self, handle: &ExtForeignToplevelHandleV1) -> Option<WindowId> {
        let handle = ForeignToplevelHandle::from_resource(handle)?;
        self.foreign_window(&handle.identifier())
    }
}

impl<S: Shell + 'static> Dispatch<ExtImageCaptureSourceV1, Source> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _source: &ExtImageCaptureSourceV1,
        _request: ext_image_capture_source_v1::Request,
        _data: &Source,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
    }
}
