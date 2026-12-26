//! Joining the chrome, the windows and what the shell adds into one tree.

use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use mcsapi::{Geometry, WindowId};

use super::{Origin, Subtree, graft::tree_root};

/// A window as the merger sees it.
pub struct WindowInfo<'a> {
    /// The shell's ID for it.
    pub window: WindowId,
    /// Its title, read out as its name.
    pub title: &'a str,
    /// Which app it belongs to.
    pub app_id: &'a str,
    /// Where it is, decoration included.
    pub frame: Geometry,
    /// Whether it has the keyboard.
    pub focused: bool,
}

/// A tree of the chrome's: the canvas's own under `None`, or that of the
/// GPUI window with this number, painted on it.
pub type Chrome<'a> = (Option<u64>, Cow<'a, TreeUpdate>);

/// Which tree a merged node came from, and its ID there.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Source {
    /// The desktop itself.
    Root,
    /// The [`Chrome`] tree with this number.
    Chrome(Option<u64>, NodeId),
    /// A window's own node.
    Window(WindowId),
    /// A window's contents, as the shell or its client gave them.
    Shell(WindowId, NodeId, Origin),
}

/// Joins the chrome, the windows and their contents into one tree with
/// stable IDs.
#[derive(Debug)]
pub struct Merger {
    pub(super) ids: HashMap<Source, NodeId>,
    sources: HashMap<NodeId, Source>,
    next: u64,
    pub(super) name: String,
}

impl Merger {
    /// An empty tree, whose root is called `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            ids: HashMap::new(),
            sources: HashMap::new(),
            next: 1,
            name: name.into(),
        }
    }

    /// Where a merged node came from.
    #[must_use]
    pub fn source(&self, id: NodeId) -> Option<Source> {
        self.sources.get(&id).copied()
    }

    pub(super) fn id(&mut self, source: Source, seen: &mut HashSet<Source>) -> NodeId {
        seen.insert(source);
        if let Some(id) = self.ids.get(&source) {
            return *id;
        }
        let id = NodeId(self.next);
        self.next += 1;
        self.ids.insert(source, id);
        self.sources.insert(id, source);
        id
    }

    /// A full tree update. Windows come bottom to top, as placed; they are
    /// listed topmost first, after the chrome, which is read first and in
    /// the order given: the first part of it with the focus has it.
    pub fn build(
        &mut self,
        chrome: &[Chrome<'_>],
        windows: &[WindowInfo<'_>],
        subtrees: &[Subtree],
    ) -> TreeUpdate {
        let mut seen = HashSet::new();
        let mut nodes = Vec::new();
        let root = self.id(Source::Root, &mut seen);
        let mut root_node = Node::new(Role::Window);
        root_node.set_label(self.name.clone());
        let mut focus = None;

        let mut tops = Vec::new();
        for (layer, tree) in chrome {
            let source = |id| Source::Chrome(*layer, id);
            tops.extend(self.graft(tree, source, &mut nodes, &mut seen));
            if tree.focus != tree_root(tree) {
                focus = focus.or_else(|| self.ids.get(&source(tree.focus)).copied());
            }
        }
        root_node.set_children(tops);
        for info in windows.iter().rev() {
            let w = info.window;
            let id = self.id(Source::Window(w), &mut seen);
            let mut node = Node::new(Role::Window);
            node.set_label(if info.title.is_empty() {
                info.app_id
            } else {
                info.title
            });
            node.set_description(info.app_id);
            node.set_bounds(rect(info.frame));
            node.add_action(Action::Focus);
            node.add_action(Action::Click);
            let mut children = Vec::new();
            for subtree in subtrees.iter().filter(|s| s.window == w) {
                children.extend(self.graft_subtree(subtree, &mut nodes, &mut seen));
            }
            node.set_children(children);
            nodes.push((id, node));
            if info.focused {
                focus = focus.or(Some(id));
            }
            root_node.push_child(id);
        }
        nodes.push((root, root_node));

        // Forget nodes that are gone, so the maps don't grow forever.
        self.ids.retain(|source, _| seen.contains(source));
        let ids = &self.ids;
        self.sources.retain(|_, source| ids.contains_key(source));

        TreeUpdate {
            nodes,
            tree: Some(TreeInfo {
                toolkit_name: Some("mcsapi".into()),
                toolkit_version: Some(env!("CARGO_PKG_VERSION").into()),
                ..TreeInfo::new(root)
            }),
            tree_id: TreeId::ROOT,
            focus: focus.unwrap_or(root),
        }
    }
}

fn rect(g: Geometry) -> accesskit::Rect {
    accesskit::Rect {
        x0: f64::from(g.loc.x),
        y0: f64::from(g.loc.y),
        x1: f64::from(g.loc.x + g.size.w),
        y1: f64::from(g.loc.y + g.size.h),
    }
}
