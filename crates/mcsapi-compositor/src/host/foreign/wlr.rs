//! `zwlr_foreign_toplevel_manager_v1`: its managers, a handle per window in
//! each, and what taskbars ask through them.

use smithay::reexports::{
    wayland_protocols_wlr::foreign_toplevel::v1::server::{
        zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
        zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, backend::ClientId,
    },
};

use super::super::{Host, security::unsandboxed};
use crate::{ClientRequest, Shell};

mod handle;

pub(super) use handle::{HandleData, new_wlr};

impl<S: Shell + 'static> GlobalDispatch<ZwlrForeignToplevelManagerV1, ()> for Host<S> {
    fn bind(
        host: &mut Self,
        handle: &DisplayHandle,
        _client: &Client,
        resource: New<ZwlrForeignToplevelManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        let manager = data_init.init(resource, ());
        for (&id, entry) in &mut host.foreign.windows {
            entry.wlr.extend(new_wlr::<S>(handle, &manager, id));
        }
        host.foreign.managers.push(manager);
        host.update_foreign();
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrForeignToplevelManagerV1, ()> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        manager: &ZwlrForeignToplevelManagerV1,
        request: zwlr_foreign_toplevel_manager_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Request::Stop = request {
            host.foreign.managers.retain(|m| m != manager);
            manager.finished();
        }
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        manager: &ZwlrForeignToplevelManagerV1,
        _data: &(),
    ) {
        host.foreign.managers.retain(|m| m != manager);
    }
}

impl<S: Shell + 'static> Dispatch<ZwlrForeignToplevelHandleV1, HandleData> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        _handle: &ZwlrForeignToplevelHandleV1,
        request: zwlr_foreign_toplevel_handle_v1::Request,
        data: &HandleData,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        use zwlr_foreign_toplevel_handle_v1::Request;
        let window = data.window;
        if !host.windows.contains_key(&window) {
            return;
        }
        let maximized = host
            .foreign
            .windows
            .get(&window)
            .is_some_and(|e| e.info.maximized);
        match request {
            Request::Activate { .. } | Request::UnsetMinimized => host.shell.activate(window),
            Request::Close => host.close(window),
            Request::SetMaximized if !maximized => {
                host.shell.client_request(window, ClientRequest::Maximize);
            }
            Request::UnsetMaximized if maximized => {
                host.shell.client_request(window, ClientRequest::Maximize);
            }
            Request::SetMinimized => host.shell.client_request(window, ClientRequest::Minimize),
            // Fullscreen is not something the shell offers, and the
            // rectangle only aims a minimize animation.
            _ => return,
        }
        host.sync();
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        handle: &ZwlrForeignToplevelHandleV1,
        data: &HandleData,
    ) {
        if let Some(entry) = host.foreign.windows.get_mut(&data.window) {
            entry.wlr.retain(|h| h != handle);
        }
    }
}
