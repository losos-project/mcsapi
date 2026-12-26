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
    ///
    /// # Errors
    /// When there are no IDs, or one is there twice.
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
    #[must_use = "an iterator does nothing until it is read"]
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
    ///
    /// # Errors
    /// When the window is not in the active workspace.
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
    ///
    /// # Errors
    /// When there is no such workspace.
    pub fn switch_to(&mut self, id: WorkspaceId) -> Result<(), Error> {
        self.active = self.workspace_mut(id)?.id;
        Ok(())
    }

    /// Adds a new window to the active workspace and focuses it.
    ///
    /// # Errors
    /// When the window is on the desktop already; nothing changes then.
    pub fn insert(&mut self, window: WindowId) -> Result<(), Error> {
        if self.workspace_with(window).is_some() {
            return Err(Error::DuplicateWindow(window));
        }
        self.active_workspace_mut().insert(window);
        Ok(())
    }

    /// Removes a window from any workspace, repairing focus if necessary.
    ///
    /// # Errors
    /// When the window is not on the desktop.
    pub fn remove(&mut self, window: WindowId) -> Result<(), Error> {
        self.workspace_with(window)
            .ok_or(Error::UnknownWindow(window))?
            .remove(window);
        Ok(())
    }

    /// Moves a window to another workspace and focuses it there, unless it is
    /// there already. The active workspace is unchanged.
    ///
    /// # Errors
    /// When there is no such workspace or window; nothing changes then.
    pub fn move_window(&mut self, window: WindowId, target: WorkspaceId) -> Result<(), Error> {
        self.workspace_mut(target)?;
        let source = self
            .workspace_with(window)
            .ok_or(Error::UnknownWindow(window))?;
        if source.id != target {
            source.remove(window);
            self.workspace_mut(target)?.insert(window);
        }
        Ok(())
    }

    fn workspace_mut(&mut self, id: WorkspaceId) -> Result<&mut Workspace, Error> {
        self.workspaces
            .get_mut(&id)
            .ok_or(Error::UnknownWorkspace(id))
    }

    fn workspace_with(&mut self, window: WindowId) -> Option<&mut Workspace> {
        self.workspaces
            .values_mut()
            .find(|workspace| workspace.windows.contains(&window))
    }
}
