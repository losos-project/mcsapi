//! The desktop a TypeScript host drives.

use napi_derive::napi;

use crate::{
    Result,
    ids::{window_id, window_number, workspace_id, workspace_number},
    policy_error,
    types::{Layout, Placement, Rect, WorkspaceState, placements, workspace_state},
};

/// Desktop policy with fixed workspaces and globally unique windows.
///
/// The host owns surfaces, input, and rendering; it maps window IDs to its own
/// surfaces and calls `remove` when a window is destroyed.
#[napi]
pub struct Desktop {
    /// The policy itself.
    inner: mcsapi::Desktop,
}

#[napi]
impl Desktop {
    /// Creates workspaces ordered by ID and activates the first supplied ID.
    #[napi(constructor)]
    pub fn new(workspaces: Vec<f64>) -> Result<Self> {
        let ids = workspaces
            .into_iter()
            .map(workspace_id)
            .collect::<Result<Vec<_>>>()?;
        mcsapi::Desktop::new(ids)
            .map(|inner| Self { inner })
            .map_err(policy_error)
    }

    /// The active workspace's ID.
    #[napi(getter)]
    #[must_use]
    pub fn active_workspace(&self) -> i64 {
        workspace_number(self.inner.active().id())
    }

    /// Returns a snapshot of the active workspace.
    #[napi]
    #[must_use]
    pub fn active(&self) -> WorkspaceState {
        let active = self.inner.active().id();
        workspace_state(self.inner.active(), active)
    }

    /// Returns snapshots of every workspace in ID order.
    #[napi]
    #[must_use]
    pub fn workspaces(&self) -> Vec<WorkspaceState> {
        let active = self.inner.active().id();
        self.inner
            .workspaces()
            .map(|workspace| workspace_state(workspace, active))
            .collect()
    }

    /// Returns the workspace containing a window, or `null` if it is unmanaged.
    #[napi]
    pub fn workspace_of(&self, window: f64) -> Result<Option<i64>> {
        let window = window_id(window)?;
        Ok(self
            .inner
            .workspaces()
            .find(|workspace| workspace.windows().any(|w| w == window))
            .map(|workspace| workspace_number(workspace.id())))
    }

    /// Adds a new window to the active workspace and focuses it.
    #[napi]
    pub fn insert(&mut self, window: f64) -> Result<()> {
        self.inner.insert(window_id(window)?).map_err(policy_error)
    }

    /// Removes a window from any workspace, repairing focus if necessary.
    #[napi]
    pub fn remove(&mut self, window: f64) -> Result<()> {
        self.inner.remove(window_id(window)?).map_err(policy_error)
    }

    /// Moves a window to another workspace and focuses it there.
    ///
    /// The active workspace is unchanged.
    #[napi]
    pub fn move_window(&mut self, window: f64, workspace: f64) -> Result<()> {
        self.inner
            .move_window(window_id(window)?, workspace_id(workspace)?)
            .map_err(policy_error)
    }

    /// Activates an existing workspace, preserving each workspace's focus.
    #[napi]
    pub fn switch_to(&mut self, workspace: f64) -> Result<()> {
        self.inner
            .switch_to(workspace_id(workspace)?)
            .map_err(policy_error)
    }

    /// Focuses a member of the active workspace.
    #[napi]
    pub fn focus(&mut self, window: f64) -> Result<()> {
        self.inner.focus(window_id(window)?).map_err(policy_error)
    }

    /// Cycles focus forward in the active workspace, wrapping at the end.
    #[napi]
    pub fn focus_next(&mut self) -> Option<i64> {
        self.inner.focus_next().map(window_number)
    }

    /// Cycles focus backward in the active workspace, wrapping at the beginning.
    #[napi]
    pub fn focus_previous(&mut self) -> Option<i64> {
        self.inner.focus_previous().map(window_number)
    }

    /// Promotes the focused window in the active workspace to the main pane.
    #[napi]
    pub fn promote_focused(&mut self) {
        self.inner.promote_focused();
    }

    /// Changes the active workspace's layout.
    #[napi]
    pub fn set_layout(&mut self, layout: Layout) {
        self.inner.set_layout(layout.into());
    }

    /// Computes placements for the active workspace within the output bounds.
    ///
    /// Throws `InvalidGeometry` or `InsufficientSpace`.
    #[napi]
    pub fn arrange(&self, bounds: Rect) -> Result<Vec<Placement>> {
        self.inner
            .active()
            .arrange(bounds.into())
            .map(placements)
            .map_err(policy_error)
    }
}
