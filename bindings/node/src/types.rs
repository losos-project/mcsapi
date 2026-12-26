//! What crosses the boundary: layouts, rectangles, placements, workspaces.

use mcsapi::{Geometry, WorkspaceId};
use napi::{Either, bindgen_prelude::Null};
use napi_derive::napi;

use crate::ids::{window_number, workspace_number};

/// Simple xmonad-like tiling policies.
#[napi(string_enum = "lowercase")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layout {
    /// Successive alternating splits forming a spiral.
    Spiral,
    /// One main window on the left, with the rest stacked vertically on the right.
    Tall,
    /// Every window fills the output; the host displays only the focused one.
    Monocle,
}

impl From<Layout> for mcsapi::Layout {
    fn from(layout: Layout) -> Self {
        match layout {
            Layout::Spiral => Self::Spiral,
            Layout::Tall => Self::Tall,
            Layout::Monocle => Self::Monocle,
        }
    }
}

impl From<mcsapi::Layout> for Layout {
    fn from(layout: mcsapi::Layout) -> Self {
        match layout {
            mcsapi::Layout::Monocle => Self::Monocle,
            mcsapi::Layout::Tall => Self::Tall,
            // `mcsapi::Layout` is non-exhaustive: a layout this addon does
            // not know yet shows as the default, which is the spiral too.
            _ => Self::Spiral,
        }
    }
}

/// A rectangle in logical compositor coordinates, not physical pixels.
#[napi(object)]
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width; must be positive for output bounds.
    pub width: i32,
    /// Height; must be positive for output bounds.
    pub height: i32,
}

impl From<Rect> for Geometry {
    fn from(rect: Rect) -> Self {
        Geometry::new((rect.x, rect.y).into(), (rect.width, rect.height).into())
    }
}

impl From<Geometry> for Rect {
    fn from(geometry: Geometry) -> Self {
        Self {
            x: geometry.loc.x,
            y: geometry.loc.y,
            width: geometry.size.w,
            height: geometry.size.h,
        }
    }
}

/// A window and its proposed logical geometry.
#[napi(object)]
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// The window to configure.
    pub window: i64,
    /// Bounds to apply through the host's configure/rendering path.
    pub geometry: Rect,
}

impl From<mcsapi::Placement> for Placement {
    fn from(placement: mcsapi::Placement) -> Self {
        Self {
            window: window_number(placement.window),
            geometry: placement.geometry.into(),
        }
    }
}

/// A snapshot of one workspace. Changing it does not change the desktop.
#[napi(object)]
#[derive(Clone, Debug)]
pub struct WorkspaceState {
    /// Stable workspace identity.
    pub id: i64,
    /// Windows in tiling order: the main window first, then the rest by ID.
    pub windows: Vec<i64>,
    /// The focused window, or `null` for an empty workspace.
    pub focused: Either<i64, Null>,
    /// The workspace's layout.
    pub layout: Layout,
    /// Whether this is the active workspace.
    pub active: bool,
}

/// What `workspace` is like now, given which one is active.
pub(crate) fn workspace_state(
    workspace: &mcsapi::Workspace,
    active: WorkspaceId,
) -> WorkspaceState {
    WorkspaceState {
        id: workspace_number(workspace.id()),
        windows: workspace.windows().map(window_number).collect(),
        focused: workspace
            .focused()
            .map_or(Either::B(Null), |w| Either::A(window_number(w))),
        layout: workspace.layout().into(),
        active: workspace.id() == active,
    }
}

/// Placements as JavaScript gets them.
pub(crate) fn placements(placements: impl Iterator<Item = mcsapi::Placement>) -> Vec<Placement> {
    placements.map(Placement::from).collect()
}
