//! `ext_workspace_manager_v1`: the shell's workspaces for pagers outside it
//! (waybar's workspaces module). There is one group, on the one output,
//! holding what `Shell::workspaces` lists, each with its index as its
//! coordinate. A pager can activate a workspace, which reaches
//! `Shell::activate_workspace` when it commits; it cannot create, remove or
//! move workspaces. Sandboxed clients do not see the global.

use smithay::reexports::{
    wayland_protocols::ext::workspace::v1::server::{
        ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        ext_workspace_handle_v1::{ExtWorkspaceHandleV1, State, WorkspaceCapabilities},
        ext_workspace_manager_v1::ExtWorkspaceManagerV1,
    },
    wayland_server::{DisplayHandle, Resource},
};

use super::Host;
use crate::{Shell, WorkspaceInfo};

mod protocol;

/// One pager's view: its group and a handle per workspace it was told of.
struct Pager {
    manager: ExtWorkspaceManagerV1,
    group: ExtWorkspaceGroupHandleV1,
    workspaces: Vec<(WorkspaceInfo, ExtWorkspaceHandleV1)>,
}

#[derive(Default)]
pub(super) struct Workspaces {
    pagers: Vec<Pager>,
}

impl Workspaces {
    pub(super) fn new<S: Shell + 'static>(dh: &DisplayHandle) -> Self {
        dh.create_global::<Host<S>, ExtWorkspaceManagerV1, ()>(1, ());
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

impl<S: Shell + 'static> Host<S> {
    /// Tells every pager what changed in the shell's workspaces.
    pub(super) fn update_workspaces(&mut self) {
        if self.workspaces.pagers.is_empty() {
            return;
        }
        let now = self.shell.workspaces();
        let dh = self.display.clone();
        for pager in &mut self.workspaces.pagers {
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
                        let Some(handle) = announce::<S>(&dh, pager, info, index) else {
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
fn announce<S: Shell + 'static>(
    dh: &DisplayHandle,
    pager: &Pager,
    info: &WorkspaceInfo,
    index: usize,
) -> Option<ExtWorkspaceHandleV1> {
    let client = pager.manager.client()?;
    let handle = client
        .create_resource::<ExtWorkspaceHandleV1, _, Host<S>>(
            dh,
            pager.manager.version(),
            info.id.clone(),
        )
        .ok()?;
    pager.manager.workspace(&handle);
    handle.id(info.id.clone());
    handle.name(info.name.clone());
    handle.coordinates((index as u32).to_ne_bytes().to_vec());
    handle.state(state(info));
    handle.capabilities(WorkspaceCapabilities::Activate);
    pager.group.workspace_enter(&handle);
    Some(handle)
}
