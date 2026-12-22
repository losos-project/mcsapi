//! What a screen reader is told of the chrome.

use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};

use crate::{Id, Rect};

/// The things the last frame named, as one tree.
#[derive(Debug, Default)]
pub(crate) struct Names(Vec<(NodeId, Node)>);

impl Names {
    const ROOT: NodeId = NodeId(0);

    /// Names what is at `rect`.
    pub(crate) fn add(&mut self, id: Id, rect: Rect, role: Role, label: &str) {
        let mut node = Node::new(role);
        node.set_label(label);
        node.set_bounds(accesskit::Rect {
            x0: rect.left().into(),
            y0: rect.top().into(),
            x1: rect.right().into(),
            y1: rect.bottom().into(),
        });
        if role == Role::Button {
            node.add_action(Action::Click);
        }
        self.0.push((NodeId(id.value()), node));
    }

    /// The tree, and nothing left for the next one.
    pub(crate) fn take(&mut self) -> TreeUpdate {
        let mut nodes = std::mem::take(&mut self.0);
        let mut root = Node::new(Role::Window);
        root.set_children(nodes.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        nodes.insert(0, (Self::ROOT, root));
        TreeUpdate {
            nodes,
            tree: Some(TreeInfo::new(Self::ROOT)),
            tree_id: TreeId::ROOT,
            focus: Self::ROOT,
        }
    }
}
