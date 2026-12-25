//! The protocol's objects, and what a pager asks through them.

use std::sync::Mutex;

use smithay::reexports::{
    wayland_protocols::ext::workspace::v1::server::{
        ext_workspace_group_handle_v1::{self, ExtWorkspaceGroupHandleV1, GroupCapabilities},
        ext_workspace_handle_v1::{self, ExtWorkspaceHandleV1},
        ext_workspace_manager_v1::{self, ExtWorkspaceManagerV1},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource, backend::ClientId,
    },
};

use super::{
    super::{Host, security::unsandboxed},
    Pager, announce,
};
use crate::Shell;

/// A pager's requests, applied on its next commit.
#[derive(Default)]
struct Pending(Mutex<Vec<String>>);

impl<S: Shell + 'static> GlobalDispatch<ExtWorkspaceManagerV1, ()> for Host<S> {
    fn bind(
        host: &mut Self,
        dh: &DisplayHandle,
        client: &Client,
        resource: New<ExtWorkspaceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        let manager = data_init.init(resource, Pending::default());
        let Ok(group) =
            client.create_resource::<ExtWorkspaceGroupHandleV1, _, Self>(dh, manager.version(), ())
        else {
            return;
        };
        manager.workspace_group(&group);
        group.capabilities(GroupCapabilities::empty());
        for output in host.output.client_outputs(client) {
            group.output_enter(&output);
        }
        let mut pager = Pager {
            manager,
            group,
            workspaces: Vec::new(),
        };
        for (index, info) in host.shell.workspaces().into_iter().enumerate() {
            if let Some(handle) = announce::<S>(dh, &pager, &info, index) {
                pager.workspaces.push((info, handle));
            }
        }
        pager.manager.done();
        host.workspaces.pagers.push(pager);
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        unsandboxed(&client)
    }
}

impl<S: Shell + 'static> Dispatch<ExtWorkspaceManagerV1, Pending> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        manager: &ExtWorkspaceManagerV1,
        request: ext_workspace_manager_v1::Request,
        pending: &Pending,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            ext_workspace_manager_v1::Request::Commit => {
                let ids = std::mem::take(&mut *pending.0.lock().unwrap_or_else(|e| e.into_inner()));
                for id in ids {
                    host.shell.activate_workspace(&id);
                }
                host.sync();
            }
            ext_workspace_manager_v1::Request::Stop => {
                host.workspaces.pagers.retain(|p| &p.manager != manager);
                manager.finished();
            }
            _ => {}
        }
    }

    fn destroyed(
        host: &mut Self,
        _client: ClientId,
        manager: &ExtWorkspaceManagerV1,
        _data: &Pending,
    ) {
        host.workspaces.pagers.retain(|p| &p.manager != manager);
    }
}

impl<S: Shell + 'static> Dispatch<ExtWorkspaceGroupHandleV1, ()> for Host<S> {
    fn request(
        _host: &mut Self,
        _client: &Client,
        _group: &ExtWorkspaceGroupHandleV1,
        _request: ext_workspace_group_handle_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        // create_workspace is not among the group's capabilities.
    }
}

impl<S: Shell + 'static> Dispatch<ExtWorkspaceHandleV1, String> for Host<S> {
    fn request(
        host: &mut Self,
        _client: &Client,
        handle: &ExtWorkspaceHandleV1,
        request: ext_workspace_handle_v1::Request,
        id: &String,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        // Only activation is offered; it waits for the manager's commit.
        if let ext_workspace_handle_v1::Request::Activate = request
            && let Some(pager) = host
                .workspaces
                .pagers
                .iter()
                .find(|p| p.workspaces.iter().any(|(_, h)| h == handle))
            && let Some(pending) = pager.manager.data::<Pending>()
        {
            pending
                .0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(id.clone());
        }
    }
}
