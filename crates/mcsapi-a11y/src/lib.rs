//! One accessibility tree for the whole desktop.
//!
//! The chrome names what is on its canvas in an [AccessKit](accesskit) tree,
//! and GPUI does so for each of its windows painted there. Wayland clients
//! publish their own trees on the AT-SPI bus, and the shell can add nodes the canvas never sees, such as
//! the buttons it paints on title bars or a subtree an out-of-process
//! program registered (`Shell::access_subtrees`).
//!
//! The host's `Merger` joins them under one root, one node per window, with node IDs
//! of its own: a name on the canvas is a hash that two trees could share, and an
//! agent needs an ID that stays put while the element exists. The merged
//! tree goes to screen readers over AT-SPI (feature `atspi`) and, flattened
//! into a [`Snapshot`], to the shell for agents.

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(feature = "atspi")]
pub mod atspi;
mod graft;
mod merger;
mod relink;
mod snapshot;
#[cfg(test)]
mod tests;

use accesskit::{Action, Node, NodeId, Role};
use mcsapi::{Geometry, WindowId};

pub use merger::{Chrome, Merger, Source, WindowInfo};
pub use snapshot::snapshot;

/// Nodes the shell adds under a window, in its own ID space.
#[derive(Clone, Debug, PartialEq)]
pub struct Subtree {
    /// The window the nodes belong to.
    pub window: WindowId,
    /// The subtree's top nodes, shown as children of the window.
    pub roots: Vec<NodeId>,
    /// Every node, keyed by an ID unique within this subtree.
    pub nodes: Vec<(NodeId, Node)>,
    /// [`Origin::Shell`] for nodes the shell draws itself, [`Origin::App`]
    /// for nodes a program registered, whose text the program chose.
    pub origin: Origin,
}

/// Where an element in a [`Snapshot`] comes from, which says how far its
/// text can be trusted.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Origin {
    /// The desktop root.
    Desktop,
    /// The shell's chrome (bars, overlays, palette).
    Chrome,
    /// A window, as the compositor knows it. Its name is the window title,
    /// which the app chose.
    Window,
    /// Nodes a program registered through a [`Subtree`].
    App,
    /// Nodes the shell added through a [`Subtree`] for what it draws.
    Shell,
}

/// One element of a [`Snapshot`].
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// Stable while the element exists; pass it to
    /// `Command::Act`.
    pub id: u64,
    /// Parent element, `None` for the root.
    pub parent: Option<u64>,
    /// What kind of element this is.
    pub role: Role,
    /// Accessible name (label, title or text).
    pub name: String,
    /// Current value, for text fields, sliders and the like.
    pub value: Option<String>,
    /// Longer description or tooltip.
    pub description: Option<String>,
    /// Bounds in logical, output-relative coordinates.
    pub bounds: Option<Geometry>,
    /// The window the element is in.
    pub window: Option<WindowId>,
    /// Where it comes from.
    pub origin: Origin,
    /// Whether it has keyboard focus.
    pub focused: bool,
    /// Whether it is disabled.
    pub disabled: bool,
    /// Checked state of checkboxes and toggles.
    pub toggled: Option<bool>,
    /// Selected state of list items, tabs and the like.
    pub selected: Option<bool>,
    /// Expanded state of menus and disclosures.
    pub expanded: Option<bool>,
    /// Actions it supports.
    pub actions: Vec<Action>,
    /// Child elements.
    pub children: Vec<u64>,
}

/// The desktop's accessibility tree, flattened for agents. Containers with
/// no name and no actions are left out and their children lifted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// Elements in reading order, parents before children.
    pub elements: Vec<Element>,
    /// The focused element.
    pub focus: Option<u64>,
}

impl Snapshot {
    /// An element by ID.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }
}
