//! The shell's workspaces, for pagers outside it.

use mcsapi_protocols::workspaces::{Pending, Workspaces, WorkspacesHandler};
use mcsapi_shell::{Shell, WorkspaceInfo};
use smithay::reexports::{
    wayland_protocols::ext::workspace::v1::server::{
        ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        ext_workspace_handle_v1::ExtWorkspaceHandleV1,
        ext_workspace_manager_v1::ExtWorkspaceManagerV1,
    },
    wayland_server::{delegate_dispatch, delegate_global_dispatch},
};

use super::Host;

impl<S: Shell + 'static> WorkspacesHandler for Host<S> {
    fn workspace_pagers(&mut self) -> &mut Workspaces {
        &mut self.workspaces
    }

    fn workspaces(&self) -> Vec<WorkspaceInfo> {
        self.shell.workspaces()
    }

    fn activate_workspaces(&mut self, ids: Vec<String>) {
        for id in ids {
            self.shell.activate_workspace(&id);
        }
        self.sync();
    }
}

delegate_global_dispatch!(@<S: Shell + 'static> Host<S>: [ExtWorkspaceManagerV1: ()] => Workspaces);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtWorkspaceManagerV1: Pending] => Workspaces);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtWorkspaceGroupHandleV1: ()] => Workspaces);
delegate_dispatch!(@<S: Shell + 'static> Host<S>: [ExtWorkspaceHandleV1: String] => Workspaces);
