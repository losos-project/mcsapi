//! What the tools take and return.

#[cfg(doc)]
use mcsapi::Desktop;
use mcsapi::{Geometry, Layout};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// The docs link these. The links stay short because the tools' JSON schemas
// carry the same text.
#[cfg(doc)]
use crate::{arrange, simulate};

/// A tiling layout name.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutName {
    /// Successive alternating splits forming a spiral.
    Spiral,
    /// One main window on the left, the rest stacked on the right.
    Tall,
    /// Every window fills the output; the host shows only the focused one.
    Monocle,
}

impl From<LayoutName> for Layout {
    fn from(name: LayoutName) -> Self {
        match name {
            LayoutName::Spiral => Self::Spiral,
            LayoutName::Tall => Self::Tall,
            LayoutName::Monocle => Self::Monocle,
        }
    }
}

/// A rectangle in logical compositor coordinates.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width; must be positive.
    pub width: i32,
    /// Height; must be positive.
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

/// One desktop operation, mirroring a [`Desktop`] method.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    /// Adds a new window to the active workspace and focuses it.
    Insert {
        /// Nonzero window ID, unique across the desktop.
        window: u64,
    },
    /// Removes a window from whichever workspace holds it.
    Remove {
        /// Window ID.
        window: u64,
    },
    /// Focuses a window in the active workspace.
    Focus {
        /// Window ID.
        window: u64,
    },
    /// Cycles focus forward in the active workspace, wrapping.
    FocusNext,
    /// Cycles focus backward in the active workspace, wrapping.
    FocusPrevious,
    /// Promotes the focused window of the active workspace to the main pane.
    PromoteFocused,
    /// Activates a workspace.
    SwitchTo {
        /// Workspace ID.
        workspace: u64,
    },
    /// Moves a window to another workspace and focuses it there.
    MoveWindow {
        /// Window ID.
        window: u64,
        /// Target workspace ID.
        workspace: u64,
    },
    /// Sets the active workspace's layout.
    SetLayout {
        /// The new layout.
        layout: LayoutName,
    },
}

/// Input for [`simulate`].
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct SimulateRequest {
    /// Nonzero, unique workspace IDs. The first one starts active.
    pub workspaces: Vec<u64>,
    /// Operations applied in order to a fresh desktop.
    #[serde(default)]
    pub operations: Vec<Operation>,
    /// Output bounds; when given, the active workspace's placements are returned.
    #[serde(default)]
    pub bounds: Option<Rect>,
}

/// One workspace in a [`Snapshot`].
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct WorkspaceSnapshot {
    /// Workspace ID.
    pub id: u64,
    /// Layout name, such as `tall` or `monocle`.
    pub layout: String,
    /// Windows in tiling order; the first is the main pane.
    pub windows: Vec<u64>,
    /// Focused window, if any.
    pub focused: Option<u64>,
}

/// A window and its logical geometry.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct PlacementSnapshot {
    /// Window ID.
    pub window: u64,
    /// Proposed logical geometry.
    pub geometry: Rect,
}

/// Desktop state after [`simulate`].
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct Snapshot {
    /// Active workspace ID.
    pub active: u64,
    /// Every workspace, ordered by ID.
    pub workspaces: Vec<WorkspaceSnapshot>,
    /// Placements for the active workspace, present when bounds were given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placements: Option<Vec<PlacementSnapshot>>,
}

/// Input for [`arrange`].
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
pub struct ArrangeRequest {
    /// Layout to apply.
    pub layout: LayoutName,
    /// Output bounds.
    pub bounds: Rect,
    /// Nonzero window IDs in tiling order; the first is the main pane.
    pub windows: Vec<u64>,
}

/// Output of [`arrange`].
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
pub struct ArrangeResult {
    /// Placements in tiling order.
    pub placements: Vec<PlacementSnapshot>,
}
