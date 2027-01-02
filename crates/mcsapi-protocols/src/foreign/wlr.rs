//! `zwlr_foreign_toplevel_manager_v1`: its managers, a handle per window in
//! each, and what taskbars ask through them.

use super::{Ask, Foreign, ForeignHandler};
use mcsapi_shell::Extent;
use smithay::reexports::{
    wayland_protocols_wlr::foreign_toplevel::v1::server::{
        zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
        zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, backend::ClientId,
    },
};

mod handle;

pub use handle::HandleData;
pub(super) use handle::new_wlr;

impl<D: ForeignHandler> GlobalDispatch<ZwlrForeignToplevelManagerV1, (), D> for Foreign {
    fn bind(
        host: &mut D,
        handle: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrForeignToplevelManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        let manager = data_init.init(resource, ());
        for (&id, entry) in &mut host.foreign().windows {
            entry.wlr.extend(new_wlr::<D>(handle, &manager, id));
        }
        host.foreign().managers.push(manager);
        Foreign::update(host);
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: ForeignHandler> Dispatch<ZwlrForeignToplevelManagerV1, (), D> for Foreign {
    fn request(
        host: &mut D,
        _client: &Client,
        manager: &ZwlrForeignToplevelManagerV1,
        request: zwlr_foreign_toplevel_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Request::Stop = request {
            host.foreign().managers.retain(|m| m != manager);
            manager.finished();
        }
    }

    fn destroyed(
        host: &mut D,
        _client: ClientId,
        manager: &ZwlrForeignToplevelManagerV1,
        _data: &(),
    ) {
        host.foreign().managers.retain(|m| m != manager);
    }
}

impl<D: ForeignHandler> Dispatch<ZwlrForeignToplevelHandleV1, HandleData, D> for Foreign {
    fn request(
        host: &mut D,
        _client: &Client,
        _handle: &ZwlrForeignToplevelHandleV1,
        request: zwlr_foreign_toplevel_handle_v1::Request,
        data: &HandleData,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        use zwlr_foreign_toplevel_handle_v1::Request;
        let window = data.window;
        let maximized = host
            .foreign()
            .windows
            .get(&window)
            .is_some_and(|e| e.info.extent == Extent::Maximized);
        match request {
            Request::Activate { .. } | Request::UnsetMinimized => host.asked(window, Ask::Activate),
            Request::Close => host.asked(window, Ask::Close),
            Request::SetMaximized if !maximized => host.asked(window, Ask::Maximize),
            Request::UnsetMaximized if maximized => host.asked(window, Ask::Maximize),
            Request::SetMinimized => host.asked(window, Ask::Minimize),
            Request::SetFullscreen { .. } => host.asked(window, Ask::Fullscreen(true)),
            Request::UnsetFullscreen => host.asked(window, Ask::Fullscreen(false)),
            // The rectangle only aims a minimize animation.
            _ => {}
        }
    }

    fn destroyed(
        host: &mut D,
        _client: ClientId,
        handle: &ZwlrForeignToplevelHandleV1,
        data: &HandleData,
    ) {
        if let Some(entry) = host.foreign().windows.get_mut(&data.window) {
            entry.wlr.retain(|h| h != handle);
        }
    }
}
