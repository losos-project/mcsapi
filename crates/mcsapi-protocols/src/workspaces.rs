//! `ext_workspace_manager_v1`: the shell's workspaces for pagers outside it
//! (waybar's workspaces module). There is one group, on the one output,
//! holding what `Shell::workspaces` lists, each with its index as its
//! coordinate. A pager can activate a workspace, which reaches
//! `Shell::activate_workspace` when it commits; it cannot create, remove or
//! move workspaces. Sandboxed clients do not see the global.

use mcsapi_nearest::Nearest;
use smithay::reexports::{
    wayland_protocols::ext::workspace::v1::server::{
        ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        ext_workspace_handle_v1::{ExtWorkspaceHandleV1, State, WorkspaceCapabilities},
        ext_workspace_manager_v1::ExtWorkspaceManagerV1,
    },
    wayland_server::{Dispatch, DisplayHandle, GlobalDispatch, Resource},
};

use crate::ProtocolHost;
use mcsapi_shell::WorkspaceInfo;

mod protocol;

pub use protocol::Pending;

/// One pager's view: its group and a handle per workspace it was told of.
struct Pager {
    manager: ExtWorkspaceManagerV1,
    group: ExtWorkspaceGroupHandleV1,
    workspaces: Vec<(WorkspaceInfo, ExtWorkspaceHandleV1)>,
}

/// A host with workspaces to show.
pub trait WorkspacesHandler:
    ProtocolHost
    + GlobalDispatch<ExtWorkspaceManagerV1, ()>
    + Dispatch<ExtWorkspaceManagerV1, Pending>
    + Dispatch<ExtWorkspaceGroupHandleV1, ()>
    + Dispatch<ExtWorkspaceHandleV1, String>
{
    /// The pagers and what they were told.
    fn workspace_pagers(&mut self) -> &mut Workspaces;

    /// The workspaces now, in order.
    fn workspaces(&self) -> Vec<WorkspaceInfo>;

    /// Switches to each of `ids` in turn, as a pager committed.
    fn activate_workspaces(&mut self, ids: Vec<String>);
}

/// Every pager's view.
#[derive(Default)]
pub struct Workspaces {
    pagers: Vec<Pager>,
}

impl Workspaces {
    /// Offers the global.
    #[must_use]
    pub fn new<D: WorkspacesHandler>(dh: &DisplayHandle) -> Self {
        dh.create_global::<D, ExtWorkspaceManagerV1, ()>(1, ());
        Self::default()
    }
}

fn state(info: &WorkspaceInfo) -> State {
    let mut state = State::empty();
    state.set(State::Active, info.active);
    state.set(State::Urgent, info.urgent);
    state.set(State::Hidden, info.hidden);
    state
}

impl Workspaces {
    /// Tells every pager what changed in the shell's workspaces.
    pub fn update<D: WorkspacesHandler>(host: &mut D) {
        if host.workspace_pagers().pagers.is_empty() {
            return;
        }
        let now = host.workspaces();
        let dh = host.display().clone();
        for pager in &mut host.workspace_pagers().pagers {
            let mut changed = false;
            pager.workspaces.retain(|(info, handle)| {
                let keep = now.iter().any(|w| w.id == info.id);
                if !keep {
                    pager.group.workspace_leave(handle);
                    handle.removed();
                    changed = true;
                }
                keep
            });
            for (index, info) in now.iter().enumerate() {
                match pager.workspaces.iter_mut().find(|(w, _)| w.id == info.id) {
                    Some((old, _)) if old == info => {}
                    Some((old, handle)) => {
                        if old.name != info.name {
                            handle.name(info.name.clone());
                        }
                        if state(old) != state(info) {
                            handle.state(state(info));
                        }
                        *old = info.clone();
                        changed = true;
                    }
                    None => {
                        let Some(handle) = announce::<D>(&dh, pager, info, index) else {
                            continue;
                        };
                        pager.workspaces.push((info.clone(), handle));
                        changed = true;
                    }
                }
            }
            if changed {
                pager.manager.done();
            }
        }
    }
}

/// Creates `info`'s handle for `pager` and sends all of it.
fn announce<D: WorkspacesHandler>(
    dh: &DisplayHandle,
    pager: &Pager,
    info: &WorkspaceInfo,
    index: usize,
) -> Option<ExtWorkspaceHandleV1> {
    let client = pager.manager.client()?;
    let handle = client
        .create_resource::<ExtWorkspaceHandleV1, _, D>(dh, pager.manager.version(), info.id.clone())
        .ok()?;
    pager.manager.workspace(&handle);
    handle.id(info.id.clone());
    handle.name(info.name.clone());
    let coordinate: u32 = index.nearest();
    handle.coordinates(coordinate.to_ne_bytes().to_vec());
    handle.state(state(info));
    handle.capabilities(WorkspaceCapabilities::Activate);
    pager.group.workspace_enter(&handle);
    Some(handle)
}
