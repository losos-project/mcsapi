//! The protocol's objects, and what a pager asks through them.

use super::{Workspaces, WorkspacesHandler};
use std::sync::{Mutex, PoisonError};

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

use super::{Pager, announce};

/// A pager's requests, applied on its next commit.
#[derive(Default)]
pub struct Pending(Mutex<Vec<String>>);

impl<D: WorkspacesHandler> GlobalDispatch<ExtWorkspaceManagerV1, (), D> for Workspaces {
    fn bind(
        host: &mut D,
        dh: &DisplayHandle,
        client: &Client,
        resource: New<ExtWorkspaceManagerV1>,
        _global_data: &(),
        data_init: &mut DataInit<'_, D>,
    ) {
        let manager = data_init.init(resource, Pending::default());
        let Ok(group) =
            client.create_resource::<ExtWorkspaceGroupHandleV1, _, D>(dh, manager.version(), ())
        else {
            return;
        };
        manager.workspace_group(&group);
        group.capabilities(GroupCapabilities::empty());
        for output in host.output().client_outputs(client) {
            group.output_enter(&output);
        }
        let mut pager = Pager {
            manager,
            group,
            workspaces: Vec::new(),
        };
        for (index, info) in host.workspaces().into_iter().enumerate() {
            if let Some(handle) = announce::<D>(dh, &pager, &info, index) {
                pager.workspaces.push((info, handle));
            }
        }
        pager.manager.done();
        host.workspace_pagers().pagers.push(pager);
    }

    fn can_view(client: Client, _global_data: &()) -> bool {
        D::trusted(&client)
    }
}

impl<D: WorkspacesHandler> Dispatch<ExtWorkspaceManagerV1, Pending, D> for Workspaces {
    fn request(
        host: &mut D,
        _client: &Client,
        manager: &ExtWorkspaceManagerV1,
        request: ext_workspace_manager_v1::Request,
        pending: &Pending,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        match request {
            ext_workspace_manager_v1::Request::Commit => {
                let ids =
                    std::mem::take(&mut *pending.0.lock().unwrap_or_else(PoisonError::into_inner));
                host.activate_workspaces(ids);
            }
            ext_workspace_manager_v1::Request::Stop => {
                host.workspace_pagers()
                    .pagers
                    .retain(|p| &p.manager != manager);
                manager.finished();
            }
            _ => {}
        }
    }

    fn destroyed(
        host: &mut D,
        _client: ClientId,
        manager: &ExtWorkspaceManagerV1,
        _data: &Pending,
    ) {
        host.workspace_pagers()
            .pagers
            .retain(|p| &p.manager != manager);
    }
}

impl<D: WorkspacesHandler> Dispatch<ExtWorkspaceGroupHandleV1, (), D> for Workspaces {
    fn request(
        _host: &mut D,
        _client: &Client,
        _group: &ExtWorkspaceGroupHandleV1,
        _request: ext_workspace_group_handle_v1::Request,
        _data: &(),
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // create_workspace is not among the group's capabilities.
    }
}

impl<D: WorkspacesHandler> Dispatch<ExtWorkspaceHandleV1, String, D> for Workspaces {
    fn request(
        host: &mut D,
        _client: &Client,
        handle: &ExtWorkspaceHandleV1,
        request: ext_workspace_handle_v1::Request,
        id: &String,
        _dh: &DisplayHandle,
        _data_init: &mut DataInit<'_, D>,
    ) {
        // Only activation is offered; it waits for the manager's commit.
        if let ext_workspace_handle_v1::Request::Activate = request
            && let Some(pager) = host
                .workspace_pagers()
                .pagers
                .iter()
                .find(|p| p.workspaces.iter().any(|(_, h)| h == handle))
            && let Some(pending) = pager.manager.data::<Pending>()
        {
            pending
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(id.clone());
        }
    }
}
