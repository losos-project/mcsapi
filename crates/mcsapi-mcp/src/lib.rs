//! A stateless [MCP](https://modelcontextprotocol.io) server for mcsapi.
//!
//! Every tool call carries all the state it needs: the caller supplies
//! workspace IDs and a list of operations, and the server builds a fresh
//! [`Desktop`], replays the operations, and returns the resulting snapshot.
//! Nothing is kept between calls, so any number of server instances can serve
//! any client without sessions or shared storage.
//!
//! [`simulate`] and [`arrange`] are the plain-Rust core and can be used without
//! the transport. [`McsapiServer`] wraps them as MCP tools, and [`router`]
//! mounts those tools on stateless Streamable HTTP.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod model;
mod server;

use mcsapi::{Desktop, Layout, WindowId, WorkspaceId};

pub use model::{
    ArrangeRequest, ArrangeResult, LayoutName, Operation, PlacementSnapshot, Rect, SimulateRequest,
    Snapshot, WorkspaceSnapshot,
};
pub use server::{McsapiServer, router};

fn window(id: u64) -> Result<WindowId, String> {
    WindowId::new(id).ok_or_else(|| "window IDs must be nonzero".to_owned())
}

fn workspace(id: u64) -> Result<WorkspaceId, String> {
    WorkspaceId::new(id).ok_or_else(|| "workspace IDs must be nonzero".to_owned())
}

fn apply(desktop: &mut Desktop, operation: Operation) -> Result<(), String> {
    match operation {
        Operation::Insert { window: id } => desktop.insert(window(id)?),
        Operation::Remove { window: id } => desktop.remove(window(id)?),
        Operation::Focus { window: id } => desktop.focus(window(id)?),
        Operation::FocusNext => {
            desktop.focus_next();
            Ok(())
        }
        Operation::FocusPrevious => {
            desktop.focus_previous();
            Ok(())
        }
        Operation::PromoteFocused => {
            desktop.promote_focused();
            Ok(())
        }
        Operation::SwitchTo { workspace: id } => desktop.switch_to(workspace(id)?),
        Operation::MoveWindow {
            window: w,
            workspace: ws,
        } => desktop.move_window(window(w)?, workspace(ws)?),
        Operation::SetLayout { layout } => {
            desktop.set_layout(layout.into());
            Ok(())
        }
    }
    .map_err(|error| error.to_string())
}

fn placements(placements: impl Iterator<Item = mcsapi::Placement>) -> Vec<PlacementSnapshot> {
    placements
        .map(|placement| PlacementSnapshot {
            window: placement.window.get(),
            geometry: placement.geometry.into(),
        })
        .collect()
}

/// The most workspaces, operations or windows one call may name.
///
/// A call is replayed synchronously on a server worker, and some operations
/// are linear in the number of windows, so an unbounded request (rmcp accepts
/// bodies of 4 MiB, a few hundred thousand operations) would hold a worker for
/// quadratic time. Real desktops are many orders of magnitude below this.
pub const MAX_ITEMS: usize = 10_000;

fn within_limit(what: &str, len: usize) -> Result<(), String> {
    if len > MAX_ITEMS {
        Err(format!("too many {what}: {len}, the limit is {MAX_ITEMS}"))
    } else {
        Ok(())
    }
}

/// Builds a fresh desktop, replays `request.operations`, and returns its state.
///
/// # Errors
/// When there are too many items, an ID is invalid, or an operation (named by
/// its zero-based index) or the arrangement fails.
pub fn simulate(request: &SimulateRequest) -> Result<Snapshot, String> {
    within_limit("workspaces", request.workspaces.len())?;
    within_limit("operations", request.operations.len())?;
    let ids = request
        .workspaces
        .iter()
        .map(|&id| workspace(id))
        .collect::<Result<Vec<_>, _>>()?;
    let mut desktop = Desktop::new(ids).map_err(|error| error.to_string())?;
    for (index, &operation) in request.operations.iter().enumerate() {
        apply(&mut desktop, operation)
            .map_err(|error| format!("operation {index} ({operation:?}) failed: {error}"))?;
    }
    let placements = request
        .bounds
        .map(|bounds| {
            desktop
                .active()
                .arrange(bounds.into())
                .map(placements)
                .map_err(|error| error.to_string())
        })
        .transpose()?;
    Ok(Snapshot {
        active: desktop.active().id().get(),
        workspaces: desktop
            .workspaces()
            .map(|workspace| WorkspaceSnapshot {
                id: workspace.id().get(),
                layout: format!("{:?}", workspace.layout()).to_lowercase(),
                windows: workspace.windows().map(WindowId::get).collect(),
                focused: workspace.focused().map(WindowId::get),
            })
            .collect(),
        placements,
    })
}

/// Computes placements for windows already in tiling order.
///
/// # Errors
/// When there are too many windows, an ID is zero, or they do not fit the bounds.
pub fn arrange(request: &ArrangeRequest) -> Result<ArrangeResult, String> {
    within_limit("windows", request.windows.len())?;
    let windows = request
        .windows
        .iter()
        .map(|&id| window(id))
        .collect::<Result<Vec<_>, _>>()?;
    let layout = Layout::from(request.layout);
    Ok(ArrangeResult {
        placements: placements(
            layout
                .arrange(request.bounds.into(), windows)
                .map_err(|error| error.to_string())?,
        ),
    })
}
