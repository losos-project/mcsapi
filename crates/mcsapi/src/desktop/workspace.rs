//! One workspace: its windows, their order and the focused one.

use std::{
    collections::{BTreeSet, btree_set},
    iter::FusedIterator,
};

use super::{WindowId, WorkspaceId};
use crate::{Error, Geometry, Layout, Placements};

/// An ordered set of windows with a layout and optional keyboard focus.
///
/// Membership can only be changed through [`Desktop`](super::Desktop),
/// preserving uniqueness across workspaces. The main window comes first;
/// others are ordered by ID.
#[derive(Debug)]
pub struct Workspace {
    pub(super) id: WorkspaceId,
    pub(super) windows: BTreeSet<WindowId>,
    pub(super) main: Option<WindowId>,
    pub(super) focused: Option<WindowId>,
    pub(super) layout: Layout,
}

impl Workspace {
    /// Returns this workspace's stable identity.
    #[must_use]
    pub const fn id(&self) -> WorkspaceId {
        self.id
    }

    /// Returns windows in tiling order without allocating.
    #[must_use]
    pub fn windows(&self) -> Windows<'_> {
        Windows {
            inner: self.windows.iter(),
            main: self.main,
            emit_main: true,
            remaining: self.windows.len(),
        }
    }

    /// Returns the focused window, or `None` for an empty workspace.
    #[must_use]
    pub fn focused(&self) -> Option<WindowId> {
        self.focused
    }

    /// Returns the current layout.
    #[must_use]
    pub const fn layout(&self) -> Layout {
        self.layout
    }

    /// Changes the layout without changing window order or focus.
    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
    }

    /// Focuses a member window, leaving state unchanged on error.
    ///
    /// # Errors
    /// When the window is not in this workspace.
    pub fn focus(&mut self, window: WindowId) -> Result<(), Error> {
        if !self.windows.contains(&window) {
            return Err(Error::UnknownWindow(window));
        }
        self.focused = Some(window);
        Ok(())
    }

    /// Cycles focus forward, wrapping at the end; empty workspaces stay empty.
    pub fn focus_next(&mut self) -> Option<WindowId> {
        self.focused = self
            .windows()
            .skip_while(|window| Some(*window) != self.focused)
            .nth(1)
            .or_else(|| self.windows().next());
        self.focused()
    }

    /// Cycles focus backward, wrapping at the beginning.
    pub fn focus_previous(&mut self) -> Option<WindowId> {
        self.focused = self
            .windows()
            .take_while(|window| Some(*window) != self.focused)
            .last()
            .or_else(|| self.windows().last());
        self.focused()
    }

    /// Promotes the focused window to the main pane, preserving its focus.
    pub fn promote_focused(&mut self) {
        self.main = self.focused;
    }

    /// Computes logical geometry lazily in tiling order, without allocation,
    /// as [`Layout::arrange`] does.
    ///
    /// # Errors
    /// When the bounds are invalid, or too small for the windows.
    pub fn arrange(&self, bounds: Geometry) -> Result<Placements<Windows<'_>>, Error> {
        self.layout.arrange(bounds, self.windows())
    }

    pub(super) fn insert(&mut self, window: WindowId) {
        self.windows.insert(window);
        self.main = self.main.or(Some(window));
        self.focused = Some(window);
    }

    pub(super) fn remove(&mut self, window: WindowId) {
        let next_focus = if self.focused == Some(window) {
            self.windows()
                .skip_while(|id| *id != window)
                .nth(1)
                .or_else(|| self.windows().find(|id| *id != window))
        } else {
            self.focused
        };
        self.windows.remove(&window);
        if self.main == Some(window) {
            self.main = self.windows.first().copied();
        }
        self.focused = next_focus;
    }
}

/// An allocation-free, exact-size iterator over windows in tiling order.
#[derive(Clone, Debug)]
pub struct Windows<'a> {
    inner: btree_set::Iter<'a, WindowId>,
    main: Option<WindowId>,
    emit_main: bool,
    remaining: usize,
}

impl Iterator for Windows<'_> {
    type Item = WindowId;

    fn next(&mut self) -> Option<Self::Item> {
        let window = if self.emit_main {
            self.emit_main = false;
            self.main
        } else {
            self.inner.find(|&&id| Some(id) != self.main).copied()
        };
        if window.is_some() {
            self.remaining -= 1;
        }
        window
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for Windows<'_> {}
impl FusedIterator for Windows<'_> {}
