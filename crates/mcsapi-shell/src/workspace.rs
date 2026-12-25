//! Workspaces as pagers outside the shell see them.

/// A workspace as pagers outside the shell see it (`ext_workspace_v1`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct WorkspaceInfo {
    /// Stays the same while the workspace exists; how
    /// [`Shell::activate_workspace`](crate::Shell::activate_workspace) names it.
    pub id: String,
    /// What the user calls it.
    pub name: String,
    /// Whether it is the one shown.
    pub active: bool,
    /// Whether one of its windows wants attention.
    pub urgent: bool,
    /// Whether pagers should leave it out.
    pub hidden: bool,
}

impl WorkspaceInfo {
    /// A workspace that wants no attention and is not hidden.
    pub fn new(id: impl Into<String>, name: impl Into<String>, active: bool) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            active,
            ..Self::default()
        }
    }
}
