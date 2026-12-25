//! Copying one source's nodes into the merged tree, under IDs of the merger's.

use std::collections::{HashMap, HashSet};

use accesskit::{Node, NodeId, TreeUpdate};

use super::{
    Subtree,
    merger::{Merger, Source},
};

impl Merger {
    /// Copies the nodes reachable from `update`'s root, renumbered, and
    /// returns the IDs of the root's children.
    pub(super) fn graft(
        &mut self,
        update: &TreeUpdate,
        source: impl Fn(NodeId) -> Source,
        out: &mut Vec<(NodeId, Node)>,
        seen: &mut HashSet<Source>,
    ) -> Vec<NodeId> {
        let by_id: HashMap<NodeId, &Node> = update.nodes.iter().map(|(id, n)| (*id, n)).collect();
        let root = tree_root(update);
        let Some(top) = by_id.get(&root) else {
            return Vec::new();
        };
        let tops = top.children().to_vec();
        self.copy(&tops, &by_id, &source, out, seen)
    }

    pub(super) fn graft_subtree(
        &mut self,
        subtree: &Subtree,
        out: &mut Vec<(NodeId, Node)>,
        seen: &mut HashSet<Source>,
    ) -> Vec<NodeId> {
        let by_id: HashMap<NodeId, &Node> = subtree.nodes.iter().map(|(id, n)| (*id, n)).collect();
        let (w, origin) = (subtree.window, subtree.origin);
        self.copy(
            &subtree.roots,
            &by_id,
            &|n| Source::Shell(w, n, origin),
            out,
            seen,
        )
    }

    /// Copies `ids` and everything under them, depth first.
    fn copy(
        &mut self,
        ids: &[NodeId],
        by_id: &HashMap<NodeId, &Node>,
        source: &dyn Fn(NodeId) -> Source,
        out: &mut Vec<(NodeId, Node)>,
        seen: &mut HashSet<Source>,
    ) -> Vec<NodeId> {
        let mut mapped = Vec::with_capacity(ids.len());
        let mut stack: Vec<NodeId> = ids.iter().rev().copied().collect();
        let mut visited = HashSet::new();
        let mut tops = ids.iter().copied().collect::<HashSet<_>>();
        while let Some(id) = stack.pop() {
            // A malformed tree could list a node twice or loop.
            if !visited.insert(id) {
                continue;
            }
            let Some(node) = by_id.get(&id) else {
                continue;
            };
            let new_id = self.id(source(id), seen);
            if tops.remove(&id) {
                mapped.push(new_id);
            }
            let mut node = (*node).clone();
            let children: Vec<NodeId> = node
                .children()
                .iter()
                .filter(|c| by_id.contains_key(c))
                .copied()
                .collect();
            node.set_children(
                children
                    .iter()
                    .map(|c| self.id(source(*c), seen))
                    .collect::<Vec<_>>(),
            );
            self.relink(&mut node, by_id, source, seen);
            out.push((new_id, node));
            stack.extend(children.iter().rev());
        }
        mapped
    }
}

pub(super) fn tree_root(update: &TreeUpdate) -> NodeId {
    update.tree.as_ref().map_or(
        // The canvas always sends the tree; fall back to its first node.
        update.nodes.first().map_or(NodeId(0), |(id, _)| *id),
        |t| t.root,
    )
}
