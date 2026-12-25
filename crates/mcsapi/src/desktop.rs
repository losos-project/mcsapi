//! The desktop: which workspaces there are and which window is on which.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Error, Layout};

mod id;
mod workspace;

pub use id::{WindowId, WorkspaceId};
pub use workspace::{Windows, Workspace};

/// Desktop policy with fixed workspace identities and globally unique windows.
///
/// This is intentionally a small ordered collection, not a surface registry.
/// The host maps [`WindowId`] to Smithay surfaces and removes destroyed windows.
#[derive(Debug)]
pub struct Desktop {
    workspaces: BTreeMap<WorkspaceId, Workspace>,
    active: WorkspaceId,
}

impl Desktop {
    /// Creates workspaces ordered by ID and activates the first supplied ID.
    pub fn new(ids: impl IntoIterator<Item = WorkspaceId>) -> Result<Self, Error> {
        let mut workspaces = BTreeMap::new();
        let mut active = None;
        for id in ids {
            if workspaces.contains_key(&id) {
                return Err(Error::DuplicateWorkspace(id));
            }
            active = active.or(Some(id));
            workspaces.insert(
                id,
                Workspace {
                    id,
                    windows: BTreeSet::new(),
                    main: None,
                    focused: None,
                    layout: Layout::default(),
                },
            );
        }
        let active = active.ok_or(Error::NoWorkspaces)?;
        Ok(Self { workspaces, active })
    }

    /// Iterates over workspaces in ID order without allocating.
    #[must_use]
    pub fn workspaces(&self) -> impl ExactSizeIterator<Item = &Workspace> + DoubleEndedIterator {
        self.workspaces.values()
    }

    /// Returns the active workspace.
    #[must_use]
    pub fn active(&self) -> &Workspace {
        &self.workspaces[&self.active]
    }

    fn active_workspace_mut(&mut self) -> &mut Workspace {
        self.workspaces
            .get_mut(&self.active)
            .expect("active workspace exists")
    }

    /// Changes the active workspace's layout without changing window order or focus.
    pub fn set_layout(&mut self, layout: Layout) {
        self.active_workspace_mut().set_layout(layout);
    }

    /// Focuses a member of the active workspace, leaving state unchanged on error.
    pub fn focus(&mut self, window: WindowId) -> Result<(), Error> {
        self.active_workspace_mut().focus(window)
    }

    /// Cycles focus forward in the active workspace, wrapping at the end.
    pub fn focus_next(&mut self) -> Option<WindowId> {
        self.active_workspace_mut().focus_next()
    }

    /// Cycles focus backward in the active workspace, wrapping at the beginning.
    pub fn focus_previous(&mut self) -> Option<WindowId> {
        self.active_workspace_mut().focus_previous()
    }

    /// Promotes the focused window in the active workspace to the main pane.
    pub fn promote_focused(&mut self) {
        self.active_workspace_mut().promote_focused();
    }

    /// Activates an existing workspace, preserving each workspace's focus.
    pub fn switch_to(&mut self, id: WorkspaceId) -> Result<(), Error> {
        self.check_workspace(id)?;
        self.active = id;
        Ok(())
    }

    /// Adds a new window to the active workspace and focuses it.
    ///
    /// A duplicate anywhere on the desktop is rejected without changing state.
    pub fn insert(&mut self, window: WindowId) -> Result<(), Error> {
        if self.window_workspace(window).is_some() {
            return Err(Error::DuplicateWindow(window));
        }
        self.active_workspace_mut().insert(window);
        Ok(())
    }

    /// Removes a window from any workspace, repairing focus if necessary.
    pub fn remove(&mut self, window: WindowId) -> Result<(), Error> {
        let workspace = self
            .window_workspace(window)
            .ok_or(Error::UnknownWindow(window))?;
        self.workspaces
            .get_mut(&workspace)
            .expect("workspace exists")
            .remove(window);
        Ok(())
    }

    /// Moves a window to another workspace and focuses it there.
    ///
    /// The active workspace is unchanged. Moving to its existing workspace is
    /// a no-op. All identities are checked before changing state.
    pub fn move_window(&mut self, window: WindowId, target: WorkspaceId) -> Result<(), Error> {
        self.check_workspace(target)?;
        let source = self
            .window_workspace(window)
            .ok_or(Error::UnknownWindow(window))?;
        if source != target {
            self.workspaces
                .get_mut(&source)
                .expect("source exists")
                .remove(window);
            self.workspaces
                .get_mut(&target)
                .expect("target exists")
                .insert(window);
        }
        Ok(())
    }

    fn check_workspace(&self, id: WorkspaceId) -> Result<(), Error> {
        if self.workspaces.contains_key(&id) {
            Ok(())
        } else {
            Err(Error::UnknownWorkspace(id))
        }
    }

    fn window_workspace(&self, window: WindowId) -> Option<WorkspaceId> {
        self.workspaces
            .values()
            .find(|ws| ws.windows.contains(&window))
            .map(Workspace::id)
    }
}
